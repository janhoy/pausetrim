//! Pure reminder scheduling logic, free of any UI or system calls so it can be
//! unit tested.
//!
//! All times are in seconds. `now` is wall-clock time (so that time spent with
//! the machine asleep counts as time away), `idle` is the number of seconds
//! since the last key press.

/// Timing settings, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    /// How often to remind while the user is active.
    pub reminder: f64,
    /// Reminders are only shown if a key was pressed within this window.
    pub activity_window: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// Show the reminder popup.
    Show,
    /// The user walked away while the popup was showing; take it down.
    Dismiss,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    Paused,
    /// No recent keyboard activity; the countdown starts on the next key press.
    Waiting,
    /// The popup is on screen.
    Showing,
    /// Seconds until the next reminder.
    DueIn(f64),
}

#[derive(Debug, Default)]
pub struct Scheduler {
    /// When the current work period started.
    started: Option<f64>,
    /// Overrides the regular due time after "snooze".
    snooze_until: Option<f64>,
    last_tick: Option<f64>,
    showing: bool,
    paused: bool,
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    fn due(&self, t: &Timing) -> Option<f64> {
        self.snooze_until.or(self.started.map(|s| s + t.reminder))
    }

    /// Advance the state machine. Call this regularly (every few seconds).
    pub fn tick(&mut self, now: f64, idle: f64, t: &Timing) -> Action {
        // A long gap between ticks means the machine was asleep.
        let gap = self.last_tick.map_or(0.0, |last| now - last);
        self.last_tick = Some(now);
        if self.paused {
            return Action::Nothing;
        }

        if idle >= t.activity_window || gap >= t.activity_window {
            // The user has been away long enough to count as a break.
            self.started = None;
            self.snooze_until = None;
            if self.showing {
                self.showing = false;
                return Action::Dismiss;
            }
            return Action::Nothing;
        }
        if self.showing {
            return Action::Nothing;
        }
        match self.due(t) {
            None => {
                self.started = Some(now);
                Action::Nothing
            }
            Some(due) if now >= due => {
                self.showing = true;
                Action::Show
            }
            Some(_) => Action::Nothing,
        }
    }

    /// The user confirmed the exercise; start a new work period.
    pub fn done(&mut self, now: f64) {
        self.showing = false;
        self.snooze_until = None;
        self.started = Some(now);
    }

    /// The user asked to be reminded again in `secs` seconds.
    pub fn snooze(&mut self, now: f64, secs: f64) {
        self.showing = false;
        self.snooze_until = Some(now + secs);
    }

    /// The popup was opened manually.
    pub fn force_show(&mut self) {
        self.showing = true;
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.showing = false;
        // Resuming starts a fresh work period on the next tick.
        self.started = None;
        self.snooze_until = None;
    }

