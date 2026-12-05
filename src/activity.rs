//! Keyboard activity detection.
//!
//! Uses the system-wide "seconds since last event" counter, which needs no
//! Accessibility or Input Monitoring permission and never sees which keys
//! are pressed.

use std::ffi::c_double;

// CGEventSourceStateID::kCGEventSourceStateCombinedSessionState
const COMBINED_SESSION_STATE: i32 = 0;
// CGEventType::kCGEventKeyDown
const KEY_DOWN: u32 = 10;

extern "C" {
    fn CGEventSourceSecondsSinceLastEventType(state_id: i32, event_type: u32) -> c_double;
}

/// Seconds since a key was last pressed on any keyboard.
pub fn seconds_since_last_keypress() -> f64 {
    // SAFETY: plain C function taking two enums by value.
    unsafe { CGEventSourceSecondsSinceLastEventType(COMBINED_SESSION_STATE, KEY_DOWN) }
}

#[cfg(test)]
mod tests {
    #[test]
    fn idle_time_is_a_sane_number() {
        let idle = super::seconds_since_last_keypress();
        assert!(!idle.is_nan() && idle >= 0.0, "idle = {idle}");
    }
}
