// Compiles the stable C firmware (SolWearOS v1.4) + the native ESP-IDF shim
// into the emulator binary, so it can run the real C firmware alongside Rust.
use std::path::PathBuf;

fn main() {
    let crate_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let sdk = crate_dir.join("../../cfw_emu");
    let os = crate_dir.join("../../external/solwear_os");

    let inc = sdk.join("inc");
    let main = os.join("main");
    let comp = os.join("components");

    let mut b = cc::Build::new();
    b.include(&inc)
        .include(&main)
        .include(comp.join("st7789"))
        .include(comp.join("ui_core"))
        .include(comp.join("hal_buttons"))
        .include(comp.join("hal_nfc"))
        .include(comp.join("hal_battery"))
        .include(comp.join("wallet"))
        .define("_USE_MATH_DEFINES", None)
        .define("_CRT_SECURE_NO_WARNINGS", None)
        .warnings(false);

    // Force-include the MSVC compatibility shim.
    if b.get_compiler().is_like_msvc() {
        b.flag("/FIcompat.h").flag("/std:c11");
    } else {
        b.flag("-include").flag("compat.h").flag("-std=c11");
    }

    // Firmware translation units (the real C sources).
    for f in [
        "main/main.c",
        "main/ui_roulette.c",
        "main/os_clock.c",
        "main/os_events.c",
        "components/ui_core/ui_draw.c",
        "components/ui_core/ui_font.c",
    ] {
        b.file(os.join(f));
    }
    // Native shim.
    for f in ["sys_emu.c", "st7789_emu.c", "hal_emu.c", "wallet_emu.c", "csw.c"] {
        b.file(sdk.join("src").join(f));
    }

    b.compile("csolwear");

    println!("cargo:rerun-if-changed={}", sdk.display());
    println!("cargo:rerun-if-changed={}", main.display());
    println!("cargo:rerun-if-changed={}", comp.display());
}
