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
/// (1 unit is 10 to 13 ms per million there, 7 to 10 on the desktop). A frame always runs at
/// least one step, and a step can be much larger than this: one image of a very large animation.
pub const FRAME_BUDGET: u64 = 650_000;

/// How a job advances. The result never depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pilot {
    /// On a worker thread, which runs the job to its end whatever the interface does (desktop only).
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

/// Where a job stands when the interface asks.
#[derive(Debug, PartialEq)]
pub enum Poll<T, E> {
    /// More work remains; ask again on the next frame (a repaint is already requested).
    Running,
    Done(T),
    Failed(E),
    /// The worker ended without a result: it panicked. An in-frame job cannot be lost.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Lost,
}

/// A job being run. Ask it once per frame with [`Runner::poll`]; drop it to cancel the job
/// (a worker stops before its next step).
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
}

impl<J> Runner<J>
where
    J: Job + Send + 'static,
    J::Output: Send + 'static,
    J::Error: Send + 'static,
{
    /// Starts running `job`. Only a worker thread can fail to start.
    pub fn start(job: J, pilot: Pilot) -> std::io::Result<Self> {
        let drive = match pilot {
            Pilot::InFrame { budget } => Drive::InFrame { job, budget },
            #[cfg(not(target_arch = "wasm32"))]
            Pilot::Background => Drive::Background(Background::spawn(job)?),
        };
        Ok(Self { drive })
    }

    /// Without blocking: lets an in-frame job run its share of this frame, or looks at what
    /// the worker has done. While work remains it asks for the next frame.
    pub fn poll(&mut self, ctx: &Context) -> Poll<J::Output, J::Error> {
        match &mut self.drive {
            Drive::InFrame { job, budget } => match advance(job, *budget) {
                Ok(Step::Pending { .. }) => {
                    ctx.request_repaint();
                    Poll::Running
                }
                Ok(Step::Done { output, .. }) => Poll::Done(output),
                Err(error) => Poll::Failed(error),
            },
            #[cfg(not(target_arch = "wasm32"))]
            Drive::Background(worker) => match worker.result.try_recv() {
                Ok(Ok(output)) => Poll::Done(output),
                Ok(Err(error)) => Poll::Failed(error),
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(LOOK_EVERY);
                    Poll::Running
                }
                Err(mpsc::TryRecvError::Disconnected) => Poll::Lost,
            },
        }
    }

    /// How many steps the job has run out of how many it will run, as of its last step.
    pub fn progress(&self) -> Progress {
        match &self.drive {
            Drive::InFrame { job, .. } => job.progress(),
            #[cfg(not(target_arch = "wasm32"))]
            Drive::Background(worker) => unpack(worker.shared.progress.load(Ordering::Relaxed)),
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
            .name("asciitect-work".into())
            .spawn(move || run(job, &worker, &sender))?;
        Ok(Self { shared, result })
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl<T, E> Drop for Background<T, E> {
    fn drop(&mut self) {
        self.shared.cancelled.store(true, Ordering::Relaxed);
    }
}

/// The worker: steps until the job ends or is cancelled, publishing its progress after each step.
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
                let _ = sender.send(Ok(output));
                return;
            }
            Err(error) => {
                let _ = sender.send(Err(error));
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A job of `steps` steps that costs `cost` each and counts the steps it runs.
    struct Counting {
        progress: Progress,
        cost: u64,
        ran: std::sync::Arc<std::sync::atomic::AtomicU32>,
    }

    impl Job for Counting {
        type Output = u32;
        type Error = String;

        fn step(&mut self) -> Result<Step<u32>, String> {
            use std::sync::atomic::Ordering::Relaxed;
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

    fn counting(steps: u32, cost: u64) -> (Counting, std::sync::Arc<std::sync::atomic::AtomicU32>) {
        let ran = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let job = Counting {
            progress: Progress {
                done: 0,
                total: steps,
            },
            cost,
            ran: ran.clone(),
        };
        (job, ran)
    }

    #[test]
    fn a_frame_runs_one_step_then_more_while_the_budget_is_not_spent() {
        let ctx = Context::default();
        for (budget, per_frame) in [(0, 1), (10, 1), (11, 2), (25, 3), (u64::MAX, 6)] {
            let (job, ran) = counting(6, 10);
            let mut runner = Runner::start(job, Pilot::InFrame { budget }).unwrap();
            assert_eq!(runner.progress(), Progress { done: 0, total: 6 });
            let mut frames = 0;
            let output = loop {
                frames += 1;
                let before = ran.load(std::sync::atomic::Ordering::Relaxed);
                match runner.poll(&ctx) {
                    Poll::Running => {
                        let after = ran.load(std::sync::atomic::Ordering::Relaxed);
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
    fn an_in_frame_failure_is_reported_once_and_dropping_the_runner_drops_the_job() {
        let ctx = Context::default();
        let (mut job, ran) = counting(3, 1);
        job.progress.done = 3;
        let mut runner = Runner::start(job, Pilot::InFrame { budget: 1 }).unwrap();
        assert_eq!(runner.poll(&ctx), Poll::Failed("finished".into()));
        let (job, ran_again) = counting(3, 1);
        let mut runner_again = Runner::start(job, Pilot::InFrame { budget: 1 }).unwrap();
        assert_eq!(runner_again.poll(&ctx), Poll::Running);
        drop(runner_again);
        drop(runner);
        // Nothing runs on its own: only polls run steps.
        assert_eq!(ran.load(std::sync::atomic::Ordering::Relaxed), 1);
        assert_eq!(ran_again.load(std::sync::atomic::Ordering::Relaxed), 1);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod worker_tests {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    use std::time::{Duration, Instant};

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
    fn a_worker_reports_its_failure_and_a_panic_is_not_mistaken_for_a_result() {
        let ctx = Context::default();
        // A job that runs out of permits: its step fails.
        let (permits, receiver) = mpsc::channel::<()>();
        drop(permits);
        let job = Gated {
            progress: Progress { done: 0, total: 2 },
            permits: receiver,
            entered: Arc::new(AtomicU32::new(0)),
            ran: Arc::new(AtomicU32::new(0)),
            _alive: Arc::new(()),
            panics_at: None,
        };
        let mut runner = Runner::start(job, Pilot::Background).unwrap();
        let outcome = wait_for(|| match runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(outcome, Poll::Failed("no permit".into()));
        let mut rig = rig(3, Some(1));
        rig.permits.send(()).unwrap();
        let outcome = wait_for(|| match rig.runner.poll(&ctx) {
            Poll::Running => None,
            other => Some(other),
        });
        assert_eq!(outcome, Poll::Lost);
    }
}
