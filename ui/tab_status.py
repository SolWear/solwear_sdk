"""Status tab — live device dashboard."""
import time
import tkinter as tk

from ui import theme


def _fmt_uptime(seconds):
    h = seconds // 3600
    m = (seconds % 3600) // 60
    s = seconds % 60
    return f"{h:d}:{m:02d}:{s:02d}"


def _fmt_bytes(n):
    if n >= 1024 * 1024:
        return f"{n / (1024*1024):.2f} MB"
    if n >= 1024:
        return f"{n / 1024:.1f} KB"
    return f"{n} B"


class StatusTab(tk.Frame):
    def __init__(self, parent, state):
        super().__init__(parent, bg=theme.BG_PRIMARY)
        self.state = state
        self._build()

    def _card(self, parent, title):
        wrap = tk.Frame(parent, bg=theme.BG_CARD, padx=16, pady=12, bd=0)
        tk.Label(
            wrap, text=title, bg=theme.BG_CARD, fg=theme.TEXT_MUTED,
            font=theme.FONT_LABEL,
        ).pack(anchor="w")
        return wrap

    def _build(self):
        outer = tk.Frame(self, bg=theme.BG_PRIMARY, padx=16, pady=16)
        outer.pack(fill=tk.BOTH, expand=True)

        # Grid of cards: 2 cols x 3 rows
        for i in range(2):
            outer.grid_columnconfigure(i, weight=1, uniform="col")
        for r in range(3):
            outer.grid_rowconfigure(r, weight=1, uniform="row")

        # Battery card
        self.bat_card = self._card(outer, "BATTERY")
        self.bat_card.grid(row=0, column=0, sticky="nsew", padx=6, pady=6)
        self.bat_pct_label = tk.Label(self.bat_card, text="--%",
                                      bg=theme.BG_CARD, fg=theme.ACCENT_GREEN,
                                      font=theme.FONT_BIG)
        self.bat_pct_label.pack(anchor="w", pady=(8, 0))
        self.bat_volt_label = tk.Label(self.bat_card, text="-- V",
                                       bg=theme.BG_CARD, fg=theme.TEXT_SECONDARY,
                                       font=theme.FONT_LABEL)
        self.bat_volt_label.pack(anchor="w")
        self.bat_charge_label = tk.Label(self.bat_card, text="Discharging",
                                         bg=theme.BG_CARD, fg=theme.TEXT_MUTED,
                                         font=theme.FONT_LABEL)
        self.bat_charge_label.pack(anchor="w", pady=(4, 0))

        # Heap card
        self.heap_card = self._card(outer, "FREE HEAP")
        self.heap_card.grid(row=0, column=1, sticky="nsew", padx=6, pady=6)
        self.heap_label = tk.Label(self.heap_card, text="--",
                                   bg=theme.BG_CARD, fg=theme.ACCENT,
                                   font=theme.FONT_BIG)
        self.heap_label.pack(anchor="w", pady=(8, 0))
        self.heap_pct_label = tk.Label(self.heap_card, text="of ~256 KB",
                                       bg=theme.BG_CARD, fg=theme.TEXT_MUTED,
                                       font=theme.FONT_LABEL)
        self.heap_pct_label.pack(anchor="w")

        # Steps card
        self.steps_card = self._card(outer, "STEPS TODAY")
        self.steps_card.grid(row=1, column=0, sticky="nsew", padx=6, pady=6)
        self.steps_label = tk.Label(self.steps_card, text="0",
                                    bg=theme.BG_CARD, fg=theme.ACCENT_SOL,
                                    font=theme.FONT_BIG)
        self.steps_label.pack(anchor="w", pady=(8, 0))

        # Uptime card
        self.up_card = self._card(outer, "UPTIME")
        self.up_card.grid(row=1, column=1, sticky="nsew", padx=6, pady=6)
        self.up_label = tk.Label(self.up_card, text="0:00:00",
                                 bg=theme.BG_CARD, fg=theme.TEXT_PRIMARY,
                                 font=theme.FONT_BIG)
        self.up_label.pack(anchor="w", pady=(8, 0))

        # Connection card
        self.conn_card = self._card(outer, "CONNECTION")
        self.conn_card.grid(row=2, column=0, sticky="nsew", padx=6, pady=6)
        self.conn_main = tk.Label(self.conn_card, text="Disconnected",
                                  bg=theme.BG_CARD, fg=theme.DANGER,
                                  font=theme.FONT_HEADER)
        self.conn_main.pack(anchor="w", pady=(8, 0))
        self.conn_sub = tk.Label(self.conn_card, text="No serial port open",
                                 bg=theme.BG_CARD, fg=theme.TEXT_MUTED,
                                 font=theme.FONT_LABEL)
        self.conn_sub.pack(anchor="w")

        # Last update card
        self.last_card = self._card(outer, "LAST HEARTBEAT")
        self.last_card.grid(row=2, column=1, sticky="nsew", padx=6, pady=6)
        self.last_label = tk.Label(self.last_card, text="never",
                                   bg=theme.BG_CARD, fg=theme.TEXT_MUTED,
                                   font=theme.FONT_HEADER)
        self.last_label.pack(anchor="w", pady=(8, 0))
        self.last_sub = tk.Label(self.last_card,
                                 text="[STATUS] every ~5s from RP2040",
                                 bg=theme.BG_CARD, fg=theme.TEXT_MUTED,
                                 font=theme.FONT_LABEL)
        self.last_sub.pack(anchor="w")

    def refresh(self, snap):
        # Battery
        pct = snap["battery_pct"]
        self.bat_pct_label.config(text=f"{pct}%")
        if pct < 20:
            self.bat_pct_label.config(fg=theme.DANGER)
        elif pct < 50:
            self.bat_pct_label.config(fg=theme.WARNING)
        else:
            self.bat_pct_label.config(fg=theme.ACCENT_GREEN)
        self.bat_volt_label.config(text=f"{snap['battery_volt']:.2f} V")
        if snap["charging"]:
            self.bat_charge_label.config(text="⚡ Charging", fg=theme.ACCENT)
        else:
            self.bat_charge_label.config(text="Discharging", fg=theme.TEXT_MUTED)

        # Heap
        heap = snap["heap_bytes"]
        self.heap_label.config(text=_fmt_bytes(heap))
        pct_heap = (heap / 264192.0) * 100 if heap else 0
        self.heap_pct_label.config(text=f"{pct_heap:.0f}% free of ~256 KB")

        # Steps & uptime
        self.steps_label.config(text=f"{snap['steps']:,}")
        self.up_label.config(text=_fmt_uptime(snap["uptime_sec"]))

        # Connection
        if snap["connected"]:
            self.conn_main.config(text="Connected", fg=theme.ACCENT_GREEN)
            self.conn_sub.config(text=f"Port: {snap['port']}")
        else:
            self.conn_main.config(text="Disconnected", fg=theme.DANGER)
            self.conn_sub.config(text="No serial port open")

        # Last heartbeat freshness
        if snap["last_update"] > 0:
            age = time.time() - snap["last_update"]
            self.last_label.config(text=f"{age:.1f}s ago")
            if age > 10:
                self.last_label.config(fg=theme.DANGER)
            elif age > 6:
                self.last_label.config(fg=theme.WARNING)
            else:
                self.last_label.config(fg=theme.ACCENT_GREEN)
        else:
            self.last_label.config(text="never", fg=theme.TEXT_MUTED)
