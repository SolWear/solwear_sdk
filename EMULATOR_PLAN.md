# SolWear Emulator — Scaffold Plan

**Goal:** A desktop emulator of the SolWear Prototype 2 smartwatch, running SolWear OS,
so any developer can flash / reboot / test SolWear OS with **no physical hardware**.
Lives in the `solwear_sdk` repo (today: just the service tool concept — this makes it real).

**Decisions locked**
- Fidelity: **host-sim native** (extend the existing `host-sim` Cargo feature). Optional QEMU CI target deferred.
- Security chip: **ATECC608** modeled as secure *storage* only (P256 vault + monotonic counter + lock). **ed25519 signing stays in MCU** (`crypto_ed25519_sign`).
- Deliverable now: this plan. Build on approval.

---

## Target being emulated (Prototype 2, from disk)

| Part | Detail | Source |
|---|---|---|
| MCU | ESP32-S3 Mini (Lolin), 240 MHz, 4 MB flash | `sdkconfig.defaults` |
| Display | ST7789 240×240 IPS, SPI mode 3, RGB565, INVON, 8-row stripe flush | `config.h`, `st7789.h` |
| Input | 4 buttons K1-K4, active-low pullup (GPIO 13/12/11/10) | `config.h` |
| NFC | PN532 over I2C (SDA 5 / SCL 6, addr 0x24), lazy-init | `config.h`, `nfc.rs` |
| Battery | ADC (GPIO 2), 350 mAh, 3000–4200 mV | `config.h` |
| Storage | NVS (wallet) + SPIFFS (receipts/games), partitions below | `partitions.csv` |
| Secure element | **none on P2 today** — added in emulator as forward design | — |

Partition map (drives the virtual flash image):
```
nvs      0x009000  0x06000
phy_init 0x00F000  0x01000
factory  0x010000  0x2F0000   ← app image (flash target)
wallet   0x300000  0x10000    ← survives reboot, wiped on flash
spiffs   0x310000  0xF0000
```

---

## Current state of the seed (what we extend, not rebuild)

- `SolWearOS/Cargo.toml` → `default = ["host-sim"]`, alt `esp-idf`. **Emulator is the host-sim path.**
- `src/os.rs` — `SolWearOs` state machine (Screen enum, boot/run). **Reused unchanged.**
- `src/protocol.rs` — command parser + `StatusHeartbeat`. Already matches service-tool wire format. **Becomes the emulator's serial protocol.**
- `src/display.rs` — **stub**: `draw_screen()` emits text, no pixels. → Phase 1 adds a real RGB565 framebuffer.
- `src/wallet.rs` — **stub**: `public_key()` only, no sign. → Phase 5 wires signing + ATECC608 vault.
- `crypto.c` — real ed25519 (`crypto_ed25519_sign`), AES, PBKDF2. The MCU signer.

---

## Repo layout — `solwear_sdk/`

```
solwear_sdk/
├─ Cargo.toml                      # workspace
├─ EMULATOR_PLAN.md                # this file
├─ crates/
│  ├─ solwear-emu/                 # the emulator binary
│  │  ├─ Cargo.toml
│  │  └─ src/
│  │     ├─ main.rs                # window loop + arg parsing
│  │     ├─ machine.rs             # wires OS + sim peripherals + flash + serial
│  │     ├─ window.rs             # minifb/softbuffer: RGB565 fb → screen, keys → buttons
│  │     ├─ flash.rs               # virtual partition image (load/flash/reboot/persist)
│  │     ├─ serial.rs              # protocol over TCP (127.0.0.1) + optional stdin
│  │     └─ peripherals/
│  │        ├─ mod.rs
│  │        ├─ display_sim.rs      # implements HAL display → framebuffer
│  │        ├─ buttons_sim.rs      # keyboard → K1-K4 events
│  │        ├─ nfc_sim.rs          # inject virtual tags
│  │        ├─ battery_sim.rs      # slider / scripted drain + charge
│  │        └─ atecc608_sim.rs     # virtual secure element (I2C 0x60)
│  └─ solwear-hal/                 # NEW: HAL trait boundary (shared)
│     └─ src/lib.rs                # DisplayHal, ButtonHal, NfcHal, BatteryHal, SecureElement traits
└─ os -> ../SolWearOS              # OS logic pulled in as path dep (see integration note)
```

