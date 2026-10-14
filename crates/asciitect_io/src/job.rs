//! ROLE: Describe long work that advances in small deterministic steps.
//! INVARIANTS: No clock and no thread: a step's cost is a count of work units, so the same
//! input gives the same steps on every target; dropping a job is how it is cancelled.

/// What one step of a job reports.
#[derive(Debug)]
pub enum Step<T> {
    /// Work remains; `cost` is what this call spent.
    Pending { cost: u64 },
    /// The last step ran; the job has handed its result over.
    Done { cost: u64, output: T },
}

/// How far a job is: the steps it has run out of the steps it will run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// Steps run so far.
    pub done: u32,
    /// Steps the job will run; for some jobs a lower bound until their size is known.
    pub total: u32,
}

/// Work done one indivisible piece at a time.
pub trait Job {
    /// What the job hands over when it is done.
    type Output;
    /// Why a step failed.
    type Error;

    /// Runs one piece. After `Done` or an error the job is finished and refuses more steps.
    fn step(&mut self) -> Result<Step<Self::Output>, Self::Error>;

    /// Steps run so far out of the steps to run. `done` grows by one per step that succeeds and
    /// equals `total` once the last step has run, and `total` is known when the job is made,
    /// except for a job that must run part of its work to learn its size: until then it reports
    /// a lower bound, which only ever grows toward the exact value. `Step::Done`, not
    /// `done == total`, tells that the job has finished: with a lower-bound total the two can be
    /// equal while the job is still pending.
    fn progress(&self) -> Progress;
}

/// Runs at least one step, then more while less than `budget` units were spent.
/// `Pending` and `Done` both report the cost of the whole call, not of its last step. A step is
/// expected to cost at least one unit. A zero-cost step spends nothing, so with a budget above 0
/// a call over such steps runs until the job ends or fails; with a budget of 0, which is always
/// spent, one step of any cost ends the call.
pub fn advance<J: Job>(job: &mut J, budget: u64) -> Result<Step<J::Output>, J::Error> {
    let mut spent = 0u64;
    loop {
        match job.step()? {
            Step::Done { cost, output } => {
                return Ok(Step::Done {
                    cost: spent.saturating_add(cost),
                    output,
                });
            }
            Step::Pending { cost } => {
                spent = spent.saturating_add(cost);
                if spent >= budget {
                    return Ok(Step::Pending { cost: spent });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts down; each step costs its remaining value.
    struct Countdown {
        left: u64,
        progress: Progress,
    }

    impl Countdown {
        fn new(steps: u32) -> Self {
            Self {
                left: u64::from(steps),
                progress: Progress {
                    done: 0,
                    total: steps,
                },
            }
        }
    }

    impl Job for Countdown {
        type Output = &'static str;
        type Error = ();

        fn step(&mut self) -> Result<Step<&'static str>, ()> {
            let step = match self.left {
                0 => return Err(()),
                1 => {
                    self.left = 0;
                    Step::Done {
                        cost: 1,
                        output: "done",
                    }
                }
                n => {
                    self.left -= 1;
                    Step::Pending { cost: n }
                }
            };
            self.progress.done += 1;
            Ok(step)
        }

        fn progress(&self) -> Progress {
            self.progress
        }
    }

    #[test]
    fn a_budget_always_buys_one_step_and_then_stops_once_spent() {
        let mut job = Countdown::new(5);
        // 5 spent by the first step already exceeds a budget of 1 or 0.
        assert!(matches!(
            advance(&mut job, 0),
            Ok(Step::Pending { cost: 5 })
        ));
        // 4 + 3 = 7 reaches 6 on the second step.
        assert!(matches!(
            advance(&mut job, 6),
            Ok(Step::Pending { cost: 7 })
        ));
        // 2 then the last step, which hands the result over.
        let Ok(Step::Done { cost, output }) = advance(&mut job, u64::MAX) else {
            panic!("the job must finish");
        };
        assert_eq!((cost, output), (3, "done"));
        assert_eq!(job.progress(), Progress { done: 5, total: 5 });
        assert!(
            advance(&mut job, 1).is_err(),
            "advance hands back the error of a job that is finished"
        );
    }

    #[test]
    fn a_step_that_spends_exactly_the_budget_ends_the_call() {
        // The first step costs 5: a budget of 5 is spent, so the call stops there...
        let mut job = Countdown::new(5);
        assert!(matches!(
            advance(&mut job, 5),
            Ok(Step::Pending { cost: 5 })
        ));
        assert_eq!(job.progress(), Progress { done: 1, total: 5 });
        // ...and a budget of 6 is not: the second step (cost 4) runs too.
        let mut job = Countdown::new(5);
        assert!(matches!(
            advance(&mut job, 6),
            Ok(Step::Pending { cost: 9 })
        ));
        assert_eq!(job.progress(), Progress { done: 2, total: 5 });
    }

    /// Steps that cost nothing: `left` of them, the last one handing the result over.
    struct Free {
        left: u32,
        ran: u32,
    }

    impl Job for Free {
        type Output = u32;
        type Error = ();

        fn step(&mut self) -> Result<Step<u32>, ()> {
            if self.left == 0 {
                return Err(());
            }
            self.left -= 1;
            self.ran += 1;
            if self.left == 0 {
                Ok(Step::Done {
                    cost: 0,
                    output: self.ran,
                })
            } else {
                Ok(Step::Pending { cost: 0 })
            }
        }

        fn progress(&self) -> Progress {
            Progress {
                done: self.ran,
                total: self.ran + self.left,
            }
        }
    }

    #[test]
    fn zero_cost_steps_run_to_the_end_of_the_job_unless_the_budget_is_zero() {
        // A budget of 0 is spent before any step: one step runs, free as it is.
        let mut job = Free { left: 4, ran: 0 };
        assert!(matches!(
            advance(&mut job, 0),
            Ok(Step::Pending { cost: 0 })
        ));
        assert_eq!(job.ran, 1);
        // Any budget above 0 is never spent by free steps: the call runs to the job's end.
        for budget in [1, u64::MAX] {
            let mut job = Free { left: 4, ran: 0 };
            let Ok(Step::Done { cost, output }) = advance(&mut job, budget) else {
                panic!("the job must finish within one call, budget {budget}");
            };
            assert_eq!((cost, output), (0, 4), "budget {budget}");
            assert_eq!(job.progress(), Progress { done: 4, total: 4 });
            assert!(advance(&mut job, budget).is_err(), "the job is over");
        }
    }

    #[test]
    fn progress_counts_the_steps_a_call_ran_and_the_call_that_ends_reaches_the_total() {
        let mut job = Countdown::new(5);
        assert_eq!(job.progress(), Progress { done: 0, total: 5 });
        assert!(advance(&mut job, 6).is_ok());
        // 5 + 4 reached the budget: two steps ran.
        assert_eq!(job.progress(), Progress { done: 2, total: 5 });
        assert!(advance(&mut job, 0).is_ok());
        assert_eq!(job.progress(), Progress { done: 3, total: 5 });
        // The call that ends the job counts its steps too (2, then the last one).
        assert!(matches!(
            advance(&mut job, u64::MAX),
            Ok(Step::Done { cost: 3, .. })
        ));
        assert_eq!(job.progress(), Progress { done: 5, total: 5 });
    }
}
