//! How long the user has waited for an answer: from the end of what they
//! said to the first sound of the answer (the announcement, "vou pedir ao
//! Claude", is not one). It stands still while the aigent waits for the
//! user's yes. What each step took goes to the log.

use std::time::{Duration, Instant};

pub struct Clock {
    /// Counted before the last pause.
    counted: Duration,
    /// Since when it counts; none while it stands still.
    since: Option<Instant>,
    /// When each step was done, by the clock.
    steps: Vec<(&'static str, Duration)>,
    done: bool,
}

impl Clock {
    /// Counting since `from`.
    pub fn start(from: Instant) -> Self {
        Self {
            counted: Duration::ZERO,
            since: Some(from),
            steps: Vec::new(),
            done: false,
        }
    }

    pub fn waited(&self) -> Duration {
        self.counted + self.since.map_or(Duration::ZERO, |since| since.elapsed())
    }

    pub fn counting(&self) -> bool {
        self.since.is_some()
    }

    /// Whether the answer came.
    pub fn done(&self) -> bool {
        self.done
    }

    pub fn pause(&mut self) {
        self.counted = self.waited();
        self.since = None;
    }

    pub fn resume(&mut self) {
        if !self.done && self.since.is_none() {
            self.since = Some(Instant::now());
        }
    }

    /// `step` is done.
    pub fn step(&mut self, step: &'static str) {
        self.steps.push((step, self.waited()));
    }

    /// The answer is heard: the clock stops for good.
    pub fn finish(&mut self) {
        self.pause();
        self.done = true;
    }

    /// "7.4 s (heard 2.5, sorted 0.5, agent 4.2, spoken 0.2)".
    pub fn summary(&self) -> String {
        let mut before = Duration::ZERO;
        let steps: Vec<String> = self
            .steps
            .iter()
            .map(|&(step, at)| {
                let took = at.saturating_sub(before);
                before = at;
                format!("{step} {:.1}", took.as_secs_f32())
            })
            .collect();
        format!("{:.1} s ({})", self.waited().as_secs_f32(), steps.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ago(ms: u64) -> Instant {
        Instant::now() - Duration::from_millis(ms)
    }

    #[test]
    fn the_wait_for_a_yes_is_not_counted() {
        let mut clock = Clock::start(ago(2000));
        clock.pause();
        let at = clock.waited();
        std::thread::sleep(Duration::from_millis(20));
        assert_eq!(clock.waited(), at);
        clock.resume();
        std::thread::sleep(Duration::from_millis(5));
        assert!(clock.waited() > at);
    }

    #[test]
    fn done_it_does_not_count_again() {
        let mut clock = Clock::start(ago(3000));
        clock.step("heard");
        clock.finish();
        clock.resume();
        assert!(clock.done() && !clock.counting());
        assert_eq!(clock.summary(), "3.0 s (heard 3.0)");
    }
}