**Integration note.** `SolWearOS/src` becomes generic over a `Hal` bundle instead of owning
concrete peripherals. Introduce `solwear-hal` traits; `os.rs` takes `impl Hal`. On device the
`esp-idf` feature provides the real impls; the emulator provides the `*_sim.rs` impls. This is
the one refactor to `SolWearOS` — everything else is additive.

---

## HAL trait boundary (`solwear-hal`)

```rust
pub trait DisplayHal   { fn flush(&mut self, fb: &[u16; 240*240]); fn set_backlight(&mut self, pct: u8); }
pub trait ButtonHal    { fn poll(&mut self) -> Option<ButtonEvent>; }   // K1..K4 + hold/double
pub trait NfcHal       { fn poll(&mut self) -> Option<NfcTag>; fn set_enabled(&mut self, on: bool); }
pub trait BatteryHal   { fn read_mv(&self) -> u16; fn charging(&self) -> bool; }
pub trait SecureElement {                       // ATECC608 contract
    fn provisioned(&self) -> bool;
    fn provision(&mut self, wrap_key: [u8;32]) -> Result<(), SeError>;   // one-time, then locked
    fn store_wrapped_seed(&mut self, slot: u8, ct: &[u8]) -> Result<(), SeError>;
    fn read_wrapped_seed(&mut self, slot: u8, auth: &[u8;32]) -> Result<Vec<u8>, SeError>;
    fn counter_inc(&mut self) -> u32;           // monotonic anti-rollback
    fn lock(&mut self) -> Result<(), SeError>;  // config+data zones locked forever
}
```

Signing is **not** on the SE (ATECC608 = P256, incompatible with Solana ed25519). Flow:
`SE.read_wrapped_seed → MCU AES-unwrap → crypto_ed25519_sign → wipe`. SE only guards the wrap key + counter + lock bit.

---

## Progress (updated 2026-07-23)

**Phases 0–2 done — now running the REAL OS v1.5** (not the v0.2 skeleton the
first pass used). The emulator boots SolWear OS v1.5 and renders its actual UI
(sunrise watchface, app grid, settings, wallet, games, tx overlay) on host,
with keyboard + scripted input and adjustable battery.

- Canonical firmware = GitHub `SolWear/solwear_os` **v1.5**, cloned to
  `e:\SOLWEAR\solwear_os` (git). Old `e:\SOLWEAR\SolWearOS` v0.2 skeleton retired.
- Integration = small **`emu` feature** patched into solwear_os (not a rewrite):
  portable draw code gated `render` (on for both esp-idf and emu); the 3 raw
  framebuffer writers route through `with_fb()` → ST7789 DMA on device, portable
  `EMU_FB` array under emu; `wire_rgb565` byte-swaps only on device. New
  `src/emu.rs` bridge (button queue, battery, `framebuffer_into`); `os::tick` pub.
- `solwear-emu` depends on `solwear_os` (`features=["emu"]`), presents the
  framebuffer in a minifb window, maps keyboard→buttons, `SOLWEAR_EMU_SCRIPT`
  for headless CI. `solwear-hal` reserved for the Phase-5 ATECC608 trait.
- Device on COM5 (esp32s3 rev v0.2, 4MB, SecureBoot/FlashEnc off); esp-idf v6.0.1
  on E:. esp-idf build not re-verified after the emu refactor (no toolchain here).

Next up: **Phase 3** (virtual serial over TCP so the service tool attaches).

---

## Phased build (file-level tasks)

### Phase 0 — workspace + HAL extraction ✅
- [ ] `solwear_sdk/Cargo.toml` workspace; add `crates/solwear-emu`, `crates/solwear-hal`.
- [ ] Define traits in `solwear-hal/src/lib.rs` (above).
- [ ] Refactor `SolWearOS/src/os.rs` to accept `impl Hal` bundle; move concrete peripheral construction out of `SolWearOs::new`.
- [ ] Keep `cargo test` green (host-sim still builds headless).

