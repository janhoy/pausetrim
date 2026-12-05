//! Pausetrim: a macOS menu bar app that reminds you to do exercises while you
//! are working at the keyboard.

#![allow(unused_unsafe)]

mod activity;
mod config;
mod login_item;
mod reminder;
mod scheduler;
mod settings;
mod strings;
mod ui;

use std::cell::{Cell, OnceCell, RefCell};
use std::time::{SystemTime, UNIX_EPOCH};

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{define_class, msg_send, sel, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSButton, NSControl,
    NSControlStateValueOn, NSFontWeightRegular, NSMenu, NSMenuItem, NSPanel, NSSound, NSStatusBar,
    NSStatusItem, NSVariableStatusItemLength,
};
use objc2_foundation::{
    ns_string, NSNotification, NSObject, NSObjectProtocol, NSRunLoop, NSRunLoopCommonModes,
    NSString, NSTimer,
};

use scheduler::{Action, Scheduler, Status};
use settings::SettingsWindow;
use strings::strings;

/// How often the keyboard idle time is checked, in seconds.
const TICK_SECONDS: f64 = 5.0;

fn now() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

struct Ivars {
    scheduler: RefCell<Scheduler>,
    status_item: OnceCell<Retained<NSStatusItem>>,
    status_line: OnceCell<Retained<NSMenuItem>>,
    pause_item: OnceCell<Retained<NSMenuItem>>,
    reminder: RefCell<Option<Retained<NSPanel>>>,
    settings: RefCell<Option<SettingsWindow>>,
    next_exercise: Cell<usize>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and AppDelegate does
    // not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PausetrimAppDelegate"]
    #[ivars = Ivars]
    struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            self.build_status_item();
            self.start_timer();
            self.on_tick();

            // Handy for trying out the windows without waiting an hour.
            for arg in std::env::args().skip(1) {
                match arg.as_str() {
                    "--show-reminder" => self.show_reminder_now(),
                    "--show-settings" => self.open_settings(),
                    _ => {}
                }
                // Developer aid: write PNGs of the open windows and quit.
                if let Some(dir) = arg.strip_prefix("--snapshot=") {
                    self.snapshot(dir);
                    std::process::exit(0);
                }
            }
        }
    }

    impl AppDelegate {
        #[unsafe(method(tick:))]
        fn tick(&self, _timer: &NSTimer) {
            self.on_tick();
        }

        #[unsafe(method(reminderDone:))]
        fn reminder_done(&self, _sender: Option<&AnyObject>) {
            self.ivars().scheduler.borrow_mut().done(now());
            self.close_reminder();
            self.update_menu();
        }

        #[unsafe(method(reminderSnooze:))]
        fn reminder_snooze(&self, _sender: Option<&AnyObject>) {
            let seconds = config::SNOOZE.seconds();
            self.ivars().scheduler.borrow_mut().snooze(now(), seconds);
            self.close_reminder();
            self.update_menu();
        }

        #[unsafe(method(showReminderNow:))]
        fn show_reminder_now_action(&self, _sender: Option<&AnyObject>) {
            self.show_reminder_now();
        }

        #[unsafe(method(togglePause:))]
        fn toggle_pause(&self, _sender: Option<&AnyObject>) {
            {
                let mut scheduler = self.ivars().scheduler.borrow_mut();
                let paused = scheduler.is_paused();
                scheduler.set_paused(!paused);
            }
            self.close_reminder();
            self.on_tick();
        }

        #[unsafe(method(openSettings:))]
        fn open_settings_action(&self, _sender: Option<&AnyObject>) {
            self.open_settings();
        }

        #[unsafe(method(minutesChanged:))]
        fn minutes_changed(&self, sender: &NSControl) {
            if let Some(setting) = settings::ROWS.get(sender.tag() as usize) {
                setting.set(sender.integerValue() as i64);
            }
            self.refresh_settings();
            self.on_tick();
        }

        #[unsafe(method(toggleLogin:))]
        fn toggle_login(&self, sender: &NSButton) {
            if let Err(error) = login_item::set_enabled(sender.state() == NSControlStateValueOn) {
                eprintln!("pausetrim: could not change the login item: {error}");
            }
            self.refresh_settings();
        }

        #[unsafe(method(toggleSound:))]
        fn toggle_sound(&self, sender: &NSButton) {
            config::set_sound_enabled(sender.state() == NSControlStateValueOn);
        }
    }
);

