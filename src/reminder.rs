//! The reminder popup: a floating, rounded panel in the middle of the screen.
//!
//! The panel deliberately never takes keyboard focus. The user is typing when
//! it appears, so a focused window would swallow keystrokes and could be
//! dismissed by accident. It is closed with the mouse only.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAnimatablePropertyContainer, NSBackingStoreType, NSColor, NSFloatingWindowLevel, NSFont,
    NSFontWeightMedium, NSFontWeightSemibold, NSImageView, NSLayoutAttribute, NSPanel, NSStackView,
    NSTextAlignment, NSUserInterfaceLayoutOrientation, NSView, NSVisualEffectBlendingMode,
    NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindowCollectionBehavior,
    NSWindowStyleMask,
};
use objc2_foundation::{NSPoint, NSRect, NSSize};

use crate::strings::strings;
use crate::ui;

const WIDTH: f64 = 420.0;
const PADDING: f64 = 32.0;
const CONTENT_WIDTH: f64 = WIDTH - 2.0 * PADDING;
const BADGE: f64 = 84.0;

/// Build the panel. `done` and `snooze` are sent to `target` by the buttons.
pub fn build(
    target: &AnyObject,
    done: Sel,
    snooze: Sel,
    exercise: &str,
    snooze_minutes: i64,
    mtm: MainThreadMarker,
) -> Retained<NSPanel> {
    let s = strings();

    let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
        NSPanel::alloc(mtm),
        NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(WIDTH, 320.0)),
        NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
        NSBackingStoreType::Buffered,
        false,
    );
    unsafe { panel.setReleasedWhenClosed(false) };
    panel.setLevel(NSFloatingWindowLevel);
    panel.setOpaque(false);
    panel.setBackgroundColor(Some(&NSColor::clearColor()));
    panel.setHasShadow(true);
    panel.setMovableByWindowBackground(true);
    panel.setHidesOnDeactivate(false);
    panel.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );

    // Frosted, rounded background.
    let background = NSVisualEffectView::new(mtm);
    background.setMaterial(NSVisualEffectMaterial::Popover);
    background.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    background.setState(NSVisualEffectState::Active);
    background.setWantsLayer(true);
    if let Some(layer) = background.layer() {
        layer.setCornerRadius(22.0);
        layer.setMasksToBounds(true);
    }

    // A tinted circle with a figure in it.
    let accent = NSColor::controlAccentColor();
    let badge = NSView::new(mtm);
    badge.setWantsLayer(true);
    if let Some(layer) = badge.layer() {
        layer.setCornerRadius(BADGE / 2.0);
        layer.setBackgroundColor(Some(&accent.colorWithAlphaComponent(0.16).CGColor()));
    }
    badge.setTranslatesAutoresizingMaskIntoConstraints(false);
    badge
        .widthAnchor()
        .constraintEqualToConstant(BADGE)
        .setActive(true);
    badge
        .heightAnchor()
        .constraintEqualToConstant(BADGE)
        .setActive(true);
    let figure = ui::symbol(
        &["figure.cooldown", "figure.flexibility", "figure.walk"],
        40.0,
        unsafe { NSFontWeightMedium },
    );
    if let Some(figure) = figure {
        let image_view = NSImageView::imageViewWithImage(&figure, mtm);
        image_view.setContentTintColor(Some(&accent));
        image_view.setTranslatesAutoresizingMaskIntoConstraints(false);
        badge.addSubview(&image_view);
        image_view
            .centerXAnchor()
            .constraintEqualToAnchor(&badge.centerXAnchor())
            .setActive(true);
        image_view
            .centerYAnchor()
            .constraintEqualToAnchor(&badge.centerYAnchor())
            .setActive(true);
    }

    let title = ui::label(
        s.reminder_title,
        &NSFont::systemFontOfSize_weight(24.0, unsafe { NSFontWeightSemibold }),
        &NSColor::labelColor(),
        mtm,
    );
    let subtitle = ui::wrapping_label(
        s.reminder_subtitle,
        &NSFont::systemFontOfSize(13.0),
        &NSColor::secondaryLabelColor(),
        CONTENT_WIDTH,
        NSTextAlignment::Center,
        mtm,
    );

    // The suggested exercise, on a subtle card.
    let card = NSView::new(mtm);
    card.setWantsLayer(true);
    if let Some(layer) = card.layer() {
        layer.setCornerRadius(12.0);
        layer.setBackgroundColor(Some(
            &NSColor::labelColor()
                .colorWithAlphaComponent(0.07)
                .CGColor(),
        ));
    }
    let exercise_label = ui::wrapping_label(
        exercise,
        &NSFont::systemFontOfSize_weight(15.0, unsafe { NSFontWeightMedium }),
        &NSColor::labelColor(),
        CONTENT_WIDTH - 36.0,
        NSTextAlignment::Center,
        mtm,
    );
    card.addSubview(&exercise_label);
    ui::pin(&exercise_label, &card, 18.0, 16.0);

    let snooze_button = ui::pill_button(
        &s.snooze(snooze_minutes),
        target,
        snooze,
        &NSColor::labelColor().colorWithAlphaComponent(0.12),
        &NSColor::labelColor(),
        mtm,
    );
    let done_button = ui::pill_button(s.done, target, done, &accent, &NSColor::whiteColor(), mtm);
    let buttons = NSStackView::stackViewWithViews(
        &ui::views(&[ui::view(&*snooze_button), ui::view(&*done_button)]),
        mtm,
    );
    buttons.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    buttons.setSpacing(12.0);

    let stack = NSStackView::stackViewWithViews(
        &ui::views(&[
            ui::view(&*badge),
            ui::view(&*title),
            ui::view(&*subtitle),
            ui::view(&*card),
            ui::view(&*buttons),
        ]),
        mtm,
    );
    stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    stack.setAlignment(NSLayoutAttribute::CenterX);
    stack.setSpacing(10.0);
    stack.setCustomSpacing_afterView(18.0, &badge);
    stack.setCustomSpacing_afterView(20.0, &subtitle);
    stack.setCustomSpacing_afterView(24.0, &card);

    background.addSubview(&stack);
    ui::pin(&stack, &background, PADDING, PADDING);
    panel.setContentView(Some(&background));
    panel.layoutIfNeeded();
    panel.center();
    panel
}

/// Fade the panel in without activating the app or taking focus.
pub fn present(panel: &NSPanel) {
    panel.setAlphaValue(0.0);
    panel.orderFrontRegardless();
    panel.animator().setAlphaValue(1.0);
}
