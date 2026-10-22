//! ROLE: Run long computations without freezing the interface, on every target.
//! INVARIANTS: One computation (an `asciitect_io::Job`), two ways to drive it: a worker thread
//! on the desktop, a little at a time between two displays everywhere. The pace is a count of
//! work units, never a clock; dropping a `Runner` cancels its job.

use asciitect_io::{Job, Progress, Step, advance};
use eframe::egui::Context;

#[cfg(not(target_arch = "wasm32"))]
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

/// Work units one interface frame may spend on a job driven in the frame (see
/// `asciitect_io::Step`). About 8 ms in the browser build on the machine it was measured on
/// (a million units take 10 to 13 ms there, 7 to 10 on the desktop). A frame always runs at
/// least one step, and a step can be much larger than this: one image of a very large animation.
pub const FRAME_BUDGET: u64 = 650_000;

/// How a job advances. What the job produces never depends on it, and neither does what a
/// [`Runner`] answers once it has given its outcome (see [`Poll::Lost`]). A job that panics
/// gives `Lost` on a worker, and unwinds through [`Runner::poll`] between frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pilot {
    /// On a worker thread, which keeps stepping while the interface does something else, until
    /// the job ends or the runner is cancelled or dropped (it then stops before its next step,
    /// the step in flight finishing first). Desktop only.
    #[cfg(not(target_arch = "wasm32"))]
    Background,
    /// On the interface thread: each frame runs at least one step, then more while it has spent
    /// less than `budget` work units. The only way on the web.
    InFrame { budget: u64 },
}