### Phase 1 — pixels on screen
- [ ] `peripherals/display_sim.rs`: owns `[u16; 240*240]` RGB565 fb; implements `DisplayHal::flush`.
- [ ] Port the framebuffer draw primitives (from C `ui_draw.c` / `ui_font.c`) into the Rust display so `draw_screen`/`draw_status_bar` write pixels, not text. (`src/display.rs` currently stub.)
- [ ] `window.rs`: `minifb` (or `softbuffer`+`winit`) window, 240×240 scaled ×2/×3, RGB565→RGB888 blit each frame at 30 fps.
- **Exit:** watchface renders in a window.

### Phase 2 — input
- [ ] `buttons_sim.rs`: map keys → K1-K4 (e.g. ↑=K1 ↓=K2 Enter=K3 Esc=K4), with hold/double timing from `config.h` (`BTN_DEBOUNCE_MS`/`BTN_DOUBLE_MS`).
- [ ] `battery_sim.rs`: keyboard `+`/`-` or CLI script to set %; `c` toggles charging.
- **Exit:** navigate the whole UI, charging screen auto-push works.

### Phase 3 — virtual serial (service-tool parity)
- [ ] `serial.rs`: TCP listener on `127.0.0.1:9531`; feed lines into `protocol::parse_command`, stream `[STATUS]` heartbeat + `[HAL]`/`[LOG]` out.
- [ ] Support existing cmds: `status now`, `bri N`, `clock sync <epoch>`, `app <name>`, `nav home|back`, `reboot bootsel`.
- [ ] Point the Tauri service tool (`SolWear_ServiceTool`) at TCP as an alternate transport to USB CDC — **emulator indistinguishable from device**.
- **Exit:** real service tool drives the emulator.

### Phase 4 — flash / reboot
- [ ] `flash.rs`: virtual flash image on disk (`emu_flash.bin`) partitioned per `partitions.csv`.
- [ ] `reboot`: reset `SolWearOs` state, replay `boot()`; wallet+spiffs partitions persist.
- [ ] `flash <image>`: overwrite `factory` partition, wipe volatile app state, reset. Wallet partition survives (matches metal).
- [ ] Service-tool "flash firmware" button → pushes build → emulator reboots into it.
- **Exit:** flash + reboot cycle works from the tool.

### Phase 5 — ATECC608 secure element
- [ ] `atecc608_sim.rs`: I2C device at 0x60; slots, config/data zone lock bits, monotonic counter, `provision/store/read/lock` per `SecureElement` trait.
- [ ] `wallet.rs` (real): onboarding generates seed → wrap key held by SE → `store_wrapped_seed`; unlock reads wrap key, AES-unwraps seed, calls `crypto_ed25519_sign`, wipes.
- [ ] Tamper/lock demo: once `lock()`, config immutable; rollback blocked via counter.
- [ ] Emulator flag `--no-se` to test the software-only fallback path (current P2 behavior).
- **Exit:** wallet signs a Solana tx with seed guarded by the virtual SE; same trait targets a real ATECC608 later.

### Phase 6 (optional, deferred) — QEMU CI
- [ ] Espressif QEMU S3 target that boots the real `.bin` for boot/partition/flash-format fidelity only (no LCD/NFC device models). CI smoke test, not the dev loop.

---

## Effort estimate
- P0–P4: ~3–5 focused days (the dev-usable emulator).
- P5: +1–2 days depending on how faithfully we model ATECC608 zones.
- P6: separate, optional.

## Open items to confirm at build time
1. Window backend: `minifb` (simplest) vs `softbuffer`+`winit` (more control). Default `minifb`.
2. Service-tool transport: add TCP alongside USB, or a small serial-bridge shim. Default: add TCP transport.
3. Whether to also host-compile the C `main/` path, or emulate only the Rust `src/` OS. Default: Rust `src/` only (that's the active rewrite).
