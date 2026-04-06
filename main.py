#!/usr/bin/env python3
"""
SolWear Service Tool — desktop debugger for SolWearOS firmware on RP2040.

Tabs:
  - Console: live serial log with color-coded prefixes ([HAL] [CORE] [BATT] [STATUS])
  - Status:  live device dashboard parsed from [STATUS] heartbeat lines
  - Settings: read/edit settings.json (currently a local-file workflow)
  - Firmware: pick a .uf2 and copy it to a mounted RPI-RP2 drive

Run with:  python main.py
Or build a one-file exe:  build.bat
"""
import tkinter as tk
from ui.app_window import AppWindow


def main():
    root = tk.Tk()
    AppWindow(root)
    root.mainloop()


if __name__ == "__main__":
    main()
