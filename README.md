# SolWear Service Tool

SolWear Service Tool is the desktop development utility for SolWear hardware. It connects to the watch over USB serial, shows live firmware logs, parses status heartbeats, exposes device controls, manages settings, and supports firmware service workflows during prototype development.

This tool exists for engineering and bring-up. The user-facing wallet flow lives on the watch and Android companion app.

## Features

- Live serial console with categorized firmware logs
- Status dashboard for battery, charging state, heap, steps, uptime, connection, and heartbeat freshness
- Watch control tab for common device actions and command fallback
- Settings editor for local JSON overrides and connected-device updates
- Firmware/service workflows for connected prototype hardware
- Prototype-aware detection from firmware heartbeat fields such as `proto`, `mcu`, `display`, and `caps`
- Dark desktop UI aligned with the SolWear product style

## Quick Start

Install dependencies and run from source:

```bash
pip install -r requirements.txt
python main.py
```

On Windows, `run.bat` can be used as the quick development launcher.

## Build A Standalone App

```bash
build.bat
```

The build script creates a local environment, installs packaging dependencies, and produces a standalone Windows executable under `dist/`.

## How It Works

1. Pick the watch USB COM port and connect at 115200 baud.
2. The console streams firmware output in real time.
3. Status parses the firmware `[STATUS]` heartbeat into a live device dashboard.
4. Controls and settings send supported commands to the connected prototype.
5. Firmware/service tools support development and bring-up workflows for connected hardware.

### Heartbeat Format

```text
[STATUS] batt=<pct> volt=<volts> heap=<bytes> steps=<n> uptime=<sec> charging=<0|1> temp=<C> proto=<id> mcu=<id> display=<id> caps=<csv>
```

## Project Layout

```text
SolWear_ServiceTool/
├── main.py              # Entry point
├── core/                # Device state and serial reader
├── ui/                  # Tkinter windows, tabs, theme, and controls
├── requirements.txt     # Runtime dependencies
├── build.bat            # Windows executable builder
└── run.bat              # Development launcher
```

## Requirements

- Python 3.9+
- pyserial
- pyinstaller, only for standalone builds

## Related Repositories

- `SolWear/solwear`: public prototype bundle
- `SolWear/solwear_os`: embedded firmware
- `SolWear/solwear_mobile`: Android NFC companion

## Security Notes

The service tool is a development surface. Treat firmware flashing, serial command handling, exported logs, and device snapshots as sensitive when they involve wallet or signing behavior.

## License

See `LICENSE`.
