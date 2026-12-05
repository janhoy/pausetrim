//! Small AppKit helpers shared by the windows.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, Message};
use objc2_app_kit::{
    NSBitmapImageFileType, NSButton, NSColor, NSFont, NSFontWeightMedium, NSImage,
    NSImageSymbolConfiguration, NSLayoutConstraint, NSTextAlignment, NSTextField, NSView, NSWindow,
};
use objc2_foundation::{NSArray, NSDictionary, NSString};

/// Upcast any view to a retained `NSView`.
pub fn view<T: Message + AsRef<NSView>>(v: &T) -> Retained<NSView> {
    v.as_ref().retain()
}

pub fn views(items: &[Retained<NSView>]) -> Retained<NSArray<NSView>> {
    NSArray::from_retained_slice(items)
}

pub fn label(
    text: &str,
    font: &NSFont,
    color: &NSColor,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(font));
    label.setTextColor(Some(color));
    label
}

/// A centered label that wraps to several lines at `width` points.
pub fn wrapping_label(
    text: &str,
    font: &NSFont,
    color: &NSColor,
    width: f64,
    alignment: NSTextAlignment,
    mtm: MainThreadMarker,
) -> Retained<NSTextField> {
    let label = NSTextField::wrappingLabelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(font));
    label.setTextColor(Some(color));
    label.setAlignment(alignment);
    label.setSelectable(false);
    label.setPreferredMaxLayoutWidth(width);
    label.setTranslatesAutoresizingMaskIntoConstraints(false);
    label
        .widthAnchor()
        .constraintEqualToConstant(width)
        .setActive(true);
    label
}

/// The first of `names` that exists as an SF Symbol on this macOS version.
pub fn symbol(names: &[&str], point_size: f64, weight: f64) -> Option<Retained<NSImage>> {
    let image = names.iter().find_map(|name| {
        NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
    })?;
    let config = NSImageSymbolConfiguration::configurationWithPointSize_weight(point_size, weight);
    image.imageWithSymbolConfiguration(&config)
}

/// A flat, pill-shaped button with its own colors.
///
/// Standard push buttons lose their accent color in a window that is not
/// key, which the reminder panel never is, so this one draws its own.
pub fn pill_button(
    title: &str,
    target: &AnyObject,
    action: Sel,
    background: &NSColor,
    text: &NSColor,
    mtm: MainThreadMarker,
) -> Retained<NSButton> {
    const HEIGHT: f64 = 36.0;
    let button = unsafe {
        NSButton::buttonWithTitle_target_action(
            &NSString::from_str(title),
            Some(target),
            Some(action),
            mtm,
        )
    };
    button.setBordered(false);
    button.setFont(Some(&NSFont::systemFontOfSize_weight(14.0, unsafe {
        NSFontWeightMedium
    })));
    button.setContentTintColor(Some(text));
    button.setWantsLayer(true);
    if let Some(layer) = button.layer() {
        layer.setCornerRadius(HEIGHT / 2.0);
        layer.setBackgroundColor(Some(&background.CGColor()));
    }
    button.setTranslatesAutoresizingMaskIntoConstraints(false);
    button
        .heightAnchor()
        .constraintEqualToConstant(HEIGHT)
        .setActive(true);
    button
        .widthAnchor()
        .constraintEqualToConstant(150.0)
        .setActive(true);
    button
}

/// Pin `inner` to all edges of `outer` with the given insets.
pub fn pin(inner: &NSView, outer: &NSView, horizontal: f64, vertical: f64) {
    inner.setTranslatesAutoresizingMaskIntoConstraints(false);
    let constraints = [
        inner
            .leadingAnchor()
            .constraintEqualToAnchor_constant(&outer.leadingAnchor(), horizontal),
        outer
            .trailingAnchor()
            .constraintEqualToAnchor_constant(&inner.trailingAnchor(), horizontal),
        inner
            .topAnchor()
            .constraintEqualToAnchor_constant(&outer.topAnchor(), vertical),
        outer
            .bottomAnchor()
            .constraintEqualToAnchor_constant(&inner.bottomAnchor(), vertical),
    ];
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&constraints));
}

/// Render the contents of `window` to a PNG file. The blurred background of
/// a visual effect view is not captured, only the views themselves.
pub fn snapshot(window: &NSWindow, path: &str) {
    let Some(content) = window.contentView() else {
        return;
    };
    // The frame view around the content draws the window background.
    let content = unsafe { content.superview() }.unwrap_or(content);
    content.layoutSubtreeIfNeeded();
    let bounds = content.bounds();
    let Some(bitmap) = content.bitmapImageRepForCachingDisplayInRect(bounds) else {
        return;
    };
    content.cacheDisplayInRect_toBitmapImageRep(bounds, &bitmap);
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    };
    if let Some(png) = png {
        png.writeToFile_atomically(&NSString::from_str(path), true);
    }
}
