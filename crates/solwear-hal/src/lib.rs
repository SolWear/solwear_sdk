//! SolWear HAL — the boundary that lets the *same* SolWear OS run on the
//! ESP32-S3 device and inside the desktop emulator.
//!
//! - [`Canvas`] is portable: identical pixel output on device and emulator.
//! - The `*Hal` traits + [`Platform`] are the seams each backend fills in:
//!   the device backend talks ST7789/GPIO/ADC/PN532; the emulator backend
//!   talks window/keyboard/slider/injected-tags.

mod canvas;
mod platform;
mod secure;

pub use canvas::{colors, Canvas};
pub use platform::{BatteryHal, ButtonHal, DisplayHal, NfcHal, Platform, SerialHal};
pub use secure::{SeError, SecureElement};

/// Physical panel geometry (ST7789 1.3" IPS on Prototype 2).
pub const LCD_W: usize = 240;
pub const LCD_H: usize = 240;
pub const STATUS_BAR_H: usize = 20;
/// RGB565 framebuffer length in pixels.
pub const FB_LEN: usize = LCD_W * LCD_H;

/// One decoded button gesture. Mirrors the four active-low tactile buttons
/// (K1..K4) plus the long-hold variants the firmware decodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonEvent {
    Up,       // K1
    Down,     // K2
    Select,   // K3
    Back,     // K4
    UpHold,   // K1 held
    BackHold, // K4 held
}

/// An NFC tag seen by the PN532 (or injected by the emulator).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NfcTag {
    pub uid: Vec<u8>,
    pub payload: Vec<u8>,
}
