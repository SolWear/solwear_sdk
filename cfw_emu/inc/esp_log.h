#pragma once
#include <stdio.h>
// Route firmware logs through a hook so the emulator console can capture them.
void csw_log(const char *level, const char *tag, const char *fmt, ...);
#define ESP_LOGI(tag, ...) csw_log("I", tag, __VA_ARGS__)
#define ESP_LOGW(tag, ...) csw_log("W", tag, __VA_ARGS__)
#define ESP_LOGE(tag, ...) csw_log("E", tag, __VA_ARGS__)
#define ESP_LOGD(tag, ...) csw_log("D", tag, __VA_ARGS__)
#define ESP_LOGV(tag, ...) csw_log("V", tag, __VA_ARGS__)
#define esp_log_level_set(tag, level) ((void)0)
