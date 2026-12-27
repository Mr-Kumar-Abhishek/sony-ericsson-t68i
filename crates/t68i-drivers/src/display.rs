use t68i_arch::mmio::WriteOnly;

/// Sony Ericsson T68i STN display: 101 x 80, 256 colors (8-bit Rgb332).
pub const STN_WIDTH: u16 = 101;
pub const STN_HEIGHT: u16 = 80;
pub const STN_COLORS: u16 = 256;

pub const STN_LCD_MMIO_BASE: usize = 0x4800_1000;

/// 8-bit R3G3B2 packed color for the 256-color STN LCD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb332(pub u8);

impl Rgb332 {
    pub const ARCTIC_BLUE: Self = Self::from_rgb(0x38, 0xBD, 0xF8);
    pub const BLACK: Self = Self(0x00);

    pub const fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        let r3 = (r >> 5) & 0x07;
        let g3 = (g >> 5) & 0x07;
        let b2 = (b >> 6) & 0x03;
        Self((r3 << 5) | (g3 << 2) | b2)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    StandbyWallpaper,
    MenuIconGrid,
    PhotoCall(u16),
    Screensaver,
    GameFrame,
}

#[derive(Debug, Clone, Copy)]
pub struct StnDisplayDriver {
    pub backlight_on: bool,
    pub contrast: u8,
    pub mode: DisplayMode,
    pub frames_flushed: u32,
}

impl Default for StnDisplayDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl StnDisplayDriver {
    pub const fn new() -> Self {
        Self {
            backlight_on: true,
            contrast: 72,
            mode: DisplayMode::StandbyWallpaper,
            frames_flushed: 0,
        }
    }

    pub fn set_mode(&mut self, mode: DisplayMode) {
        self.mode = mode;
        self.frames_flushed = self.frames_flushed.saturating_add(1);
    }

    pub fn set_backlight(&mut self, on: bool) {
        self.backlight_on = on;
        if !on {
            self.mode = DisplayMode::Screensaver;
        }
    }

    /// Write active 101x80 STN display state to MMIO.
    ///
    /// # Safety
    /// Caller must ensure `STN_LCD_MMIO_BASE` is valid on target hardware.
    pub unsafe fn flush_mmio(&self) {
        let reg = WriteOnly::<u32>::new(STN_LCD_MMIO_BASE);
        unsafe {
            reg.write(((self.backlight_on as u32) << 8) | self.contrast as u32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stn_256_color_display_and_photo_call() {
        assert_eq!(STN_WIDTH, 101);
        assert_eq!(STN_HEIGHT, 80);
        assert_eq!(STN_COLORS, 256);

        let mut disp = StnDisplayDriver::new();
        disp.set_mode(DisplayMode::PhotoCall(42));
        assert_eq!(disp.mode, DisplayMode::PhotoCall(42));
        assert_eq!(disp.frames_flushed, 1);

        disp.set_backlight(false);
        assert!(!disp.backlight_on);
        assert_eq!(disp.mode, DisplayMode::Screensaver);
    }
}
