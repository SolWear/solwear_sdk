//! FFI to the stable C firmware (SolWearOS v1.4), compiled by build.rs. The C
//! firmware runs its own `app_main` loop on a background thread; we read its
//! framebuffer and inject buttons/battery. Logs are mirrored into a queue.

use std::collections::VecDeque;
use std::ffi::{c_char, CStr};
use std::sync::{LazyLock, Mutex};

extern "C" {
    fn csw_boot();
    fn csw_get_fb(dst: *mut u16);
    fn csw_inject_button(ev: i32);
    fn csw_set_battery(mv: i32, charging: i32);
    fn csw_set_log_sink(sink: extern "C" fn(*const c_char));
}

pub const FB_W: usize = 240;
pub const FB_H: usize = 240;
pub const FB_LEN: usize = FB_W * FB_H;

// btn_event_t values from hal_buttons.h
pub const BTN_K1: i32 = 1;
pub const BTN_K2: i32 = 2;
pub const BTN_K3: i32 = 3;
pub const BTN_K4: i32 = 4;
pub const BTN_K1_HOLD: i32 = 8;
pub const BTN_K4_HOLD: i32 = 9;

static LOG: LazyLock<Mutex<VecDeque<String>>> = LazyLock::new(|| Mutex::new(VecDeque::new()));
static BOOTED: Mutex<bool> = Mutex::new(false);

extern "C" fn log_sink(line: *const c_char) {
    if line.is_null() {
        return;
    }
    let s = unsafe { CStr::from_ptr(line) }.to_string_lossy().into_owned();
    let mut q = LOG.lock().unwrap();
    q.push_back(s);
    while q.len() > 500 {
        q.pop_front();
    }
}

/// Boot the C firmware thread (idempotent).
pub fn boot() {
    let mut b = BOOTED.lock().unwrap();
    if *b {
        return;
    }
    *b = true;
    unsafe {
        csw_set_log_sink(log_sink);
        csw_boot();
    }
}

pub fn framebuffer_into(dst: &mut [u16]) {
    unsafe { csw_get_fb(dst.as_mut_ptr()) }
}
pub fn inject_button(ev: i32) {
    unsafe { csw_inject_button(ev) }
}
pub fn set_battery(mv: u16, charging: bool) {
    unsafe { csw_set_battery(mv as i32, charging as i32) }
}
pub fn log_drain() -> Vec<String> {
    LOG.lock().unwrap().drain(..).collect()
}
