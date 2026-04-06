"""Parse SolWearOS serial log lines into structured data."""
import re

# [STATUS] batt=82 volt=3.94 heap=112640 steps=3421 uptime=3721 charging=0
STATUS_RE = re.compile(
    r"\[STATUS\]\s+"
    r"batt=(?P<batt>\d+)\s+"
    r"volt=(?P<volt>[\d.]+)\s+"
    r"heap=(?P<heap>\d+)\s+"
    r"steps=(?P<steps>\d+)\s+"
    r"uptime=(?P<uptime>\d+)\s+"
    r"charging=(?P<charging>[01])"
)

FW_RE = re.compile(r"=== SolWearOS (v[\d.]+) ===")


def classify(line: str) -> str:
    """Return a tag name for color-coding the line in the console view."""
    s = line.strip()
    if s.startswith("[HAL]"):    return "hal"
    if s.startswith("[CORE]"):   return "core"
    if s.startswith("[BATT]"):   return "batt"
    if s.startswith("[STATUS]"): return "status"
    if s.startswith("[BOOT]"):   return "boot"
    if s.startswith("[APP]"):    return "app"
    if "FATAL" in s or "Error" in s or "ERROR" in s or "not found" in s:
        return "error"
    return "plain"


def parse_status(line: str):
    """If line is a [STATUS] heartbeat, return parsed dict; else None."""
    m = STATUS_RE.search(line)
    if not m:
        return None
    return {
        "batt":     int(m.group("batt")),
        "volt":     float(m.group("volt")),
        "heap":     int(m.group("heap")),
        "steps":    int(m.group("steps")),
        "uptime":   int(m.group("uptime")),
        "charging": m.group("charging") == "1",
    }


def parse_fw(line: str):
    """If line is the boot banner, return version string; else None."""
    m = FW_RE.search(line)
    return m.group(1) if m else None
