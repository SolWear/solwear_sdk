"""Background serial reader thread.

Connects to the RP2040 over USB CDC, streams every line into a queue for the
console widget, and parses [STATUS] heartbeats into the shared DeviceState.
"""
import re
import threading
import time
import queue

try:
    import serial
    from serial.tools import list_ports
except ImportError:
    serial = None
    list_ports = None


# [STATUS] batt=87 volt=4.05 heap=180432 steps=123 uptime=456 charging=0
STATUS_RE = re.compile(
    r"\[STATUS\]\s+batt=(\d+)\s+volt=([\d.]+)\s+heap=(\d+)\s+steps=(\d+)\s+uptime=(\d+)\s+charging=(\d)"
)


def list_serial_ports():
    if list_ports is None:
        return []
    return [p.device for p in list_ports.comports()]


class SerialReader:
    def __init__(self, state, log_queue):
        self.state = state
        self.log_queue = log_queue
        self._thread = None
        self._stop = threading.Event()
        self._ser = None
        self.port = None
        self.baud = 115200

    def is_running(self):
        return self._thread is not None and self._thread.is_alive()

    def connect(self, port, baud=115200):
        if serial is None:
            self.log_queue.put(("error", "pyserial not installed — pip install pyserial"))
            return False
        self.disconnect()
        self.port = port
        self.baud = baud
        try:
            self._ser = serial.Serial(port, baud, timeout=0.1)
        except Exception as e:
            self.log_queue.put(("error", f"Failed to open {port}: {e}"))
            return False
        self.state.set_connected(True, port)
        self._stop.clear()
        self._thread = threading.Thread(target=self._run, daemon=True)
        self._thread.start()
        self.log_queue.put(("info", f"Connected to {port} @ {baud}"))
        return True

    def disconnect(self):
        self._stop.set()
        if self._ser is not None:
            try:
                self._ser.close()
            except Exception:
                pass
            self._ser = None
        self.state.set_connected(False)
        if self._thread is not None:
            self._thread.join(timeout=1.0)
            self._thread = None

    def write(self, data):
        if self._ser is None:
            return False
        try:
            if isinstance(data, str):
                data = data.encode("utf-8")
            self._ser.write(data)
            return True
        except Exception as e:
            self.log_queue.put(("error", f"Write failed: {e}"))
            return False

    def _run(self):
        buf = b""
        while not self._stop.is_set():
            try:
                chunk = self._ser.read(256)
            except Exception as e:
                self.log_queue.put(("error", f"Serial error: {e}"))
                break
            if not chunk:
                continue
            buf += chunk
            while b"\n" in buf:
                line, _, buf = buf.partition(b"\n")
                try:
                    text = line.decode("utf-8", errors="replace").rstrip("\r")
                except Exception:
                    text = repr(line)
                self._handle_line(text)
        self.state.set_connected(False)

    def _handle_line(self, text):
        # Parse [STATUS] heartbeat
        m = STATUS_RE.search(text)
        if m:
            batt, volt, heap, steps, uptime, charging = m.groups()
            self.state.update_status(
                int(batt), float(volt), int(heap), int(steps), int(uptime), charging == "1"
            )

        # FW banner
        if "SolWearOS v" in text:
            try:
                ver = text.split("SolWearOS v", 1)[1].strip().split()[0]
                self.state.set_fw(ver)
            except Exception:
                pass

        # Categorize for color
        if text.startswith("[HAL]"):
            cat = "hal"
        elif text.startswith("[CORE]"):
            cat = "core"
        elif text.startswith("[BATT]"):
            cat = "batt"
        elif text.startswith("[STATUS]"):
            cat = "status"
        elif text.startswith("[BOOT]"):
            cat = "boot"
        elif text.startswith("[APP]"):
            cat = "app"
        elif "FATAL" in text or "ERROR" in text or "fail" in text.lower():
            cat = "error"
        else:
            cat = "plain"

        self.log_queue.put((cat, text))
