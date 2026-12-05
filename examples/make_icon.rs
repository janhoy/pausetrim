//! Draws the app icon as a 1024x1024 PNG.
//!
//! Run through `scripts/make-icon.sh`, which also converts it to `.icns`.

#![allow(deprecated, unused_unsafe)]

use objc2::AnyThread;
use objc2_app_kit::{
    NSBezierPath, NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSFontWeightMedium, NSGradient,
    NSImage, NSImageSymbolConfiguration,
};
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSSize, NSString};

const SIZE: f64 = 1024.0;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: make_icon <output.png>");

    let canvas = NSImage::initWithSize(NSImage::alloc(), NSSize::new(SIZE, SIZE));
    canvas.lockFocus();

    // The standard macOS icon shape: a rounded square with some margin.
    let inset = 100.0;
    let side = SIZE - 2.0 * inset;
    let shape = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
        NSRect::new(NSPoint::new(inset, inset), NSSize::new(side, side)),
        185.0,
        185.0,
    );
    let top = NSColor::colorWithSRGBRed_green_blue_alpha(0.20, 0.78, 0.62, 1.0);
    let bottom = NSColor::colorWithSRGBRed_green_blue_alpha(0.05, 0.47, 0.60, 1.0);
    let gradient =
        NSGradient::initWithStartingColor_endingColor(NSGradient::alloc(), &bottom, &top)
            .expect("gradient");
    gradient.drawInBezierPath_angle(&shape, 90.0);

    let white = NSColor::whiteColor();
    let config = NSImageSymbolConfiguration::configurationWithPointSize_weight(400.0, unsafe {
        NSFontWeightMedium
    })
    .configurationByApplyingConfiguration(
        &NSImageSymbolConfiguration::configurationWithPaletteColors(&NSArray::from_slice(&[
            &*white,
        ])),
    );
    let figure = ["figure.cooldown", "figure.flexibility", "figure.walk"]
        .iter()
        .find_map(|name| {
            NSImage::imageWithSystemSymbolName_accessibilityDescription(
                &NSString::from_str(name),
                None,
            )
        })
        .and_then(|image| image.imageWithSymbolConfiguration(&config))
        .expect("SF Symbol");
    let natural = figure.size();
    let scale = (520.0 / natural.height).min(520.0 / natural.width);
    let size = NSSize::new(natural.width * scale, natural.height * scale);
    figure.drawInRect(NSRect::new(
        NSPoint::new((SIZE - size.width) / 2.0, (SIZE - size.height) / 2.0),
        size,
    ));

    canvas.unlockFocus();

    let tiff = canvas.TIFFRepresentation().expect("TIFF data");
    let bitmap = NSBitmapImageRep::imageRepWithData(&tiff).expect("bitmap");
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }
    .expect("PNG data");
    assert!(png.writeToFile_atomically(&NSString::from_str(&path), true));
}
