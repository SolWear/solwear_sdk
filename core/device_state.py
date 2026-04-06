"""Shared device state — written by serial reader thread, read by UI thread."""
import threading
import time


class DeviceState:
    def __init__(self):
        self._lock = threading.Lock()
        self.battery_pct = 0
        self.battery_volt = 0.0
        self.heap_bytes = 0
        self.steps = 0
        self.uptime_sec = 0
        self.charging = False
        self.last_update_ts = 0.0  # epoch seconds when last [STATUS] arrived
        self.connected = False
        self.port = ""
        self.fw_version = "unknown"

    def update_status(self, batt, volt, heap, steps, uptime, charging):
        with self._lock:
            self.battery_pct = batt
            self.battery_volt = volt
            self.heap_bytes = heap
            self.steps = steps
            self.uptime_sec = uptime
            self.charging = charging
            self.last_update_ts = time.time()

    def set_connected(self, connected, port=""):
        with self._lock:
            self.connected = connected
            self.port = port

    def set_fw(self, version):
        with self._lock:
            self.fw_version = version

    def snapshot(self):
        """Return a thread-safe copy as a plain dict."""
        with self._lock:
            return {
                "battery_pct":   self.battery_pct,
                "battery_volt":  self.battery_volt,
                "heap_bytes":    self.heap_bytes,
                "steps":         self.steps,
                "uptime_sec":    self.uptime_sec,
                "charging":      self.charging,
                "last_update":   self.last_update_ts,
                "connected":     self.connected,
                "port":          self.port,
                "fw_version":    self.fw_version,
            }
