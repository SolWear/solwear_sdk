//! SolWear Emulator — desktop app running the real SolWear firmware with a
//! device bezel, physical buttons, live stats, firmware controls and a console.
//!
//! Default build runs the **C stable firmware (v1.4)**, compiled native from the
//! `solwear_os` submodule via `cfw`. Build with `--features rust-fw` to also
//! embed the **Rust firmware (v1.5)** (needs the firmware `emu-support` branch).
//!
//! Keyboard: ↑/↓ = K1/K2, Enter = K3, Backspace = K4, N = NFC(hold K1),
//! L = Lock(hold K4), +/- = battery, C = charge.

mod cfw;

use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, ColorImage, Rounding, Sense, Stroke, TextureHandle, TextureOptions};

#[cfg(feature = "rust-fw")]
use chrono::Timelike;
#[cfg(feature = "rust-fw")]
use solwear_os::buttons::ButtonEvent;
#[cfg(feature = "rust-fw")]
use solwear_os::{emu, SolWearOs};

const FB_W: usize = 240;
const FB_H: usize = 240;
#[cfg(feature = "rust-fw")]
const TICK_DT: f64 = 1.0 / 30.0;

#[derive(Clone, Copy, PartialEq)]
enum Btn { Up, Down, Select, Back, NfcHold, LockHold }

enum Fw {
    C,
    #[cfg(feature = "rust-fw")]
    Rust(Box<SolWearOs>),
}

impl Fw {
    fn name(&self) -> &'static str {
        match self {
            Fw::C => "C stable (v1.4)",
            #[cfg(feature = "rust-fw")]
            Fw::Rust(_) => "Rust (v1.5)",
        }
    }
    fn is_c(&self) -> bool { matches!(self, Fw::C) }
}

#[cfg(feature = "rust-fw")]
fn local_secs_of_day() -> u32 {
    let n = chrono::Local::now();
    n.hour() * 3600 + n.minute() * 60 + n.second()
}

fn rgb565_color(px: u16) -> Color32 {
    let r = ((px >> 11) & 0x1f) as u8;
    let g = ((px >> 5) & 0x3f) as u8;
    let b = (px & 0x1f) as u8;
    Color32::from_rgb((r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2))
}

#[derive(Default, Clone)]
struct Status { batt: u8, volt: f32, heap: u32, uptime: u64, charging: bool }

fn parse_status(line: &str) -> Option<Status> {
    if !line.starts_with("[STATUS]") { return None; }
    let mut s = Status::default();
    for tok in line.split_whitespace() {
        if let Some(v) = tok.strip_prefix("batt=") { s.batt = v.parse().unwrap_or(0); }
        else if let Some(v) = tok.strip_prefix("volt=") { s.volt = v.parse().unwrap_or(0.0); }
        else if let Some(v) = tok.strip_prefix("heap=") { s.heap = v.parse().unwrap_or(0); }
        else if let Some(v) = tok.strip_prefix("uptime=") { s.uptime = v.parse().unwrap_or(0); }
        else if let Some(v) = tok.strip_prefix("charging=") { s.charging = v == "1"; }
    }
    Some(s)
}

fn relaunch(target: &str) {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).env("SOLWEAR_FW", target).spawn();
    }
    std::process::exit(0);
}

struct EmuApp {
    fw: Fw,
    tex: TextureHandle,
    fb16: Vec<u16>,
    last_fb: Vec<u16>,
    battery_mv: u16,
    charging: bool,
    last: Instant,
    #[cfg(feature = "rust-fw")]
    acc: f64,
    #[cfg(feature = "rust-fw")]
    rust_frame: u64,
    repaints: u32,
    fps: f32,
    fps_timer: Instant,
    console: Vec<String>,
    status: Status,
    scale: f32,
    show_about: bool,
}