impl AppDelegate {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            scheduler: RefCell::new(Scheduler::new()),
            status_item: OnceCell::new(),
            status_line: OnceCell::new(),
            pause_item: OnceCell::new(),
            reminder: RefCell::new(None),
            settings: RefCell::new(None),
            // Start at a different exercise each launch.
            next_exercise: Cell::new(now() as usize),
        });
        // SAFETY: NSObject's `init` is the designated initializer.
        unsafe { msg_send![super(this), init] }
    }

    fn menu_item(&self, title: &str, action: Option<objc2::runtime::Sel>) -> Retained<NSMenuItem> {
        let item = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                action,
                ns_string!(""),
            )
        };
        if action.is_some() {
            unsafe { item.setTarget(Some(self)) };
        }
        item
    }

    fn build_status_item(&self) {
        let mtm = self.mtm();
        let s = strings();
        let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(button) = item.button(mtm) {
            let icon = ui::symbol(
                &["figure.cooldown", "figure.flexibility", "figure.walk"],
                15.0,
                unsafe { NSFontWeightRegular },
            );
            match icon {
                Some(icon) => button.setImage(Some(&icon)),
                None => button.setTitle(ns_string!("Pausetrim")),
            }
        }

        let menu = NSMenu::new(mtm);
        // An item without an action is shown greyed out: the status line.
        let status_line = self.menu_item("", None);
        let pause_item = self.menu_item(s.pause, Some(sel!(togglePause:)));
        menu.addItem(&status_line);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&self.menu_item(s.show_now, Some(sel!(showReminderNow:))));
        menu.addItem(&pause_item);
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        menu.addItem(&self.menu_item(s.settings, Some(sel!(openSettings:))));
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        let quit = unsafe {
            NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                &NSString::from_str(s.quit),
                Some(sel!(terminate:)),
                ns_string!("q"),
            )
        };
        menu.addItem(&quit);
        item.setMenu(Some(&menu));

        let ivars = self.ivars();
        let _ = ivars.status_item.set(item);
        let _ = ivars.status_line.set(status_line);
        let _ = ivars.pause_item.set(pause_item);
    }

    fn start_timer(&self) {
        let timer = unsafe {
            NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(
                TICK_SECONDS,
                self,
                sel!(tick:),
                None,
                true,
            )
        };
        timer.setTolerance(1.0);
        // Common modes keep the timer running while a menu is open.
        unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    }

    fn on_tick(&self) {
        let idle = activity::seconds_since_last_keypress();
        let action = self
            .ivars()
            .scheduler
            .borrow_mut()
            .tick(now(), idle, &config::timing());
        match action {
            Action::Show => self.show_reminder(),
            Action::Dismiss => self.close_reminder(),
            Action::Nothing => {}
        }
        self.update_menu();
    }

    fn update_menu(&self) {
        let s = strings();
        let ivars = self.ivars();
        let scheduler = ivars.scheduler.borrow();
        let text = match scheduler.status(now(), &config::timing()) {
            Status::Paused => s.paused.to_string(),
            Status::Waiting => s.waiting.to_string(),
            Status::Showing => s.showing.to_string(),
            Status::DueIn(seconds) if seconds < 60.0 => s.next_soon.to_string(),
            Status::DueIn(seconds) => s.next_in((seconds / 60.0).round() as i64),
        };
        if let Some(line) = ivars.status_line.get() {
            line.setTitle(&NSString::from_str(&text));
        }
        if let Some(item) = ivars.pause_item.get() {
            let title = if scheduler.is_paused() {
                s.resume
            } else {
                s.pause
            };
            item.setTitle(&NSString::from_str(title));
        }
    }

    fn show_reminder_now(&self) {
        self.ivars().scheduler.borrow_mut().force_show();
        self.show_reminder();
        self.update_menu();
    }

    fn show_reminder(&self) {
        self.close_reminder();
        let ivars = self.ivars();
        let exercises = strings().exercises;
        let index = ivars.next_exercise.get();
        ivars.next_exercise.set(index.wrapping_add(1));

        let panel = reminder::build(
            self,
            sel!(reminderDone:),
            sel!(reminderSnooze:),
            exercises[index % exercises.len()],
            config::SNOOZE.get(),
            self.mtm(),
        );
        reminder::present(&panel);
        if config::sound_enabled() {
            if let Some(sound) = NSSound::soundNamed(ns_string!("Glass")) {
                sound.setVolume(0.4);
                sound.play();
            }
        }
        *ivars.reminder.borrow_mut() = Some(panel);
    }

    fn close_reminder(&self) {
        if let Some(panel) = self.ivars().reminder.borrow_mut().take() {
            panel.close();
        }
    }

    fn open_settings(&self) {
        let mtm = self.mtm();
        let mut settings = self.ivars().settings.borrow_mut();
        let settings = settings.get_or_insert_with(|| {
            SettingsWindow::new(
                self,
                &settings::Actions {
                    minutes_changed: sel!(minutesChanged:),
                    toggle_login: sel!(toggleLogin:),
                    toggle_sound: sel!(toggleSound:),
                    test_reminder: sel!(showReminderNow:),
                },
                mtm,
            )
        });
        settings.refresh();
        // A menu bar app is never active on its own, so ask for it.
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        settings.window.makeKeyAndOrderFront(None);
    }

    fn snapshot(&self, dir: &str) {
        let ivars = self.ivars();
        if let Some(panel) = ivars.reminder.borrow().as_ref() {
            ui::snapshot(panel, &format!("{dir}/reminder.png"));
        }
        if let Some(settings) = ivars.settings.borrow().as_ref() {
            ui::snapshot(&settings.window, &format!("{dir}/settings.png"));
        }
    }

    fn refresh_settings(&self) {
        if let Some(settings) = self.ivars().settings.borrow().as_ref() {
            settings.refresh();
        }
    }
}

fn main() {
    let mtm = MainThreadMarker::new().expect("must run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    // No Dock icon and no main menu: the app lives in the menu bar.
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let delegate = AppDelegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
