//! ROLE: Runs the engine of the workshop off the interface: a job moves the engine to a worker
//! (or into the frames of a page) and hands it back once the work asked of it is done.
//! INVARIANTS: At most one `Runner` lives at a time. Work asked for while one runs waits, and
//! the latest asked replaces whatever waited: it starts as soon as the engine comes back. Work
//! is handed back in the order it started, so an older result never follows a newer one.
//! Dropping the `Computer` drops its runner, and with it the job and the engine: nothing it was
//! computing lands afterwards. Only the plan of what is asked changes from one kind of work to
//! another; how it runs stays here.

use std::convert::Infallible;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use asciitect_convert::{Colours, Engine, Frames, Plan, Ranked, Recipe};
use asciitect_io::{Job, Progress, Step};
use asciitect_text::WorkshopText;
use eframe::egui;

use crate::work::{Pilot, Poll, Runner};

/// Moves the engine to a worker and back: its output is the engine itself, with the work set
/// on it done.
pub struct EngineJob {
    /// `None` once handed back.
    engine: Option<Box<Engine>>,
    progress: Progress,
    /// Held while the job exists: the workshop counts the jobs alive by it.
    _alive: Arc<()>,
    /// Once raised, the job hands the engine back at its next step, its work left undone.
    stop: Option<Arc<AtomicBool>>,
}

impl EngineJob {
    /// The job that steps `engine` until the work set on it is done, or until `stop` is
    /// raised, if it has one.
    fn new(engine: Box<Engine>, alive: Arc<()>, stop: Option<Arc<AtomicBool>>) -> Self {
        let (steps, total) = engine.progress();
        Self {
            engine: Some(engine),
            progress: Progress {
                done: 0,
                total: total.saturating_sub(steps).max(1),
            },
            _alive: alive,
            stop,
        }
    }
}

impl Job for EngineJob {
    type Output = Box<Engine>;
    type Error = Infallible;

    /// One step of the engine. The total never shrinks, though the engine's estimate may:
    /// it grows when the estimate does, and the last step brings what is done up to it.
    ///
    /// # Panics
    /// When stepped again after it handed the engine back, which a `Runner` never does.
    fn step(&mut self) -> Result<Step<Box<Engine>>, Infallible> {
        if self
            .stop
            .as_ref()
            .is_some_and(|stop| stop.load(Ordering::Relaxed))
        {
            self.progress.done = self.progress.total;
            let output = self
                .engine
                .take()
                .expect("a job that handed its engine back is not stepped again");
            return Ok(Step::Done { cost: 1, output });
        }
        let engine = self
            .engine
            .as_mut()
            .expect("a job that handed its engine back is not stepped again");
        let stepped = engine.step();
        let (steps, total) = engine.progress();
        let progress = &mut self.progress;
        progress.done = progress.done.saturating_add(1);
        progress.total = progress
            .total
            .max(progress.done.saturating_add(total.saturating_sub(steps)));
        // A step costs at least one unit (`asciitect_io::advance`).
        let cost = stepped.cost.max(1);
        if !stepped.done {
            return Ok(Step::Pending { cost });
        }
        progress.done = progress.total;
        let output = self.engine.take().expect("the engine was just stepped");
        Ok(Step::Done { cost, output })
    }

    fn progress(&self) -> Progress {
        self.progress
    }
}

/// What the engine is asked to do.
#[derive(Clone, Debug, PartialEq)]
pub enum Work {
    /// Rank one frame with this plan (`Frames::One`), for the preview.
    Preview(Plan),
    /// Rank and select every frame with this recipe, for Apply.
    Apply(Recipe),
    /// The work of Apply, done to count the colours every frame uses: it is asked only when
    /// nothing else is, and anything asked after it stops it.
    Count(Recipe),
}

/// What a finished piece of work hands back.
pub enum Outcome {
    /// Every frame is selected with this recipe: the engine holds their selections until the
    /// next poll, which starts nothing.
    Counted(Recipe),
    /// The ranking of the frame a preview plan asked for, and the colours it names.
    Ranked {
        plan: Plan,
        ranked: Arc<Ranked>,
        colours: Arc<Colours>,
    },
    /// The apply work is done: the engine holds every frame's selection
    /// (`asciitect_convert::applied_layer`). Nothing waiting starts after it.
    Applied,
}