impl Default for Pilot {
    /// A worker on the desktop, the frame in the browser (it has no threads to give).
    fn default() -> Self {
        platform_pilot()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn platform_pilot() -> Pilot {
    Pilot::Background
}

#[cfg(target_arch = "wasm32")]
fn platform_pilot() -> Pilot {
    Pilot::InFrame {
        budget: FRAME_BUDGET,
    }
}

/// Where a job stands when the interface asks. `Done`, `Failed` and `Lost` are outcomes: a
/// runner gives one of them once, then is finished.
#[derive(Debug, PartialEq)]
pub enum Poll<T, E> {
    /// More work remains; ask again on the next frame (a repaint is already requested).
    Running,
    Done(T),
    Failed(E),
    /// There is no result to give. Either the worker ended without one (it panicked), or the
    /// runner is asked again after it already gave its outcome, under any pilot, or the runner
    /// was cancelled (see [`Runner::cancel`]): whatever a cancelled job had time to produce is
    /// discarded.
    Lost,
}

/// A job being run. Ask it once per frame with [`Runner::poll`] until it gives an outcome
/// (`Done`, `Failed` or `Lost`): the runner is then finished, holds neither job nor worker and
/// answers `Lost` to every later poll, so drop it. Dropping it earlier cancels the job: an
/// in-frame job is dropped at once, a worker stops before its next step (the step in flight
/// finishes first) and the drop does not wait for it. To cancel and still learn when the
/// worker has let go, use [`Runner::cancel`] and keep polling.
pub struct Runner<J: Job> {
    drive: Drive<J>,
}

enum Drive<J: Job> {
    InFrame {
        job: J,
        budget: u64,
    },
    #[cfg(not(target_arch = "wasm32"))]
    Background(Background<J::Output, J::Error>),
    /// The outcome was given: nothing is left to run, only the last progress.
    Finished(Progress),
}

impl<J> Runner<J>
where
    J: Job + Send + 'static,
    J::Output: Send + 'static,
    J::Error: Send + 'static,
{
    /// Starts running `job`. Only a worker thread can fail to start, and then the job is
    /// consumed: it is dropped with the error, and a caller that wants to fall back on
    /// `Pilot::InFrame` has to make the job again.
    pub fn start(job: J, pilot: Pilot) -> std::io::Result<Self> {
        let drive = match pilot {
            Pilot::InFrame { budget } => Drive::InFrame { job, budget },
            #[cfg(not(target_arch = "wasm32"))]
            Pilot::Background => Drive::Background(Background::spawn(job)?),
        };
        Ok(Self { drive })
    }

    /// Without blocking: lets an in-frame job run its share of this frame, or looks at what
    /// the worker has done. While work remains it asks for the next frame. The first `Done`,
    /// `Failed` or `Lost` finishes the runner; any later poll steps nothing and returns `Lost`.
    /// After [`Runner::cancel`] the runner never gives `Done` or `Failed`: it answers `Running`
    /// while the worker is still inside its step and `Lost` once the worker has ended, whatever
    /// that step produced.
    pub fn poll(&mut self, ctx: &Context) -> Poll<J::Output, J::Error> {
        let outcome = match &mut self.drive {
            Drive::InFrame { job, budget } => match advance(job, *budget) {
                Ok(Step::Pending { .. }) => {
                    ctx.request_repaint();
                    return Poll::Running;
                }
                Ok(Step::Done { output, .. }) => Poll::Done(output),
                Err(error) => Poll::Failed(error),
            },
            #[cfg(not(target_arch = "wasm32"))]
            Drive::Background(worker) => match worker.result.try_recv() {
                Ok(_) if worker.is_cancelled() => Poll::Lost,
                Ok(Ok(output)) => Poll::Done(output),
                Ok(Err(error)) => Poll::Failed(error),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(LOOK_EVERY);
                    return Poll::Running;
                }
                Err(mpsc::TryRecvError::Disconnected) => Poll::Lost,
            },
            Drive::Finished(_) => return Poll::Lost,
        };
        // Dropping the old drive frees the job, or tells a worker that is already done.
        self.drive = Drive::Finished(self.progress());
        outcome
    }

    /// Abandons the job without dropping the runner, so that the caller can tell when the
    /// worker has let go of it. An in-frame job is dropped at once and the runner is finished.
    /// A worker stops before its next step; the step in flight finishes first, and until it has
    /// ended [`Runner::poll`] answers `Running`, then `Lost` (never the job's result).
    /// Cancelling a finished runner changes nothing.
    pub fn cancel(&mut self) {
        match &mut self.drive {
            Drive::InFrame { .. } => self.drive = Drive::Finished(self.progress()),
            #[cfg(not(target_arch = "wasm32"))]
            Drive::Background(worker) => worker.cancel(),
            Drive::Finished(_) => {}
        }
    }

    /// How many steps the job has run out of how many it will run, as of its last step; once
    /// the runner is finished, the progress it had then.
    pub fn progress(&self) -> Progress {
        match &self.drive {
            Drive::InFrame { job, .. } => job.progress(),
            #[cfg(not(target_arch = "wasm32"))]
            Drive::Background(worker) => unpack(worker.shared.progress.load(Ordering::Relaxed)),
            Drive::Finished(progress) => *progress,
        }
    }
}

/// How often the interface looks at a worker that has not finished: a few times a second is
/// enough to show its progress, and the result is picked up within one such interval.
#[cfg(not(target_arch = "wasm32"))]
const LOOK_EVERY: Duration = Duration::from_millis(40);

/// What the worker and the interface share.
#[cfg(not(target_arch = "wasm32"))]
struct Shared {
    cancelled: AtomicBool,
    /// `Progress` packed in one word, so the two numbers are always read together.
    progress: AtomicU64,
}

#[cfg(not(target_arch = "wasm32"))]
fn pack(progress: Progress) -> u64 {
    u64::from(progress.done) << 32 | u64::from(progress.total)
}

#[cfg(not(target_arch = "wasm32"))]
fn unpack(word: u64) -> Progress {
    Progress {
        done: (word >> 32) as u32,
        total: word as u32,
    }
}

/// The interface's end of a worker thread. Dropping it tells the worker to stop at its next step.
#[cfg(not(target_arch = "wasm32"))]
struct Background<T, E> {
    shared: Arc<Shared>,
    result: mpsc::Receiver<Result<T, E>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + 'static, E: Send + 'static> Background<T, E> {
    fn spawn<J>(job: J) -> std::io::Result<Self>
    where
        J: Job<Output = T, Error = E> + Send + 'static,
    {
        let shared = Arc::new(Shared {
            cancelled: AtomicBool::new(false),
            progress: AtomicU64::new(pack(job.progress())),
        });
        let (sender, result) = mpsc::channel();
        let worker = shared.clone();
        std::thread::Builder::new()
            .name("asciitect-work".into()) // text-ok
            .spawn(move || run(job, &worker, &sender))?;
        Ok(Self { shared, result })
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<T, E> Background<T, E> {
    fn cancel(&self) {
        self.shared.cancelled.store(true, Ordering::Relaxed);
    }

    fn is_cancelled(&self) -> bool {
        self.shared.cancelled.load(Ordering::Relaxed)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<T, E> Drop for Background<T, E> {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// The worker: steps until the job ends or is cancelled, publishing its progress after each step.
///
/// Guarantee for the interface: the worker has let go of its job (and of everything the job
/// owned, such as the drawing) before it says anything. A result or a failure is sent only after
/// the job is dropped; a cancelled run, or a panic, sends nothing and ends by dropping the job
/// before `sender` (which the thread owns) is dropped, so the interface sees the channel close
/// only after the job is gone. Hence, for the interface, an answer from the worker (`Done`,
/// `Failed`, or `Lost` from a cancelled or panicked worker) means its job is freed, and the next
/// job may be started at once without the two overlapping. The runner's own `Drop` stays
/// non-blocking: it only raises the cancel flag.
#[cfg(not(target_arch = "wasm32"))]
fn run<J: Job>(mut job: J, shared: &Shared, sender: &mpsc::Sender<Result<J::Output, J::Error>>) {
    while !shared.cancelled.load(Ordering::Relaxed) {
        let step = job.step();
        shared
            .progress
            .store(pack(job.progress()), Ordering::Relaxed);
        match step {
            Ok(Step::Pending { .. }) => {}
            Ok(Step::Done { output, .. }) => {
                drop(job);
                let _ = sender.send(Ok(output));
                return;
            }
            Err(error) => {
                drop(job);
                let _ = sender.send(Err(error));
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc,
        atomic::{AtomicU32, Ordering::Relaxed},
    };

    use eframe::egui::RawInput;

    use super::*;

    /// A job of `steps` steps that costs `cost` each and counts the steps it is asked to run.
    struct Counting {
        progress: Progress,
        cost: u64,
        ran: Arc<AtomicU32>,
        /// A second owner of the token held by [`Probe`]: gone when the job is dropped.
        _alive: Arc<()>,
    }

    /// What a test keeps of a [`Counting`] job once the runner owns it.
    struct Probe {
        ran: Arc<AtomicU32>,
        alive: Arc<()>,
    }

    impl Probe {
        fn ran(&self) -> u32 {
            self.ran.load(Relaxed)
        }

        /// Whether the job still exists (it holds the other owner of the token).
        fn job_exists(&self) -> bool {
            Arc::strong_count(&self.alive) > 1
        }
    }

    impl Job for Counting {
        type Output = u32;
        type Error = String;

        fn step(&mut self) -> Result<Step<u32>, String> {
            let ran = self.ran.fetch_add(1, Relaxed) + 1;
            if self.progress.done == self.progress.total {
                return Err("finished".into());
            }
            self.progress.done += 1;
            if self.progress.done == self.progress.total {
                Ok(Step::Done {
                    cost: self.cost,
                    output: ran,
                })
            } else {
                Ok(Step::Pending { cost: self.cost })
            }
        }

        fn progress(&self) -> Progress {
            self.progress
        }
    }

    fn counting(steps: u32, cost: u64) -> (Counting, Probe) {
        let ran = Arc::new(AtomicU32::new(0));
        let alive = Arc::new(());
        let job = Counting {
            progress: Progress {
                done: 0,
                total: steps,
            },
            cost,
            ran: ran.clone(),
            _alive: alive.clone(),
        };
        (job, Probe { ran, alive })
    }

    /// Empty passes until egui has no repaint left to do. A request is answered by a second
    /// repaint "to let things settle", and the first passes of a fresh context ask for a few of
    /// their own (fonts), so the number of passes is not fixed.
    pub(super) fn settle(ctx: &Context) {
        for _ in 0..10 {
            ctx.run_ui(RawInput::default(), |_| {})
                .drop_without_applying_deltas();
            if !ctx.has_requested_repaint() {
                return;
            }
        }
        panic!("egui keeps asking for repaints: {:?}", ctx.repaint_causes());
    }

    /// A runner that already gave its outcome answers `Lost` however often it is asked, steps
    /// nothing (`steps_taken` does not move) and keeps the progress it had.
    pub(super) fn assert_stays_finished<J>(
        runner: &mut Runner<J>,
        ctx: &Context,
        steps_taken: impl Fn() -> u32,
    ) where
        J: Job + Send + 'static,
        J::Output: Send + 'static,
        J::Error: Send + 'static,
    {
        let progress = runner.progress();
        let steps = steps_taken();
        for _ in 0..2 {
            assert!(matches!(runner.poll(ctx), Poll::Lost));
            assert_eq!(steps_taken(), steps, "a finished runner steps nothing");
            assert_eq!(runner.progress(), progress);
        }
    }

    #[test]
    fn a_frame_runs_one_step_then_more_while_the_budget_is_not_spent() {
        let ctx = Context::default();
        for (budget, per_frame) in [(0, 1), (10, 1), (11, 2), (25, 3), (u64::MAX, 6)] {
            let (job, probe) = counting(6, 10);
            let mut runner = Runner::start(job, Pilot::InFrame { budget }).unwrap();
            assert_eq!(runner.progress(), Progress { done: 0, total: 6 });
            let mut frames = 0;
            let output = loop {
                frames += 1;
                let before = probe.ran();
                match runner.poll(&ctx) {
                    Poll::Running => {
                        let after = probe.ran();
                        assert_eq!(after - before, per_frame, "budget {budget}");
                        assert_eq!(runner.progress().done, after, "budget {budget}");
                    }
                    Poll::Done(output) => break output,
                    other => panic!("{other:?}"),
                }
            };
            assert_eq!(output, 6);
            assert_eq!(runner.progress(), Progress { done: 6, total: 6 });
            assert_eq!(frames, 6u32.div_ceil(per_frame), "budget {budget}");
        }
    }

    #[test]
    fn a_frame_asks_for_another_one_while_work_remains_and_stops_asking_once_finished() {
        let ctx = Context::default();
        let (job, _probe) = counting(3, 1);
        let mut runner = Runner::start(job, Pilot::InFrame { budget: 1 }).unwrap();
        for step in 1..=3 {
            settle(&ctx);
            assert!(!ctx.has_requested_repaint(), "step {step}: none left over");
            let outcome = runner.poll(&ctx);
            if step < 3 {
                assert_eq!(outcome, Poll::Running, "step {step}");
                assert!(ctx.has_requested_repaint(), "step {step}: work remains");
            } else {
                assert_eq!(outcome, Poll::Done(3));
                assert!(!ctx.has_requested_repaint(), "result given: no more frames");
            }
        }
        settle(&ctx);
        assert!(matches!(runner.poll(&ctx), Poll::Lost));
        assert!(!ctx.has_requested_repaint());
    }

    #[test]
    fn an_in_frame_failure_is_reported_once_and_dropping_the_runner_drops_the_job() {
        let ctx = Context::default();
        let (mut job, probe) = counting(3, 1);
        job.progress.done = 3;
        let mut runner = Runner::start(job, Pilot::InFrame { budget: 1 }).unwrap();
        assert!(probe.job_exists());
        assert_eq!(runner.poll(&ctx), Poll::Failed("finished".into()));
        // The failure is not reported a second time, and the job is not asked again.
        assert!(matches!(runner.poll(&ctx), Poll::Lost));
        assert_eq!(probe.ran(), 1);

        let (job, probe) = counting(3, 1);
        let mut runner = Runner::start(job, Pilot::InFrame { budget: 1 }).unwrap();
        assert_eq!(runner.poll(&ctx), Poll::Running);
        assert!(probe.job_exists());
        drop(runner);
        assert!(!probe.job_exists(), "dropping the runner drops the job");
        // Nothing runs on its own: only polls run steps.
        assert_eq!(probe.ran(), 1);
    }

    #[test]
    fn cancelling_an_in_frame_runner_drops_the_job_at_once_and_it_answers_lost() {
        let ctx = Context::default();
        let (job, probe) = counting(5, 1);
        let mut runner = Runner::start(job, Pilot::InFrame { budget: 1 }).unwrap();
        assert_eq!(runner.poll(&ctx), Poll::Running);
        assert!(probe.job_exists());
        runner.cancel();
        assert!(!probe.job_exists(), "cancelling drops the job");
        assert_eq!(runner.progress(), Progress { done: 1, total: 5 });
        assert_stays_finished(&mut runner, &ctx, || probe.ran());
        // Cancelling a runner that is finished changes nothing.
        runner.cancel();
        assert_stays_finished(&mut runner, &ctx, || probe.ran());
    }

    #[test]
    fn a_finished_runner_lets_go_of_its_job_and_answers_lost_in_the_frames() {
        let ctx = Context::default();
        let (job, probe) = counting(3, 1);
        let mut runner = Runner::start(job, Pilot::InFrame { budget: u64::MAX }).unwrap();
        assert_eq!(runner.poll(&ctx), Poll::Done(3));
        assert!(!probe.job_exists(), "the result is given: the job is gone");
        assert_eq!(runner.progress(), Progress { done: 3, total: 3 });
        assert_stays_finished(&mut runner, &ctx, || probe.ran());

        // A job that refuses its first step: the failure is given once, then the same silence.
        let (mut job, probe) = counting(3, 1);
        job.progress.done = 3;
        let mut runner = Runner::start(job, Pilot::InFrame { budget: u64::MAX }).unwrap();
        assert_eq!(runner.poll(&ctx), Poll::Failed("finished".into()));
        assert!(!probe.job_exists(), "the failure is given: the job is gone");
        assert_eq!(runner.progress(), Progress { done: 3, total: 3 });
        assert_stays_finished(&mut runner, &ctx, || probe.ran());
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod worker_tests {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use std::time::{Duration, Instant};

    use super::tests::{assert_stays_finished, settle};
    use super::*;

    /// How long a test waits for a thread before it calls it a failure: far above any machine.
    const PATIENCE: Duration = Duration::from_secs(20);

    /// A job whose every step waits for a permit, so a test decides how far the worker may go.
    struct Gated {
        progress: Progress,
        permits: mpsc::Receiver<()>,
        /// Steps entered, whether or not they got their permit.
        entered: Arc<AtomicU32>,
        ran: Arc<AtomicU32>,
        /// Dropped with the job: tells that the worker let go of it.
        _alive: Arc<()>,
        panics_at: Option<u32>,
    }

    impl Job for Gated {
        type Output = u32;
        type Error = String;

        fn step(&mut self) -> Result<Step<u32>, String> {
            self.entered.fetch_add(1, Relaxed);
            self.permits
                .recv_timeout(PATIENCE)
                .map_err(|_| "no permit".to_string())?;
            let ran = self.ran.fetch_add(1, Relaxed) + 1;
            assert_ne!(Some(ran), self.panics_at, "the job panics on purpose");
            self.progress.done += 1;
            if self.progress.done == self.progress.total {
                Ok(Step::Done {
                    cost: 1,
                    output: ran,
                })
            } else {
                Ok(Step::Pending { cost: 1 })
            }
        }

        fn progress(&self) -> Progress {
            self.progress
        }
    }

    struct Rig {
        runner: Runner<Gated>,
        permits: mpsc::Sender<()>,
        entered: Arc<AtomicU32>,
        ran: Arc<AtomicU32>,
        alive: std::sync::Weak<()>,
    }

    fn rig(steps: u32, panics_at: Option<u32>) -> Rig {
        let (permits, receiver) = mpsc::channel();
        let ran = Arc::new(AtomicU32::new(0));
        let entered = Arc::new(AtomicU32::new(0));
        let alive = Arc::new(());
        let weak = Arc::downgrade(&alive);
        let job = Gated {
            progress: Progress {
                done: 0,
                total: steps,
            },
            permits: receiver,
            entered: entered.clone(),
            ran: ran.clone(),
            _alive: alive,
            panics_at,
        };
        Rig {
            runner: Runner::start(job, Pilot::Background).unwrap(),
            permits,
            entered,
            ran,
            alive: weak,
        }
    }

    /// Polls until `done` says so; a failure to get there in [`PATIENCE`] fails the test.
    fn wait_for<R>(mut done: impl FnMut() -> Option<R>) -> R {
        let start = Instant::now();
        loop {
            if let Some(found) = done() {
                return found;
            }
            assert!(start.elapsed() < PATIENCE, "the worker did not get there");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn the_default_pilot_is_a_worker_on_the_desktop() {
        // The web build's default, `InFrame { budget: FRAME_BUDGET }`, cannot be run here: the
        // `wasm32` target has no test runner in this repository (it is only compiled by clippy).
        assert_eq!(Pilot::default(), Pilot::Background);
    }

    #[test]
    fn a_worker_publishes_each_step_and_never_runs_ahead_of_what_it_was_allowed() {
        let ctx = Context::default();
        let mut rig = rig(5, None);
        assert_eq!(rig.runner.progress(), Progress { done: 0, total: 5 });
        for allowed in 1..=3u32 {
            rig.permits.send(()).unwrap();
            wait_for(|| (rig.runner.progress().done == allowed).then_some(()));
            // The worker waits for the next permit: it is running, and it has not moved.
            assert_eq!(rig.runner.poll(&ctx), Poll::Running);
            assert_eq!(rig.ran.load(Relaxed), allowed);
            assert_eq!(
                rig.runner.progress(),
                Progress {
                    done: allowed,
                    total: 5
                }
            );
        }
        rig.permits.send(()).unwrap();
        rig.permits.send(()).unwrap();
        let output = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            Poll::Done(output) => Some(output),
            other => panic!("{other:?}"),
        });
        assert_eq!(output, 5);
        assert_eq!(rig.runner.progress(), Progress { done: 5, total: 5 });
        assert!(
            rig.alive.upgrade().is_none(),
            "the result: the job is freed"
        );
    }

    #[test]
    fn a_worker_asks_for_a_look_while_it_runs_and_stops_asking_once_it_has_given_its_result() {
        let ctx = Context::default();
        let mut rig = rig(2, None);
        settle(&ctx);
        assert!(!ctx.has_requested_repaint(), "none left over");
        assert_eq!(rig.runner.poll(&ctx), Poll::Running);
        assert!(
            ctx.has_requested_repaint(),
            "the worker is waiting for a permit"
        );
        rig.permits.send(()).unwrap();
        rig.permits.send(()).unwrap();
        wait_for(|| {
            settle(&ctx);
            match rig.runner.poll(&ctx) {
                Poll::Running => {
                    assert!(ctx.has_requested_repaint(), "work remains");
                    None
                }
                Poll::Done(_) => Some(()),
                other => panic!("{other:?}"),
            }
        });
        assert!(!ctx.has_requested_repaint(), "result given: no more looks");
    }

    #[test]
    fn dropping_the_runner_stops_the_worker_at_its_next_step_and_frees_the_job() {
        let rig = rig(10, None);
        rig.permits.send(()).unwrap();
        rig.permits.send(()).unwrap();
        // The worker is inside its third step, waiting for a permit: that step may complete,
        // but no other starts.
        wait_for(|| (rig.entered.load(Relaxed) == 3).then_some(()));
        drop(rig.runner);
        for _ in 0..5 {
            let _ = rig.permits.send(());
        }
        wait_for(|| rig.alive.upgrade().is_none().then_some(()));
        assert_eq!(rig.ran.load(Relaxed), 3);
    }

    #[test]
    fn a_cancelled_worker_answers_running_inside_its_step_then_lost_whatever_the_step_made() {
        let ctx = Context::default();
        // One step: the step that is in flight when the runner is cancelled is the last one,
        // and it makes the job's result.
        let mut rig = rig(1, None);
        wait_for(|| (rig.entered.load(Relaxed) == 1).then_some(()));
        rig.runner.cancel();
        for _ in 0..3 {
            assert_eq!(rig.runner.poll(&ctx), Poll::Running, "inside its step");
            assert!(rig.alive.upgrade().is_some());
        }
        rig.permits.send(()).unwrap();
        let outcome = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(
            outcome,
            Poll::Lost,
            "the result of a cancelled job is not given"
        );
        assert_eq!(rig.ran.load(Relaxed), 1, "the step in flight finished");
        assert!(rig.alive.upgrade().is_none(), "Lost: the worker let go");
        assert_stays_finished(&mut rig.runner, &ctx, || rig.entered.load(Relaxed));
    }

    #[test]
    fn a_worker_cancelled_once_it_has_made_its_result_gives_lost_not_the_result() {
        let ctx = Context::default();
        let mut rig = rig(1, None);
        rig.permits.send(()).unwrap();
        // The worker frees its job, then sends its result: when the job is gone the result is
        // either in the channel or about to be, and the cancel comes after the step either way.
        wait_for(|| rig.alive.upgrade().is_none().then_some(()));
        rig.runner.cancel();
        let outcome = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(outcome, Poll::Lost);
        assert_stays_finished(&mut rig.runner, &ctx, || rig.entered.load(Relaxed));
    }

    #[test]
    fn a_cancelled_worker_starts_no_other_step_however_many_permits_it_is_given() {
        let ctx = Context::default();
        let mut rig = rig(10, None);
        wait_for(|| (rig.entered.load(Relaxed) == 1).then_some(()));
        rig.runner.cancel();
        for _ in 0..5 {
            let _ = rig.permits.send(());
        }
        let outcome = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(outcome, Poll::Lost);
        assert_eq!(rig.ran.load(Relaxed), 1, "no step started after the cancel");
        assert_eq!(rig.entered.load(Relaxed), 1);
    }

    #[test]
    fn a_finished_worker_runner_answers_lost_and_steps_nothing() {
        let ctx = Context::default();
        let mut rig = rig(2, None);
        rig.permits.send(()).unwrap();
        rig.permits.send(()).unwrap();
        let output = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            Poll::Done(output) => Some(output),
            other => panic!("{other:?}"),
        });
        assert_eq!(output, 2);
        // The worker frees its job before it answers: no waiting for it here.
        assert!(
            rig.alive.upgrade().is_none(),
            "the result: the job is freed"
        );
        assert_eq!(rig.runner.progress(), Progress { done: 2, total: 2 });
        for _ in 0..5 {
            let _ = rig.permits.send(());
        }
        assert_stays_finished(&mut rig.runner, &ctx, || rig.entered.load(Relaxed));
        assert_eq!(rig.ran.load(Relaxed), 2);
    }

    #[test]
    fn a_worker_reports_its_failure_and_a_panic_is_not_mistaken_for_a_result() {
        let ctx = Context::default();
        // A job that runs out of permits: its step fails.
        let (permits, receiver) = mpsc::channel::<()>();
        drop(permits);
        let entered = Arc::new(AtomicU32::new(0));
        let alive = Arc::new(());
        let weak = Arc::downgrade(&alive);
        let job = Gated {
            progress: Progress { done: 0, total: 2 },
            permits: receiver,
            entered: entered.clone(),
            ran: Arc::new(AtomicU32::new(0)),
            _alive: alive,
            panics_at: None,
        };
        let mut runner = Runner::start(job, Pilot::Background).unwrap();
        let outcome = wait_for(|| match runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(outcome, Poll::Failed("no permit".into()));
        assert!(weak.upgrade().is_none(), "the failure: the job is freed");
        // The failure is given once: after it the runner is finished.
        assert_stays_finished(&mut runner, &ctx, || entered.load(Relaxed));

        let mut rig = rig(3, Some(1));
        rig.permits.send(()).unwrap();
        let outcome = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(outcome, Poll::Lost);
        assert!(rig.alive.upgrade().is_none(), "the panic: the job is freed");
        assert_stays_finished(&mut rig.runner, &ctx, || rig.entered.load(Relaxed));
    }
}
