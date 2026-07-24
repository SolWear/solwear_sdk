// csw = C-SolWear emulator entry. Runs the real firmware app_main() on a
// background thread; the host reads the framebuffer + injects input.
#include "compat.h"
#include <windows.h>
#include <process.h>
#include <stdio.h>
#include <string.h>
#include <stdint.h>
#include "st7789.h"

extern void app_main(void);            // main.c
void csw_set_battery(int mv, int charging); // hal_emu.c
void csw_inject_button(int ev);             // hal_emu.c
void csw_set_log_sink(void (*sink)(const char *)); // sys_emu.c

static unsigned __stdcall fw_thread(void *arg) { (void)arg; app_main(); return 0; }

void csw_boot(void) {
    _beginthreadex(NULL, 0, fw_thread, NULL, 0, NULL);
}
void csw_get_fb(uint16_t *dst) {
    uint16_t *fb = st7789_get_fb();
    if (fb && dst) memcpy(dst, fb, (size_t)LCD_W * LCD_H * sizeof(uint16_t));
}

#ifdef CSW_TEST
int main(void) {
    csw_set_battery(3900, 0);
    csw_boot();
    Sleep(1500); // boot + render a few frames

    static uint16_t fb[LCD_W * LCD_H];
    csw_get_fb(fb);
    FILE *f = fopen("cframe.ppm", "wb");
    if (!f) { printf("cannot open cframe.ppm\n"); return 1; }
    fprintf(f, "P6\n%d %d\n255\n", LCD_W, LCD_H);
    for (int i = 0; i < LCD_W * LCD_H; i++) {
        uint16_t p = fb[i];
        unsigned char r = (unsigned char)(((p >> 11) & 0x1f) << 3); r |= r >> 5;
        unsigned char g = (unsigned char)(((p >> 5) & 0x3f) << 2); g |= g >> 6;
        unsigned char b = (unsigned char)((p & 0x1f) << 3); b |= b >> 5;
        fputc(r, f); fputc(g, f); fputc(b, f);
    }
    fclose(f);
    printf("wrote cframe.ppm\n");
    return 0;
}
#endif