impl EmuApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let img = ColorImage::new([FB_W, FB_H], Color32::BLACK);
        let tex = cc.egui_ctx.load_texture("screen", img, TextureOptions::NEAREST);

        #[cfg(feature = "rust-fw")]
        let fw = if std::env::var("SOLWEAR_FW").map(|v| v == "rust").unwrap_or(false) {
            emu::set_battery(3900, false);
            emu::set_clock_secs(local_secs_of_day());
            let mut os = SolWearOs::new();
            os.boot();
            Fw::Rust(Box::new(os))
        } else {
            cfw::set_battery(3900, false);
            cfw::boot();
            Fw::C
        };
        #[cfg(not(feature = "rust-fw"))]
        let fw = {
            cfw::set_battery(3900, false);
            cfw::boot();
            Fw::C
        };

        Self {
            fw,
            tex,
            fb16: vec![0u16; FB_W * FB_H],
            last_fb: vec![0xffffu16; FB_W * FB_H],
            battery_mv: 3900,
            charging: false,
            last: Instant::now(),
            #[cfg(feature = "rust-fw")]
            acc: 0.0,
            #[cfg(feature = "rust-fw")]
            rust_frame: 0,
            repaints: 0,
            fps: 0.0,
            fps_timer: Instant::now(),
            console: Vec::new(),
            status: Status::default(),
            scale: 1.5,
            show_about: false,
        }
    }

    fn inject(&mut self, b: Btn) {
        match &self.fw {
            Fw::C => cfw::inject_button(match b {
                Btn::Up => cfw::BTN_K1,
                Btn::Down => cfw::BTN_K2,
                Btn::Select => cfw::BTN_K3,
                Btn::Back => cfw::BTN_K4,
                Btn::NfcHold => cfw::BTN_K1_HOLD,
                Btn::LockHold => cfw::BTN_K4_HOLD,
            }),
            #[cfg(feature = "rust-fw")]
            Fw::Rust(_) => emu::inject_button(match b {
                Btn::Up => ButtonEvent::Up,
                Btn::Down => ButtonEvent::Down,
                Btn::Select => ButtonEvent::Select,
                Btn::Back => ButtonEvent::Back,
                Btn::NfcHold => ButtonEvent::UpHold,
                Btn::LockHold => ButtonEvent::BackHold,
            }),
        }
    }

    fn push_battery(&self) {
        match &self.fw {
            Fw::C => cfw::set_battery(self.battery_mv, self.charging),
            #[cfg(feature = "rust-fw")]
            Fw::Rust(_) => emu::set_battery(self.battery_mv, self.charging),
        }
    }

    fn read_fb(&mut self) {
        match &self.fw {
            Fw::C => cfw::framebuffer_into(&mut self.fb16),
            #[cfg(feature = "rust-fw")]
            Fw::Rust(_) => emu::framebuffer_into(&mut self.fb16),
        }
    }

    fn drain_console(&mut self) {
        let lines = match &self.fw {
            Fw::C => cfw::log_drain(),
            #[cfg(feature = "rust-fw")]
            Fw::Rust(_) => emu::log_drain(),
        };
        for line in lines {
            if let Some(s) = parse_status(&line) { self.status = s; }
            self.console.push(line);
        }
        let n = self.console.len();
        if n > 400 { self.console.drain(0..n - 400); }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        use egui::Key;
        let mut presses: Vec<Btn> = Vec::new();
        let (mut bat_up, mut bat_dn, mut chg) = (false, false, false);
        ctx.input(|i| {
            if i.key_pressed(Key::ArrowUp) { presses.push(Btn::Up); }
            if i.key_pressed(Key::ArrowDown) { presses.push(Btn::Down); }
            if i.key_pressed(Key::Enter) { presses.push(Btn::Select); }
            if i.key_pressed(Key::Backspace) { presses.push(Btn::Back); }
            if i.key_pressed(Key::N) { presses.push(Btn::NfcHold); }
            if i.key_pressed(Key::L) { presses.push(Btn::LockHold); }
            if i.key_pressed(Key::Equals) || i.key_pressed(Key::Plus) { bat_up = true; }
            if i.key_pressed(Key::Minus) { bat_dn = true; }
            if i.key_pressed(Key::C) { chg = true; }
        });
        for b in presses { self.inject(b); }
        if bat_up { self.battery_mv = (self.battery_mv + 100).min(4200); }
        if bat_dn { self.battery_mv = self.battery_mv.saturating_sub(100).max(3000); }
        if chg { self.charging = !self.charging; }
    }

    #[allow(unused_variables)]
    fn step(&mut self, dt: f64) {
        self.push_battery();
        #[cfg(feature = "rust-fw")]
        if let Fw::Rust(os) = &mut self.fw {
            self.acc += dt;
            let mut guard = 0;
            while self.acc >= TICK_DT && guard < 4 {
                emu::set_clock_secs(local_secs_of_day());
                os.tick();
                self.acc -= TICK_DT;
                self.rust_frame += 1;
                guard += 1;
            }
        }
        // C firmware self-drives on its own thread.
    }

    fn refresh_texture(&mut self) {
        self.read_fb();
        if self.fb16 != self.last_fb {
            let pixels: Vec<Color32> = self.fb16.iter().map(|p| rgb565_color(*p)).collect();
            let img = ColorImage { size: [FB_W, FB_H], pixels };
            self.tex.set(img, TextureOptions::NEAREST);
            self.last_fb.copy_from_slice(&self.fb16);
        }
    }

    fn ui_menubar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Quit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("Firmware", |ui| {
                    ui.label(egui::RichText::new(format!("running: {}", self.fw.name())).small());
                    ui.separator();
                    if ui.selectable_label(self.fw.is_c(), "C stable (v1.4)").clicked() && !self.fw.is_c() {
                        relaunch("c");
                    }
                    #[cfg(feature = "rust-fw")]
                    if ui.selectable_label(!self.fw.is_c(), "Rust (v1.5)").clicked() && self.fw.is_c() {
                        relaunch("rust");
                    }
                });
                ui.menu_button("View", |ui| {
                    ui.label("Screen scale");
                    ui.add(egui::Slider::new(&mut self.scale, 1.0..=2.5));
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("About").clicked() { self.show_about = true; }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(self.fw.name()).small().color(Color32::from_gray(150)));
                });
            });
        });
    }

    fn ui_device(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            ui.heading("SolWear · Prototype 2");
            ui.label(egui::RichText::new(format!("ESP32-S3 · ST7789 240×240 · {}", self.fw.name()))
                .small().color(Color32::from_gray(140)));
            ui.add_space(10.0);

            let sw = FB_W as f32 * self.scale;
            let pad = 26.0;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(sw + pad * 2.0, sw + pad * 2.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, Rounding::same(26.0), Color32::from_gray(18));
            p.rect_stroke(rect, Rounding::same(26.0), Stroke::new(2.0, Color32::from_gray(55)));
            let screen = egui::Rect::from_center_size(rect.center(), egui::vec2(sw, sw));
            p.rect_filled(screen, Rounding::same(6.0), Color32::BLACK);
            p.image(self.tex.id(), screen,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
            let dot = Color32::from_gray(70);
            let cy = rect.center().y;
            p.circle_filled(egui::pos2(rect.left() + 8.0, cy - 40.0), 5.0, dot);
            p.circle_filled(egui::pos2(rect.left() + 8.0, cy + 40.0), 5.0, dot);
            p.circle_filled(egui::pos2(rect.right() - 8.0, cy - 40.0), 5.0, dot);
            p.circle_filled(egui::pos2(rect.right() - 8.0, cy + 40.0), 5.0, dot);

            ui.add_space(14.0);
            let mut tap: Option<Btn> = None;
            ui.horizontal(|ui| {
                if ui.button("  K1 ↑  ").clicked() { tap = Some(Btn::Up); }
                if ui.button("  K2 ↓  ").clicked() { tap = Some(Btn::Down); }
                if ui.button("  K3 ●  ").clicked() { tap = Some(Btn::Select); }
                if ui.button("  K4 ←  ").clicked() { tap = Some(Btn::Back); }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Hold K1 · NFC").clicked() { tap = Some(Btn::NfcHold); }
                if ui.button("Hold K4 · lock").clicked() { tap = Some(Btn::LockHold); }
            });
            if let Some(b) = tap { self.inject(b); }
        });
    }

    fn ui_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.heading("Stats");
        let screen = self.screen_name();
        let pct: u32 = if self.battery_mv <= 3000 {
            0
        } else if self.battery_mv >= 4200 {
            100
        } else {
            (self.battery_mv as u32 - 3000) * 100 / 1200
        };
        egui::Grid::new("stats").num_columns(2).striped(true).show(ui, |ui| {
            let rows: [(&str, String); 7] = [
                ("Firmware", self.fw.name().to_string()),
                ("Screen", screen),
                ("Battery", format!("{}%  ({:.2} V)", pct, self.battery_mv as f32 / 1000.0)),
                ("Charging", if self.charging { "yes".into() } else { "no".into() }),
                ("Uptime", format!("{} s", self.status.uptime)),
                ("Heap", format!("{} KB", self.status.heap / 1024)),
                ("UI FPS", format!("{:.0}", self.fps)),
            ];
            for (k, v) in rows {
                ui.label(egui::RichText::new(k).color(Color32::from_gray(150)));
                ui.monospace(v);
                ui.end_row();
            }
        });

        ui.separator();
        ui.label(egui::RichText::new("Peripherals").strong());
        ui.add(egui::Slider::new(&mut self.battery_mv, 3000..=4200).text("battery mV"));
        ui.checkbox(&mut self.charging, "charging");

        ui.separator();
        ui.label(egui::RichText::new("Firmware").strong());
        ui.horizontal(|ui| {
            if ui.button("⟳ Reboot").clicked() {
                relaunch(if self.fw.is_c() { "c" } else { "rust" });
            }
            if ui.button("⤓ Flash C v1.4").clicked() { relaunch("c"); }
            #[cfg(feature = "rust-fw")]
            if ui.button("⤓ Flash Rust v1.5").clicked() { relaunch("rust"); }
        });

        #[cfg(feature = "rust-fw")]
        if !self.fw.is_c() {
            ui.separator();
            ui.label(egui::RichText::new("Send command").strong());
            ui.horizontal_wrapped(|ui| {
                for cmd in ["status now", "nav home", "app wallet", "app games", "bri 40", "bri 100"] {
                    if ui.button(cmd).clicked() { emu::inject_command(cmd); }
                }
            });
        }

        ui.separator();
        ui.label(egui::RichText::new("Console").strong());
        egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).show(ui, |ui| {
            for line in &self.console {
                let color = if line.starts_with("[ERROR]") || line.starts_with("E ") {
                    Color32::from_rgb(240, 120, 100)
                } else if line.starts_with("[RESULT]") || line.starts_with("[NFC]") {
                    Color32::from_rgb(120, 210, 140)
                } else if line.starts_with("[STATUS]") {
                    Color32::from_gray(110)
                } else {
                    Color32::from_gray(200)
                };
                ui.label(egui::RichText::new(line).monospace().size(11.0).color(color));
            }
        });
    }

    fn screen_name(&self) -> String {
        match &self.fw {
            Fw::C => "—".to_string(),
            #[cfg(feature = "rust-fw")]
            Fw::Rust(os) => os.screen_name().to_string(),
        }
    }
}

