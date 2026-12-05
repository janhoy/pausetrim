//! User settings, stored in the standard macOS user defaults.
//!
//! They can also be changed from a terminal, e.g.
//! `defaults write io.github.janhoy.pausetrim reminderIntervalMinutes -int 45`.

use objc2_foundation::{NSString, NSUserDefaults};

use crate::scheduler::Timing;

/// One integer setting, in minutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Minutes {
    pub key: &'static str,
    pub default: i64,
    pub min: i64,
    pub max: i64,
}

pub const REMINDER_INTERVAL: Minutes = Minutes {
    key: "reminderIntervalMinutes",
    default: 60,
    min: 1,
    max: 480,
};
pub const ACTIVITY_WINDOW: Minutes = Minutes {
    key: "activityWindowMinutes",
    default: 30,
    min: 1,
    max: 240,
};
pub const SNOOZE: Minutes = Minutes {
    key: "snoozeMinutes",
    default: 10,
    min: 1,
    max: 120,
};

const SOUND_KEY: &str = "soundEnabled";

impl Minutes {
    pub fn get(&self) -> i64 {
        let defaults = NSUserDefaults::standardUserDefaults();
        let key = NSString::from_str(self.key);
        if defaults.objectForKey(&key).is_none() {
            return self.default;
        }
        (defaults.integerForKey(&key) as i64).clamp(self.min, self.max)
    }

    /// Store the value, clamped to the allowed range. Returns what was stored.
    pub fn set(&self, value: i64) -> i64 {
        let value = value.clamp(self.min, self.max);
        let key = NSString::from_str(self.key);
        NSUserDefaults::standardUserDefaults().setInteger_forKey(value as isize, &key);
        value
    }

    pub fn seconds(&self) -> f64 {
        self.get() as f64 * 60.0
    }
}

pub fn timing() -> Timing {
    Timing {
        reminder: REMINDER_INTERVAL.seconds(),
        activity_window: ACTIVITY_WINDOW.seconds(),
    }
}

pub fn sound_enabled() -> bool {
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str(SOUND_KEY);
    defaults.objectForKey(&key).is_none() || defaults.boolForKey(&key)
}

pub fn set_sound_enabled(enabled: bool) {
    let key = NSString::from_str(SOUND_KEY);
    NSUserDefaults::standardUserDefaults().setBool_forKey(enabled, &key);
}
