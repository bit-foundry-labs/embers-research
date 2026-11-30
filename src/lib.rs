#![forbid(unsafe_code)]

//! Pure deadline accounting and bounded synthetic workloads.

use std::hint::black_box;

pub const PERIOD_NS: u64 = 16_666_667;
pub const MAX_JOBS: u32 = 7_200;
pub const MAX_STEPS: u32 = 1_000_000;
pub const MAX_TOTAL_STEPS: u64 = 100_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub release_ns: u64,
    pub deadline_ns: u64,
}

pub fn window(index: u32, period: u64, deadline: u64) -> Option<Window> {
    if period == 0 || deadline == 0 || deadline > period {
        return None;
    }
    let release_ns = u64::from(index).checked_mul(period)?;
    Some(Window {
        release_ns,
        deadline_ns: release_ns.checked_add(deadline)?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    OnTime,
    Late,
    Dropped,
}

impl Outcome {
    pub fn label(self) -> &'static str {
        match self {
            Self::OnTime => "on_time",
            Self::Late => "late",
            Self::Dropped => "dropped",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    pub observed_ns: u64,
    pub start_ns: Option<u64>,
    pub completion_ns: Option<u64>,
    pub outcome: Outcome,
    pub response_ns: Option<u64>,
    pub tardiness_ns: Option<u64>,
}

pub fn classify(w: Window, observed: u64, completion: Option<u64>) -> Option<Record> {
    if w.deadline_ns <= w.release_ns || observed < w.release_ns {
        return None;
    }
    match completion {
        None if observed >= w.deadline_ns => Some(Record {
            observed_ns: observed,
            start_ns: None,
            completion_ns: None,
            outcome: Outcome::Dropped,
            response_ns: None,
            tardiness_ns: None,
        }),
        Some(end) if observed < w.deadline_ns && end >= observed => Some(Record {
            observed_ns: observed,
            start_ns: Some(observed),
            completion_ns: Some(end),
            outcome: if end <= w.deadline_ns {
                Outcome::OnTime
            } else {
                Outcome::Late
            },
            response_ns: Some(end - w.release_ns),
            tardiness_ns: Some(end.saturating_sub(w.deadline_ns)),
        }),
        _ => None,
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct Counts {
    pub on_time: u32,
    pub late: u32,
    pub dropped: u32,
}

impl Counts {
    pub fn add(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::OnTime => self.on_time += 1,
            Outcome::Late => self.late += 1,
            Outcome::Dropped => self.dropped += 1,
        }
    }

    pub fn total(&self) -> u32 {
        self.on_time + self.late + self.dropped
    }

    pub fn misses(&self) -> u32 {
        self.late + self.dropped
    }
}

pub fn valid_budget(measured: u32, warmup: u32, steps: u32) -> bool {
    measured > 0
        && steps > 0
        && steps <= MAX_STEPS
        && measured.checked_add(warmup).is_some_and(|total| {
            total <= MAX_JOBS && u64::from(total) * u64::from(steps) <= MAX_TOTAL_STEPS
        })
}

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Register,
    Memory,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "register" => Some(Self::Register),
            "memory" => Some(Self::Memory),
            _ => None,
        }
    }
}

pub struct Workload {
    kind: Kind,
    state: u64,
    cursor: usize,
    buffer: Vec<u64>,
}

impl Workload {
    pub fn new(kind: Kind, seed: u64) -> Self {
        // Fixed 16 MiB working set for the memory-sensitive variant.
        let buffer = match kind {
            Kind::Register => Vec::new(),
            Kind::Memory => vec![seed; 2 * 1024 * 1024],
        };
        Self {
            kind,
            state: seed,
            cursor: 0,
            buffer,
        }
    }

    pub fn run(&mut self, steps: u32) -> u64 {
        let mut state = black_box(self.state);
        match self.kind {
            Kind::Register => {
                for _ in 0..steps {
                    state = state.rotate_left(13).wrapping_mul(0x9e3779b97f4a7c15);
                    state ^= state >> 17;
                }
            }
            Kind::Memory => {
                for _ in 0..steps {
                    state = state.wrapping_add(self.buffer[self.cursor]).rotate_left(7);
                    self.buffer[self.cursor] = state;
                    self.cursor = (self.cursor + 1) % self.buffer.len();
                }
                black_box(&self.buffer);
            }
        }
        self.state = black_box(state);
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_grid_does_not_drift() {
        assert_eq!(
            window(2, 100, 80),
            Some(Window {
                release_ns: 200,
                deadline_ns: 280,
            })
        );
    }

    #[test]
    fn invalid_and_overflow_windows_fail() {
        assert_eq!(window(0, 0, 0), None);
        assert_eq!(window(0, 10, 11), None);
        assert_eq!(window(2, u64::MAX, 1), None);
        assert_eq!(window(1, u64::MAX, 1), None);
    }

    #[test]
    fn completion_at_deadline_is_on_time() {
        let w = window(1, 100, 100).unwrap();
        let r = classify(w, 120, Some(200)).unwrap();
        assert_eq!(r.outcome, Outcome::OnTime);
        assert_eq!(r.response_ns, Some(100));
        assert_eq!(r.tardiness_ns, Some(0));
    }

    #[test]
    fn late_completion_and_expired_release_are_distinct() {
        let w = window(1, 100, 100).unwrap();
        let late = classify(w, 120, Some(240)).unwrap();
        let dropped = classify(w, 200, None).unwrap();
        assert_eq!(late.outcome, Outcome::Late);
        assert_eq!(late.tardiness_ns, Some(40));
        assert_eq!(dropped.outcome, Outcome::Dropped);
        assert_eq!(dropped.response_ns, None);
        assert_eq!(dropped.start_ns, None);
    }

    #[test]
    fn invalid_observations_fail() {
        let w = window(1, 100, 100).unwrap();
        assert_eq!(classify(w, 99, Some(120)), None);
        assert_eq!(classify(w, 120, Some(119)), None);
        assert_eq!(classify(w, 120, None), None);
        assert_eq!(classify(w, 200, Some(210)), None);
    }

    #[test]
    fn misses_include_drops() {
        let mut counts = Counts::default();
        for result in [Outcome::OnTime, Outcome::Late, Outcome::Dropped] {
            counts.add(result);
        }
        assert_eq!(counts.total(), 3);
        assert_eq!(counts.misses(), 2);
    }

    #[test]
    fn budget_checks_are_bounded() {
        assert!(valid_budget(3_600, 600, 1_000));
        assert!(!valid_budget(0, 1, 1));
        assert!(!valid_budget(1, 0, 0));
        assert!(!valid_budget(u32::MAX, 1, 1));
        assert!(!valid_budget(7_200, 1, 1));
        assert!(!valid_budget(7_200, 0, MAX_STEPS));
    }

    #[test]
    fn seeded_workloads_are_reproducible() {
        for kind in [Kind::Register, Kind::Memory] {
            let mut a = Workload::new(kind, 42);
            let mut b = Workload::new(kind, 42);
            assert_eq!(a.run(200), b.run(200));
            assert_eq!(a.run(300), b.run(300));
        }
    }
}
