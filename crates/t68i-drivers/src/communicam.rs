/// Optional clip-on MCA-25 CommuniCam VGA camera accessory (no built-in camera on body).
pub const COMMUNICAM_VGA_WIDTH: u16 = 640;
pub const COMMUNICAM_VGA_HEIGHT: u16 = 480;
pub const COMMUNICAM_AVG_JPEG_BYTES: usize = 36_864;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CamError {
    AccessoryDetached,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommuniCamFrame {
    pub width: u16,
    pub height: u16,
    pub jpeg_bytes: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct CommuniCamDriver {
    pub attached: bool,
    pub captures: u32,
}

impl Default for CommuniCamDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl CommuniCamDriver {
    pub const fn new() -> Self {
        Self {
            attached: false,
            captures: 0,
        }
    }

    pub fn attach(&mut self) {
        self.attached = true;
    }

    pub fn detach(&mut self) {
        self.attached = false;
    }

    pub fn capture_vga(&mut self) -> Result<CommuniCamFrame, CamError> {
        if !self.attached {
            return Err(CamError::AccessoryDetached);
        }
        self.captures = self.captures.saturating_add(1);
        Ok(CommuniCamFrame {
            width: COMMUNICAM_VGA_WIDTH,
            height: COMMUNICAM_VGA_HEIGHT,
            jpeg_bytes: COMMUNICAM_AVG_JPEG_BYTES,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mca25_communicam_requires_attachment_for_vga_capture() {
        let mut cam = CommuniCamDriver::new();
        assert_eq!(cam.capture_vga(), Err(CamError::AccessoryDetached));
        cam.attach();
        let frame = cam.capture_vga().unwrap();
        assert_eq!(frame.width, 640);
        assert_eq!(frame.height, 480);
        assert_eq!(cam.captures, 1);
    }
}
