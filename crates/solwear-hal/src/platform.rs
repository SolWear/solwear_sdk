//! Platform seams. The device backend and the emulator backend each provide
//! one implementation of every trait here; `SolWearOs<P: Platform>` is written
//! once against these and runs unchanged on both.

use crate::{ButtonEvent, NfcTag};

/// Push finished frames + control the backlight.
pub trait DisplayHal {
    fn init(&mut self);
    fn set_backlight(&mut self, percent: u8);
    /// Present a completed RGB565 framebuffer (`LCD_W * LCD_H` pixels).
    fn present(&mut self, framebuffer: &[u16]);
}

/// Decoded button gestures (debounce/hold handled by the backend).
pub trait ButtonHal {
    fn init(&mut self);
    fn poll(&mut self) -> Option<ButtonEvent>;
}

/// Battery / charger sense.
pub trait BatteryHal {
    fn init(&mut self);
    fn update(&mut self);
    fn millivolts(&self) -> u16;
    fn charging(&self) -> bool;
}

/// NFC front-end (lazy: stays powered off until enabled).
pub trait NfcHal {
    fn init(&mut self);
    fn set_enabled(&mut self, on: bool);
    fn poll(&mut self) -> Option<NfcTag>;
}

/// Line-based control channel. On device this is USB-CDC; in the emulator it
/// is a local TCP socket. The wire protocol (status heartbeat, commands) is
/// identical, so the service tool cannot tell them apart.
pub trait SerialHal {
    /// Next inbound command line, if any (non-blocking).
    fn poll_line(&mut self) -> Option<String>;
    /// Emit one outbound line (`[STATUS] ...`, `[HAL] ...`, results, errors).
    fn emit(&mut self, line: &str);
}

/// Bundles every peripheral for one target and drives the run-loop cadence.
pub trait Platform {
    type Display: DisplayHal;
    type Buttons: ButtonHal;
    type Battery: BatteryHal;
    type Nfc: NfcHal;
    type Serial: SerialHal;

    fn display(&mut self) -> &mut Self::Display;
    fn buttons(&mut self) -> &mut Self::Buttons;
    fn battery(&mut self) -> &mut Self::Battery;
    fn nfc(&mut self) -> &mut Self::Nfc;
    fn serial(&mut self) -> &mut Self::Serial;

    /// Milliseconds since boot (monotonic).
    fn now_ms(&self) -> u64;
    /// Yield until the next frame (~33 ms for 30 fps).
    fn delay_ms(&mut self, ms: u32);
    /// Loop guard. Device: always true. Emulator: false once window closes.
    fn should_run(&self) -> bool;
    /// Free heap in bytes, for the status heartbeat.
    fn free_heap(&self) -> u32;
}
