#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoystickDir {
    Up,
    Down,
    Left,
    Right,
    Press,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideKey {
    VolumeUp,
    VolumeDown,
}

#[derive(Debug, Clone, Copy)]
pub struct JoystickDriver {
    pub last_dir: Option<JoystickDir>,
    pub last_digit: Option<u8>,
    pub volume: u8,
}

impl Default for JoystickDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl JoystickDriver {
    pub const fn new() -> Self {
        Self {
            last_dir: None,
            last_digit: None,
            volume: 5,
        }
    }

    pub fn move_stick(&mut self, dir: JoystickDir) {
        self.last_dir = Some(dir);
    }

    pub fn press_digit(&mut self, digit: u8) {
        if digit <= 9 {
            self.last_digit = Some(digit);
        }
    }

    pub fn press_side_key(&mut self, key: SideKey) {
        match key {
            SideKey::VolumeUp => {
                if self.volume < 8 {
                    self.volume += 1;
                }
            }
            SideKey::VolumeDown => {
                if self.volume > 0 {
                    self.volume -= 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_way_joystick_and_side_volume_keys() {
        let mut joy = JoystickDriver::new();
        joy.move_stick(JoystickDir::Right);
        joy.move_stick(JoystickDir::Press);
        assert_eq!(joy.last_dir, Some(JoystickDir::Press));

        joy.press_side_key(SideKey::VolumeUp);
        assert_eq!(joy.volume, 6);
        joy.press_digit(7);
        assert_eq!(joy.last_digit, Some(7));
    }
}