impl eframe::App for EmuApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64().min(0.25);
        self.last = now;

        self.handle_keys(ctx);
        self.step(dt);
        self.refresh_texture();
        self.drain_console();

        self.repaints += 1;
        let elapsed = self.fps_timer.elapsed().as_secs_f32();
        if elapsed >= 0.5 {
            self.fps = self.repaints as f32 / elapsed;
            self.repaints = 0;
            self.fps_timer = Instant::now();
        }

        self.ui_menubar(ctx);
        egui::SidePanel::right("panel").resizable(true).default_width(320.0)
            .show(ctx, |ui| self.ui_panel(ui));
        egui::CentralPanel::default().show(ctx, |ui| self.ui_device(ui));

        if self.show_about {
            egui::Window::new("About SolWear Emulator").collapsible(false).resizable(false)
                .show(ctx, |ui| {
                    ui.label("SolWear Emulator");
                    ui.label("Runs the real SolWear firmware on the desktop.");
                    ui.label("• C stable v1.4 (native, via cfw shim)");
                    ui.label("• Rust v1.5 (build with --features rust-fw)");
                    ui.separator();
                    if ui.button("Close").clicked() { self.show_about = false; }
                });
        }

        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 680.0])
            .with_min_inner_size([640.0, 520.0])
            .with_title("SolWear Emulator"),
        ..Default::default()
    };
    eframe::run_native("SolWear Emulator", opts, Box::new(|cc| Ok(Box::new(EmuApp::new(cc)))))
}
