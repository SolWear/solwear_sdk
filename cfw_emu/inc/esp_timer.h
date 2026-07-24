#pragma once
#include <stdint.h>
// Microseconds since boot (monotonic). Implemented in sys_emu.c.
int64_t esp_timer_get_time(void);
