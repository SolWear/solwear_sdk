// Emulator ST7789: the portable framebuffer path from the real driver, with
// hardware init/flush as no-ops. sw16 is identity here so the framebuffer holds
// true RGB565 (the emulator presents it directly).
#include "compat.h"
#include <string.h>
#include <math.h>
#include "st7789.h"

static uint16_t s_fb[LCD_W * LCD_H];
static inline uint16_t sw16(uint16_t c) { return c; } // no SPI byte-swap on host

esp_err_t st7789_init(void) {
    memset(s_fb, 0, sizeof(s_fb));
    return ESP_OK;
}
void st7789_set_backlight(uint8_t pct) { (void)pct; }
uint16_t *st7789_get_fb(void) { return s_fb; }
void st7789_flush(void) {} // emulator reads s_fb directly

void st7789_fb_fill(uint16_t color) {
    uint16_t c = sw16(color);
    for (int i = 0; i < LCD_W * LCD_H; i++) s_fb[i] = c;
}
void st7789_fb_pixel(int x, int y, uint16_t color) {
    if (x < 0 || x >= LCD_W || y < 0 || y >= LCD_H) return;
    s_fb[y * LCD_W + x] = sw16(color);
}
void st7789_fb_hline(int x, int y, int len, uint16_t color) {
    if (y < 0 || y >= LCD_H || len <= 0) return;
    if (x < 0) { len += x; x = 0; }
    if (x + len > LCD_W) len = LCD_W - x;
    if (len <= 0) return;
    uint16_t c = sw16(color);
    uint16_t *row = s_fb + y * LCD_W + x;
    for (int i = 0; i < len; i++) row[i] = c;
}
void st7789_fb_vline(int x, int y, int len, uint16_t color) {
    if (x < 0 || x >= LCD_W || len <= 0) return;
    if (y < 0) { len += y; y = 0; }
    if (y + len > LCD_H) len = LCD_H - y;
    if (len <= 0) return;
    uint16_t c = sw16(color);
    for (int i = 0; i < len; i++) s_fb[(y + i) * LCD_W + x] = c;
}
void st7789_fb_rect(int x, int y, int w, int h, uint16_t color) {
    for (int dy = 0; dy < h; dy++) st7789_fb_hline(x, y + dy, w, color);
}
void st7789_fb_rect_outline(int x, int y, int w, int h, uint16_t color) {
    st7789_fb_hline(x, y, w, color);
    st7789_fb_hline(x, y + h - 1, w, color);
    st7789_fb_vline(x, y, h, color);
    st7789_fb_vline(x + w - 1, y, h, color);
}
void st7789_fb_circle(int cx, int cy, int r, uint16_t color) {
    int x = 0, y = r, d = 1 - r;
    while (x <= y) {
        st7789_fb_pixel(cx + x, cy + y, color); st7789_fb_pixel(cx - x, cy + y, color);
        st7789_fb_pixel(cx + x, cy - y, color); st7789_fb_pixel(cx - x, cy - y, color);
        st7789_fb_pixel(cx + y, cy + x, color); st7789_fb_pixel(cx - y, cy + x, color);
        st7789_fb_pixel(cx + y, cy - x, color); st7789_fb_pixel(cx - y, cy - x, color);
        if (d < 0) d += 2 * x + 3; else { d += 2 * (x - y) + 5; y--; }
        x++;
    }
}
void st7789_fb_circle_fill(int cx, int cy, int r, uint16_t color) {
    for (int y = -r; y <= r; y++) {
        int w = (int)sqrtf((float)(r * r - y * y));
        st7789_fb_hline(cx - w, cy + y, 2 * w + 1, color);
    }
}
void st7789_fill(uint16_t color) { st7789_fb_fill(color); }
void st7789_fill_rect(int x, int y, int w, int h, uint16_t color) {
    st7789_fb_rect(x, y, w, h, color);
}