    pub fn status(&self, now: f64, t: &Timing) -> Status {
        if self.paused {
            Status::Paused
        } else if self.showing {
            Status::Showing
        } else {
            match self.due(t) {
                Some(due) => Status::DueIn((due - now).max(0.0)),
                None => Status::Waiting,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: f64 = 60.0;
    const T: Timing = Timing {
        reminder: 60.0 * MIN,
        activity_window: 30.0 * MIN,
    };

    /// Tick every 5 seconds from `from` to `to` with a constant idle time and
    /// return the first action that is not `Nothing`, with its time.
    fn run(s: &mut Scheduler, from: f64, to: f64, idle: f64) -> Option<(f64, Action)> {
        let mut now = from;
        while now <= to {
            let a = s.tick(now, idle, &T);
            if a != Action::Nothing {
                return Some((now, a));
            }
            now += 5.0;
        }
        None
    }

    #[test]
    fn reminds_after_an_hour_of_activity() {
        let mut s = Scheduler::new();
        let (at, action) = run(&mut s, 0.0, 120.0 * MIN, 1.0).unwrap();
        assert_eq!(action, Action::Show);
        assert_eq!(at, 60.0 * MIN);
        assert_eq!(s.status(at, &T), Status::Showing);
    }

    #[test]
    fn no_reminder_without_keyboard_activity() {
        let mut s = Scheduler::new();
        assert_eq!(run(&mut s, 0.0, 300.0 * MIN, 31.0 * MIN), None);
        assert_eq!(s.status(300.0 * MIN, &T), Status::Waiting);
    }

    #[test]
    fn countdown_restarts_after_a_break() {
        let mut s = Scheduler::new();
        // 50 minutes of work, then away for 35 minutes.
        assert_eq!(run(&mut s, 0.0, 50.0 * MIN, 1.0), None);
        assert_eq!(s.tick(85.0 * MIN, 35.0 * MIN, &T), Action::Nothing);
        // Back at 86 min: the next reminder is a full hour later.
        let (at, action) = run(&mut s, 86.0 * MIN, 300.0 * MIN, 1.0).unwrap();
        assert_eq!(action, Action::Show);
        assert_eq!(at, 146.0 * MIN);
    }

    #[test]
    fn short_idle_periods_do_not_reset_the_countdown() {
        let mut s = Scheduler::new();
        assert_eq!(run(&mut s, 0.0, 30.0 * MIN, 1.0), None);
        // 20 minutes without typing is inside the activity window.
        assert_eq!(run(&mut s, 30.0 * MIN, 50.0 * MIN, 20.0 * MIN), None);
        let (at, _) = run(&mut s, 50.0 * MIN, 300.0 * MIN, 1.0).unwrap();
        assert_eq!(at, 60.0 * MIN);
    }

    #[test]
    fn sleep_counts_as_a_break() {
        let mut s = Scheduler::new();
        assert_eq!(run(&mut s, 0.0, 50.0 * MIN, 1.0), None);
        // The machine sleeps for 8 hours; the idle counter may not reflect it.
        let wake = 50.0 * MIN + 8.0 * 60.0 * MIN;
        assert_eq!(s.tick(wake, 1.0, &T), Action::Nothing);
        let (at, _) = run(&mut s, wake + 5.0, wake + 300.0 * MIN, 1.0).unwrap();
        assert_eq!(at, wake + 5.0 + 60.0 * MIN);
    }

    #[test]
    fn done_starts_a_new_period() {
        let mut s = Scheduler::new();
        let (at, _) = run(&mut s, 0.0, 120.0 * MIN, 1.0).unwrap();
        s.done(at + 2.0 * MIN);
        let (next, action) = run(&mut s, at + 2.0 * MIN, 300.0 * MIN, 1.0).unwrap();
        assert_eq!(action, Action::Show);
        assert_eq!(next, at + 62.0 * MIN);
    }

    #[test]
    fn snooze_reminds_again_soon() {
        let mut s = Scheduler::new();
        let (at, _) = run(&mut s, 0.0, 120.0 * MIN, 1.0).unwrap();
        s.snooze(at, 10.0 * MIN);
        assert_eq!(s.status(at, &T), Status::DueIn(10.0 * MIN));
        let (next, action) = run(&mut s, at, 300.0 * MIN, 1.0).unwrap();
        assert_eq!(action, Action::Show);
        assert_eq!(next, at + 10.0 * MIN);
    }

    #[test]
    fn popup_is_dismissed_when_the_user_leaves() {
        let mut s = Scheduler::new();
        let (at, _) = run(&mut s, 0.0, 120.0 * MIN, 1.0).unwrap();
        assert_eq!(s.tick(at + 5.0, 6.0, &T), Action::Nothing);
        assert_eq!(s.tick(at + 31.0 * MIN, 31.0 * MIN, &T), Action::Dismiss);
        assert_eq!(s.status(at + 31.0 * MIN, &T), Status::Waiting);
    }

    #[test]
    fn paused_never_reminds() {
        let mut s = Scheduler::new();
        s.set_paused(true);
        assert_eq!(run(&mut s, 0.0, 300.0 * MIN, 1.0), None);
        assert_eq!(s.status(300.0 * MIN, &T), Status::Paused);
        s.set_paused(false);
        let (at, _) = run(&mut s, 300.0 * MIN, 600.0 * MIN, 1.0).unwrap();
        assert_eq!(at, 360.0 * MIN);
    }

    #[test]
    fn changing_the_interval_applies_to_the_running_countdown() {
        let mut s = Scheduler::new();
        assert_eq!(run(&mut s, 0.0, 20.0 * MIN, 1.0), None);
        let shorter = Timing {
            reminder: 15.0 * MIN,
            ..T
        };
        assert_eq!(s.tick(20.0 * MIN + 5.0, 1.0, &shorter), Action::Show);
    }
}