/// The engine of an open workshop, at home or away in its one job, and the work waiting.
pub struct Computer {
    /// At home between two jobs; `None` while a job has it, or once it was lost.
    engine: Option<Box<Engine>>,
    /// The job under way and the work it does.
    running: Option<(Runner<EngineJob>, Work)>,
    /// The latest work asked for while a job ran.
    pending: Option<Work>,
    /// The latest preview asked while Apply runs or waits: it never takes Apply's place, and
    /// waits for Apply to be handed back (a refused Apply leaves the workshop open).
    after_apply: Option<Work>,
    /// What stops the count under way, if one runs.
    stop: Option<Arc<AtomicBool>>,
    pilot: Pilot,
    /// What each job holds while it exists.
    alive: Weak<()>,
}

impl Computer {
    /// `engine`, at home, run by `pilot`; each job holds a strong handle of `alive`.
    pub fn new(engine: Engine, pilot: Pilot, alive: &Arc<()>) -> Self {
        Self {
            engine: Some(Box::new(engine)),
            running: None,
            pending: None,
            after_apply: None,
            stop: None,
            pilot,
            alive: Arc::downgrade(alive),
        }
    }

    /// How the next jobs run.
    pub fn set_pilot(&mut self, pilot: Pilot) {
        self.pilot = pilot;
    }

    /// Asks for `work`: it replaces whatever waited, and starts at the next `poll` once the
    /// engine is at home. Once Apply is asked, waiting or running, a preview never replaces it:
    /// the latest preview asked waits until Apply is handed back. A count is taken only while
    /// nothing runs or waits, and gives way to any other work: a count under way stops at its
    /// next step.
    pub fn ask(&mut self, work: Work) {
        match work {
            Work::Count(_) if self.is_busy() => {}
            Work::Count(_) => self.pending = Some(work),
            work => {
                if let Some(stop) = &self.stop {
                    stop.store(true, Ordering::Relaxed);
                }
                match work {
                    Work::Preview(_) if self.is_applying() => self.after_apply = Some(work),
                    work => self.pending = Some(work),
                }
            }
        }
    }

    /// Whether work runs or waits.
    pub fn is_busy(&self) -> bool {
        self.running.is_some() || self.pending.is_some() || self.after_apply.is_some()
    }

    /// Whether Apply runs or waits.
    pub fn is_applying(&self) -> bool {
        matches!(self.running, Some((_, Work::Apply(_))))
            || matches!(self.pending, Some(Work::Apply(_)))
    }

    /// How far the job under way is; nothing for a count.
    ///
    /// WHY: a count is not said: it runs while the person does nothing, on its own account.
    pub fn progress(&self) -> Option<Progress> {
        match &self.running {
            Some((_, Work::Count(_))) | None => None,
            Some((runner, _)) => Some(runner.progress()),
        }
    }

    /// Whether a count of the colours of every frame runs.
    #[cfg(any(test, feature = "testing"))]
    pub fn is_counting(&self) -> bool {
        matches!(self.running, Some((_, Work::Count(_))))
    }

    /// The engine, when it is at home.
    pub fn engine(&self) -> Option<&Engine> {
        self.engine.as_deref()
    }

    /// Without blocking: looks at the job under way, takes back the engine when it is done,
    /// then starts the work waiting, unless the work done was Apply. Returns what the finished
    /// work gave, if any.
    ///
    /// # Errors
    /// When the engine is lost: its job ended without a result (it panicked on a worker), or a
    /// worker could not be started. The workshop can compute nothing more.
    pub fn poll(&mut self, ctx: &egui::Context) -> Result<Option<Outcome>, String> {
        let mut outcome = None;
        if let Some((runner, _)) = &mut self.running {
            match runner.poll(ctx) {
                Poll::Running => return Ok(None),
                Poll::Done(engine) => {
                    let (_, work) = self.running.take().expect("a job was running");
                    // A count stopped gives nothing: its work was left undone.
                    let stopped = self
                        .stop
                        .take()
                        .is_some_and(|stop| stop.load(Ordering::Relaxed));
                    if !stopped {
                        outcome = Self::outcome(&engine, work);
                    }
                    self.engine = Some(engine);
                }
                Poll::Failed(never) => match never {},
                Poll::Lost => {
                    self.running = None;
                    self.stop = None;
                    return Err(WorkshopText::ConversionLost.to_string());
                }
            }
        }
        match outcome {
            // Starts at the next poll, should the drawing refuse the layer.
            Some(Outcome::Applied) => self.pending = self.after_apply.take(),
            // The engine stays at home until the next poll, for its selections to be read.
            Some(Outcome::Counted(_)) => {}
            _ => self.start_pending()?,
        }
        Ok(outcome)
    }

