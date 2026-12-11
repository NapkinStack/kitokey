//! The window's ground before WebKit draws (D166): `--color-canvas` of the theme in force, as
//! `ui/tokens.css` resolves it, so a cold start never shows a white frame on a dark desktop.
//! `tests/canvas.rs` holds both values to the stylesheet.

use crate::settings::Appearance;

/// `--color-canvas`, light (`--slate-25`) or dark (`--slate-990`), as red, green, blue.
pub fn canvas(dark: bool) -> (u8, u8, u8) {
    if dark { (0x0F, 0x11, 0x15) } else { (0xF6, 0xF7, 0xFB) }
}

/// Whether the window is dark: the look chosen in Settings, or the system's when none is (D98).
pub fn dark(appearance: Appearance, system_dark: bool) -> bool {
    match appearance {
        Appearance::Light => false,
        Appearance::Dark => true,
        Appearance::System => system_dark,
    }
}

/// The window's ground: the canvas of the theme in force.
pub fn ground(appearance: Appearance, system_dark: bool) -> (u8, u8, u8) {
    canvas(dark(appearance, system_dark))
}
