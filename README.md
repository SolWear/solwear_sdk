# SolWear SDK — Emulator

A desktop **emulator** of the SolWear Prototype 2 smartwatch that runs the **real
SolWear firmware** with no hardware: a device bezel, physical buttons, live
stats, firmware controls, and a protocol console — as a proper app.

![app](docs/app.png)

## Two firmwares

| Firmware | How it runs | Build |
|---|---|---|
| **C stable (v1.4)** — the pre-Rust, stable firmware | compiled native from the `solwear_os` submodule via the `cfw_emu` ESP-IDF shim; `app_main` runs on a host thread | default |
| **Rust (v1.5)** — the current rewrite | via the `solwear_os` `emu` feature | `--features rust-fw` |

The C firmware is the default (it's the stable one). The Rust path is optional
and needs the firmware `emu-support` branch (see *Status* below).

## Clone & run

```bash
git clone --recursive https://github.com/SolWear/solwear_sdk
cd solwear_sdk
cargo run -p solwear-emu                    # C stable v1.4
cargo run -p solwear-emu --features rust-fw # + Rust v1.5 (needs emu-support)
```

`--recursive` pulls the `solwear_os` submodule (the firmware sources). Building
needs a C compiler (MSVC on Windows) for the native firmware shim.

Switch firmware at runtime from the **Firmware** menu (relaunches), or set
`SOLWEAR_FW=c|rust`.

### Controls

| Key | Action |
|---|---|
| ↑ / ↓ | K1 / K2 (nav) |
| Enter | K3 (select) |
| Backspace | K4 (back) |
| N | hold-K1 — NFC |
| L | hold-K4 — lock |
| + / − | battery up / down |
| C | toggle charging |

Physical buttons + a menu bar (File / Firmware / View / Help), a live stats
panel, battery/charge controls, reboot/flash-test buttons, and a console are all
in the app window.

## Layout

```
solwear_sdk/
├─ crates/
│  ├─ solwear-emu/     the emulator app (egui) + build.rs (compiles the C fw)
│  │  ├─ src/main.rs   app: bezel, buttons, stats, console, menu
│  │  └─ src/cfw.rs    FFI to the native C firmware
│  └─ solwear-hal/     shared HAL + ATECC608 SecureElement contract (Phase 5)
├─ cfw_emu/            native ESP-IDF shim for the C firmware
│  ├─ inc/             mock headers (esp_*, freertos/*)
│  └─ src/             sys/st7789/hal/wallet emu impls + csw entry
└─ external/solwear_os (submodule) — the firmware (C + Rust sources)
```

## How the C firmware runs on the desktop

The firmware's drawing is portable (framebuffer + primitives); only init/flush/
GPIO/I2C/ADC/NVS/SPIFFS/FreeRTOS touch ESP-IDF. `cfw_emu` provides host
implementations of exactly those: a Win32-backed FreeRTOS (tasks/queues/timer),
the ST7789 framebuffer primitives (identity byte-order), and inert HAL/NFC/
battery/wallet. The real `app_main()` runs unmodified on a background thread; the
app reads its framebuffer and injects buttons/battery.

## Status

- ✅ Runs the **stable C firmware v1.4** natively (default) — verified byte-identical to tag `cxx-stable-20260528`
- ✅ Runs the **Rust firmware v1.5** (`--features rust-fw`)
- ✅ egui app: bezel, physical buttons, stats, firmware controls, console, menu bar
- ✅ FPS fix (upload-on-change + paced repaint); wall-clock time (Rust)
- ⏳ **`rust-fw` needs the firmware `emu-support` branch pushed** to `solwear_os`
  (currently local). The submodule points at `main`, which has the C firmware
  but not the Rust `emu` feature — so a fresh clone builds the C emulator; the
  Rust path builds once `emu-support` lands and the submodule is bumped.
- ⏳ Phase 3 virtual serial (TCP) · Phase 4 flash/reboot · Phase 5 ATECC608

See [EMULATOR_PLAN.md](EMULATOR_PLAN.md) for the roadmap.