    /// What `work`, done, gives from `engine`.
    fn outcome(engine: &Engine, work: Work) -> Option<Outcome> {
        match work {
            Work::Preview(plan) => {
                let Frames::One(frame) = plan.frames else {
                    return None;
                };
                let (ranked, colours) = engine.ranked(frame)?;
                Some(Outcome::Ranked {
                    plan,
                    ranked,
                    colours,
                })
            }
            Work::Apply(_) => Some(Outcome::Applied),
            Work::Count(recipe) => Some(Outcome::Counted(recipe)),
        }
    }

    /// Starts the work waiting, if the engine is at home.
    fn start_pending(&mut self) -> Result<(), String> {
        if self.running.is_some() || self.engine.is_none() {
            return Ok(());
        }
        let Some(work) = self.pending.take() else {
            return Ok(());
        };
        let mut engine = self.engine.take().expect("the engine is at home");
        match &work {
            Work::Preview(plan) => engine.set(plan),
            Work::Apply(recipe) | Work::Count(recipe) => recipe.start_apply(&mut engine),
        }
        self.stop = matches!(work, Work::Count(_)).then(|| Arc::new(AtomicBool::new(false)));
        // The workshop holds the strong handle while it is open; a job made after it closed
        // counts for nothing.
        let alive = self.alive.upgrade().unwrap_or_default();
        match Runner::start(EngineJob::new(engine, alive, self.stop.clone()), self.pilot) {
            Ok(runner) => {
                self.running = Some((runner, work));
                Ok(())
            }
            Err(error) => Err(WorkshopText::CouldNotStart {
                error: error.to_string(),
            }
            .to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use asciitect_convert::{Area, Effort, Input, Settings, Source};
    use asciitect_core::{CellShape, Rgb};

    use super::*;

    /// An engine over a small grey gradient on 4 by 2 cells of the built-in font.
    fn engine() -> Engine {
        let rgba: Vec<u8> = (0..32 * 16)
            .flat_map(|i| [(i % 256) as u8, 128, 64, 255])
            .collect();
        Engine::new(Input {
            frames: vec![Source {
                width: 32,
                height: 16,
                rgba: rgba.into(),
            }],
            area: Area {
                x: 0,
                y: 0,
                width: 32,
                height: 16,
            },
            cols: 4,
            rows: 2,
            font: asciitect_io::default_font(),
            shape: CellShape::Native,
            palette: vec![Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)],
        })
        .unwrap()
    }

    fn plan(brightness: i8) -> Plan {
        Recipe {
            settings: Settings {
                brightness,
                ..Settings::default()
            },
            ..Recipe::default()
        }
        .plan(Effort::Full, Frames::One(0))
    }

    #[test]
    fn the_job_counts_its_steps_against_a_total_that_never_shrinks_and_ends_at_it() {
        let mut engine = Box::new(engine());
        engine.set(&plan(0));
        let mut job = EngineJob::new(engine, Arc::new(()), None);
        let mut last = job.progress();
        assert!(last.total >= 1);
        loop {
            let step = job.step().unwrap();
            let progress = job.progress();
            assert!(progress.total >= last.total, "{last:?} then {progress:?}");
            assert!(progress.done > last.done);
            assert!(progress.done <= progress.total);
            last = progress;
            if let Step::Done { output, .. } = step {
                assert_eq!(progress.done, progress.total);
                assert!(output.ranked(0).is_some(), "the engine comes back done");
                break;
            }
        }
    }

    #[test]
    fn the_latest_work_asked_wins_and_one_job_lives_at_a_time() {
        let ctx = egui::Context::default();
        let alive = Arc::new(());
        let mut computer = Computer::new(engine(), Pilot::InFrame { budget: 1 }, &alive);
        computer.ask(Work::Preview(plan(10)));
        assert!(computer.poll(&ctx).unwrap().is_none(), "started");
        assert_eq!(Arc::strong_count(&alive), 2, "one job");
        // Two more while it runs: only the last is computed after it.
        computer.ask(Work::Preview(plan(20)));
        computer.ask(Work::Preview(plan(30)));
        let mut shown = Vec::new();
        for _ in 0..10_000 {
            if let Some(Outcome::Ranked { plan, .. }) = computer.poll(&ctx).unwrap() {
                shown.push(plan.settings.brightness);
            }
            assert!(Arc::strong_count(&alive) <= 2, "never two jobs");
            if !computer.is_busy() {
                break;
            }
        }
        assert_eq!(shown, [10, 30]);
        assert_eq!(Arc::strong_count(&alive), 1, "no job left");
        assert!(computer.engine().is_some(), "the engine is back home");
    }

    #[test]
    fn a_preview_asked_after_apply_never_takes_its_place() {
        let ctx = egui::Context::default();
        let alive = Arc::new(());
        let mut computer = Computer::new(engine(), Pilot::InFrame { budget: 1 }, &alive);
        // Apply waits behind a preview under way, then a preview is asked: Apply stays.
        computer.ask(Work::Preview(plan(10)));
        assert!(computer.poll(&ctx).unwrap().is_none());
        computer.ask(Work::Apply(Recipe::default()));
        computer.ask(Work::Preview(plan(20)));
        assert!(computer.is_applying(), "Apply still waits");
        let mut outcomes = Vec::new();
        for _ in 0..10_000 {
            match computer.poll(&ctx).unwrap() {
                Some(Outcome::Ranked { plan, .. }) => {
                    outcomes.push(format!("preview {}", plan.settings.brightness));
                }
                Some(Outcome::Applied) => {
                    outcomes.push("apply".to_owned());
                    // A preview asked while Apply runs waits too.
                    assert!(!computer.is_applying());
                }
                Some(Outcome::Counted(_)) => outcomes.push("count".to_owned()),
                None => {}
            }
            if computer.is_applying() {
                computer.ask(Work::Preview(plan(30)));
                assert!(computer.is_applying(), "a preview never demotes Apply");
            }
            if !computer.is_busy() {
                break;
            }
        }
        assert_eq!(outcomes, ["preview 10", "apply", "preview 30"]);
    }

    #[test]
    fn a_count_waits_for_quiet_and_gives_way_to_anything_asked_after_it() {
        let ctx = egui::Context::default();
        let alive = Arc::new(());
        let mut computer = Computer::new(engine(), Pilot::InFrame { budget: 1 }, &alive);
        computer.ask(Work::Preview(plan(10)));
        computer.ask(Work::Count(Recipe::default()));
        let mut outcomes: Vec<String> = Vec::new();
        let named = |outcome: Option<Outcome>| match outcome {
            Some(Outcome::Ranked { plan, .. }) => {
                Some(format!("preview {}", plan.settings.brightness))
            }
            Some(Outcome::Counted(_)) => Some("count".to_owned()),
            Some(Outcome::Applied) => Some("apply".to_owned()),
            None => None,
        };
        for _ in 0..10_000 {
            outcomes.extend(named(computer.poll(&ctx).unwrap()));
            if !computer.is_busy() {
                break;
            }
        }
        assert_eq!(
            outcomes,
            ["preview 10"],
            "a count is not asked over other work"
        );
        // Asked in quiet, then a preview while it runs: the count stops, the preview is shown.
        computer.ask(Work::Count(Recipe::default()));
        outcomes.extend(named(computer.poll(&ctx).unwrap()));
        assert!(computer.is_busy(), "the count runs");
        computer.ask(Work::Preview(plan(20)));
        for _ in 0..10_000 {
            outcomes.extend(named(computer.poll(&ctx).unwrap()));
            assert!(Arc::strong_count(&alive) <= 2, "never two jobs");
            if !computer.is_busy() {
                break;
            }
        }
        // Then a count left alone ends, and the engine holds every frame's selection.
        computer.ask(Work::Count(Recipe::default()));
        for _ in 0..10_000 {
            let outcome = computer.poll(&ctx).unwrap();
            let counted = matches!(outcome, Some(Outcome::Counted(_)));
            outcomes.extend(named(outcome));
            if counted {
                let engine = computer.engine().expect("at home after a count");
                assert!(engine.selections().is_some());
                break;
            }
        }
        assert_eq!(outcomes, ["preview 10", "preview 20", "count"]);
    }

    #[test]
    fn dropping_the_computer_drops_its_job() {
        let ctx = egui::Context::default();
        let alive = Arc::new(());
        let mut computer = Computer::new(engine(), Pilot::InFrame { budget: 1 }, &alive);
        computer.ask(Work::Apply(Recipe::default()));
        assert!(computer.poll(&ctx).unwrap().is_none());
        assert!(computer.is_applying());
        assert_eq!(Arc::strong_count(&alive), 2);
        drop(computer);
        assert_eq!(Arc::strong_count(&alive), 1);
    }
}
