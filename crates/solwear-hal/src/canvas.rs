//! Portable RGB565 canvas. Writes pixels into an owned framebuffer using the
//! same primitives on device and emulator. The platform's `DisplayHal::present`
//! is what actually pushes the finished frame to hardware/window.

use crate::{FB_LEN, LCD_H, LCD_W};
use font8x8::legacy::BASIC_LEGACY;

/// SolWear palette, RGB565.
pub mod colors {
    pub const BLACK: u16 = 0x0000;
    pub const WHITE: u16 = 0xFFFF;
    pub const DIM: u16 = 0x4208;
    pub const GREY: u16 = 0x8410;
    pub const SOL_GREEN: u16 = 0x178B;
    pub const SOL_PURPLE: u16 = 0x9A9F;
    pub const WARN: u16 = 0xFD20;
    pub const GOOD: u16 = 0x07E0;
    pub const BG: u16 = 0x0000;
}

/// Pack 8-bit RGB into RGB565.
#[inline]
pub const fn rgb565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) & 0xF8) << 8) | (((g as u16) & 0xFC) << 3) | (((b as u16) & 0xF8) >> 3)
}

pub struct Canvas {
    px: Vec<u16>,
}

impl Canvas {
    pub fn new() -> Self {
        Self { px: vec![0u16; FB_LEN] }
    }

    /// Raw framebuffer, row-major, `LCD_W * LCD_H` RGB565 pixels.
    #[inline]
    pub fn buf(&self) -> &[u16] {
        &self.px
    }

    #[inline]
    pub fn clear(&mut self, color: u16) {
        self.px.iter_mut().for_each(|p| *p = color);
    }

    #[inline]
    pub fn pixel(&mut self, x: i32, y: i32, color: u16) {
        if x >= 0 && y >= 0 && (x as usize) < LCD_W && (y as usize) < LCD_H {
            self.px[y as usize * LCD_W + x as usize] = color;
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u16) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.pixel(xx, yy, color);
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u16) {
        self.hline(x, y, w, color);
        self.hline(x, y + h - 1, w, color);
        self.vline(x, y, h, color);
        self.vline(x + w - 1, y, h, color);
    }

    pub fn hline(&mut self, x: i32, y: i32, w: i32, color: u16) {
        for xx in x..x + w {
            self.pixel(xx, y, color);
        }
    }

    pub fn vline(&mut self, x: i32, y: i32, h: i32, color: u16) {
        for yy in y..y + h {
            self.pixel(x, yy, color);
        }
    }

    /// Filled circle (used by the analog watch face / status dots).
    pub fn fill_circle(&mut self, cx: i32, cy: i32, r: i32, color: u16) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r {
                    self.pixel(cx + dx, cy + dy, color);
                }
            }
        }
    }

    /// Draw text with the built-in 8x8 font at integer `scale` (1 = 8px tall).
    /// Returns the x cursor just past the last glyph.
    pub fn text(&mut self, x: i32, y: i32, s: &str, color: u16, scale: i32) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            self.glyph(cx, y, ch, color, scale);
            cx += 8 * scale;
        }
        cx
    }

    /// Centered text helper.
    pub fn text_centered(&mut self, y: i32, s: &str, color: u16, scale: i32) {
        let w = s.chars().count() as i32 * 8 * scale;
        let x = (LCD_W as i32 - w) / 2;
        self.text(x, y, s, color, scale);
    }

    fn glyph(&mut self, x: i32, y: i32, ch: char, color: u16, scale: i32) {
        let idx = ch as usize;
        if idx >= 128 {
            return;
        }
        let rows = BASIC_LEGACY[idx];
        for (ry, bits) in rows.iter().enumerate() {
            for rx in 0..8 {
                if bits & (1 << rx) != 0 {
                    if scale == 1 {
                        self.pixel(x + rx, y + ry as i32, color);
                    } else {
                        self.fill_rect(
                            x + rx * scale,
                            y + ry as i32 * scale,
                            scale,
                            scale,
                            color,
                        );
                    }
                }
            }
        }
    }
}

impl Default for Canvas {
    fn default() -> Self {
        Self::new()
    }
}
