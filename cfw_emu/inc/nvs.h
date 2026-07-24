#pragma once
#include "esp_err.h"
#include <stddef.h>
typedef unsigned int nvs_handle_t;
typedef enum { NVS_READONLY = 0, NVS_READWRITE = 1 } nvs_open_mode_t;
// Minimal stub: reads report "not found" (firmware falls back to defaults),
// writes succeed. Good enough for emulator UI; real persistence is Phase 4.
static inline esp_err_t nvs_open(const char *ns, nvs_open_mode_t m, nvs_handle_t *h) {
    (void)ns; (void)m; if (h) *h = 1; return ESP_OK;
}
static inline void nvs_close(nvs_handle_t h) { (void)h; }
static inline esp_err_t nvs_commit(nvs_handle_t h) { (void)h; return ESP_OK; }
static inline esp_err_t nvs_get_blob(nvs_handle_t h, const char *k, void *o, size_t *l) {
    (void)h; (void)k; (void)o; (void)l; return ESP_ERR_NVS_NOT_FOUND;
}
static inline esp_err_t nvs_set_blob(nvs_handle_t h, const char *k, const void *v, size_t l) {
    (void)h; (void)k; (void)v; (void)l; return ESP_OK;
}
static inline esp_err_t nvs_get_str(nvs_handle_t h, const char *k, char *o, size_t *l) {
    (void)h; (void)k; (void)o; (void)l; return ESP_ERR_NVS_NOT_FOUND;
}
static inline esp_err_t nvs_set_str(nvs_handle_t h, const char *k, const char *v) {
    (void)h; (void)k; (void)v; return ESP_OK;
}
static inline esp_err_t nvs_get_u8(nvs_handle_t h, const char *k, unsigned char *o) {
    (void)h; (void)k; (void)o; return ESP_ERR_NVS_NOT_FOUND;
}
static inline esp_err_t nvs_set_u8(nvs_handle_t h, const char *k, unsigned char v) {
    (void)h; (void)k; (void)v; return ESP_OK;
}
static inline esp_err_t nvs_get_u32(nvs_handle_t h, const char *k, unsigned int *o) {
    (void)h; (void)k; (void)o; return ESP_ERR_NVS_NOT_FOUND;
}
static inline esp_err_t nvs_set_u32(nvs_handle_t h, const char *k, unsigned int v) {
    (void)h; (void)k; (void)v; return ESP_OK;
}
static inline esp_err_t nvs_erase_key(nvs_handle_t h, const char *k) {
    (void)h; (void)k; return ESP_OK;
}
static inline esp_err_t nvs_erase_all(nvs_handle_t h) { (void)h; return ESP_OK; }
