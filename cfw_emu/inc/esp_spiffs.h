#pragma once
#include "esp_err.h"
#include <stdbool.h>
#include <stddef.h>
typedef struct {
    const char *base_path;
    const char *partition_label;
    size_t max_files;
    bool format_if_mount_failed;
} esp_vfs_spiffs_conf_t;
// No SPIFFS on host: register succeeds, but "/spiffs/..." fopen simply fails,
// which the firmware already handles (receipts/games persistence disabled).
static inline esp_err_t esp_vfs_spiffs_register(const esp_vfs_spiffs_conf_t *c) { (void)c; return ESP_OK; }
static inline esp_err_t esp_vfs_spiffs_unregister(const char *label) { (void)label; return ESP_OK; }
static inline esp_err_t esp_spiffs_info(const char *label, size_t *total, size_t *used) {
    (void)label; if (total) *total = 0; if (used) *used = 0; return ESP_OK;
}
