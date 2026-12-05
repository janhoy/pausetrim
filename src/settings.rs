//! The settings window.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSBackingStoreType, NSButton, NSColor, NSControlStateValueOff, NSControlStateValueOn, NSFont,
    NSGridCellPlacement, NSGridView, NSLayoutAttribute, NSStackView, NSStepper, NSTextAlignment,
    NSTextField, NSUserInterfaceLayoutOrientation, NSView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString};

use crate::config::{self, Minutes};
use crate::login_item;
use crate::strings::strings;
use crate::ui;

/// The settings shown as rows; a control's tag is its index here.
pub const ROWS: [Minutes; 3] = [
    config::REMINDER_INTERVAL,
    config::ACTIVITY_WINDOW,
    config::SNOOZE,
];

const WIDTH: f64 = 400.0;

/// Selectors sent to the target by the controls.
pub struct Actions {
    pub minutes_changed: Sel,
    pub toggle_login: Sel,
    pub toggle_sound: Sel,
    pub test_reminder: Sel,
}

pub struct SettingsWindow {
    pub window: Retained<NSWindow>,
    fields: Vec<(Retained<NSTextField>, Retained<NSStepper>)>,
    login: Retained<NSButton>,
    sound: Retained<NSButton>,
}

fn state(on: bool) -> isize {
    if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    }
}

impl SettingsWindow {
    pub fn new(target: &AnyObject, actions: &Actions, mtm: MainThreadMarker) -> Self {
        let s = strings();
        let body = NSFont::systemFontOfSize(NSFont::systemFontSize());
        let label_color = NSColor::labelColor();

        let titles = [s.remind_every, s.only_if_active, s.snooze_for];
        let mut fields = Vec::new();
        let mut rows: Vec<Retained<NSArray<NSView>>> = Vec::new();
        for (index, (setting, title)) in ROWS.iter().zip(titles).enumerate() {
            let field = NSTextField::textFieldWithString(&NSString::new(), mtm);
            field.setAlignment(NSTextAlignment::Right);
            field.setTag(index as isize);
            unsafe {
                field.setTarget(Some(target));
                field.setAction(Some(actions.minutes_changed));
            }
            if let Some(cell) = field.cell() {
                // Also apply the value when tabbing or clicking away.
                cell.setSendsActionOnEndEditing(true);
            }
            field.setTranslatesAutoresizingMaskIntoConstraints(false);
            field
                .widthAnchor()
                .constraintEqualToConstant(52.0)
                .setActive(true);

            let stepper = NSStepper::new(mtm);
            stepper.setMinValue(setting.min as f64);
            stepper.setMaxValue(setting.max as f64);
            stepper.setIncrement(if setting.max > 120 { 5.0 } else { 1.0 });
            stepper.setValueWraps(false);
            stepper.setTag(index as isize);
            unsafe {
                stepper.setTarget(Some(target));
                stepper.setAction(Some(actions.minutes_changed));
            }

            let input = NSStackView::stackViewWithViews(
                &ui::views(&[
                    ui::view(&*field),
                    ui::view(&*stepper),
                    ui::view(&*ui::label(s.minutes, &body, &label_color, mtm)),
                ]),
                mtm,
            );
            input.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
            input.setSpacing(4.0);
            input.setCustomSpacing_afterView(8.0, &stepper);

            rows.push(ui::views(&[
                ui::view(&*ui::label(title, &body, &label_color, mtm)),
                ui::view(&*input),
            ]));
            fields.push((field, stepper));
        }

        let login = unsafe {
            NSButton::checkboxWithTitle_target_action(
                &NSString::from_str(s.launch_at_login),
                Some(target),
                Some(actions.toggle_login),
                mtm,
            )
        };
        login.setEnabled(login_item::is_available());
        let sound = unsafe {
            NSButton::checkboxWithTitle_target_action(
                &NSString::from_str(s.play_sound),
                Some(target),
                Some(actions.toggle_sound),
                mtm,
            )
        };
        for checkbox in [&login, &sound] {
            rows.push(ui::views(&[
                ui::view(&*NSView::new(mtm)),
                ui::view(&**checkbox),
            ]));
        }

        let grid = NSGridView::gridViewWithViews(&NSArray::from_retained_slice(&rows), mtm);
        grid.setRowSpacing(10.0);
        grid.setColumnSpacing(8.0);
        grid.columnAtIndex(0)
            .setXPlacement(NSGridCellPlacement::Trailing);
        grid.setYPlacement(NSGridCellPlacement::Center);
        grid.rowAtIndex(ROWS.len() as isize).setTopPadding(6.0);

        let hint = ui::wrapping_label(
            s.hint,
            &NSFont::systemFontOfSize(NSFont::smallSystemFontSize()),
            &NSColor::secondaryLabelColor(),
            WIDTH,
            NSTextAlignment::Left,
            mtm,
        );
        let test = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(s.test_reminder),
                Some(target),
                Some(actions.test_reminder),
                mtm,
            )
        };

        let stack = NSStackView::stackViewWithViews(
            &ui::views(&[ui::view(&*grid), ui::view(&*hint), ui::view(&*test)]),
            mtm,
        );
        stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
        stack.setAlignment(NSLayoutAttribute::CenterX);
        stack.setSpacing(18.0);

        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH + 48.0, 300.0)),
                NSWindowStyleMask::Titled | NSWindowStyleMask::Closable,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(&NSString::from_str(s.settings_title));
        let content = NSView::new(mtm);
        content.addSubview(&stack);
        ui::pin(&stack, &content, 24.0, 22.0);
        window.setContentView(Some(&content));
        window.layoutIfNeeded();
        window.center();

        let this = Self {
            window,
            fields,
            login,
            sound,
        };
        this.refresh();
        this
    }

    /// Update all controls from the stored settings.
    pub fn refresh(&self) {
        for (setting, (field, stepper)) in ROWS.iter().zip(&self.fields) {
            let value = setting.get() as isize;
            field.setIntegerValue(value);
            stepper.setIntegerValue(value);
        }
        self.login.setState(state(login_item::is_enabled()));
        self.sound.setState(state(config::sound_enabled()));
    }
}
