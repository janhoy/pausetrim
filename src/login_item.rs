//! "Launch at login" through `SMAppService` (macOS 13+).
//!
//! This only works when running from an app bundle, so everything here
//! degrades to "unavailable" when started with `cargo run`.

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSBundle, NSError};

// SMAppServiceStatus::SMAppServiceStatusEnabled
const STATUS_ENABLED: isize = 1;

fn service() -> Option<Retained<AnyObject>> {
    let class = AnyClass::get(c"SMAppService")?;
    NSBundle::mainBundle().bundleIdentifier()?;
    // SAFETY: `+[SMAppService mainAppService]` returns a non-null object.
    unsafe { msg_send![class, mainAppService] }
}

pub fn is_available() -> bool {
    service().is_some()
}

pub fn is_enabled() -> bool {
    service().is_some_and(|service| {
        // SAFETY: `-[SMAppService status]` returns an NSInteger enum.
        let status: isize = unsafe { msg_send![&*service, status] };
        status == STATUS_ENABLED
    })
}

pub fn set_enabled(enabled: bool) -> Result<(), String> {
    let service = service().ok_or("not running from an app bundle")?;
    // SAFETY: both methods take an NSError out-parameter and return BOOL.
    let result: Result<(), Retained<NSError>> = unsafe {
        if enabled {
            msg_send![&*service, registerAndReturnError: _]
        } else {
            msg_send![&*service, unregisterAndReturnError: _]
        }
    };
    result.map_err(|error| error.localizedDescription().to_string())
}
