/// Least-privilege capability bitmask for isolated T68i user-space servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapSet(u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapError {
    PermissionDenied,
}

impl CapSet {
    pub const NONE: Self = Self(0);
    pub const DISPLAY: Self = Self(1 << 0);
    pub const JOYSTICK: Self = Self(1 << 1);
    pub const COMMUNICAM: Self = Self(1 << 2);
    pub const MODEM: Self = Self(1 << 3);
    pub const CONNECTIVITY: Self = Self(1 << 4);
    pub const AUDIO: Self = Self(1 << 5);
    pub const PMU: Self = Self(1 << 6);
    pub const FLASH: Self = Self(1 << 7);
    pub const T68FS: Self = Self(1 << 8);

    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn contains(self, required: Self) -> bool {
        (self.0 & required.0) == required.0
    }

    pub const fn require(self, required: Self) -> Result<(), CapError> {
        if self.contains(required) {
            Ok(())
        } else {
            Err(CapError::PermissionDenied)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn least_privilege_capabilities_enforced() {
        let ui_caps = CapSet::DISPLAY.union(CapSet::JOYSTICK);
        assert!(ui_caps.require(CapSet::DISPLAY).is_ok());
        assert_eq!(
            ui_caps.require(CapSet::MODEM),
            Err(CapError::PermissionDenied)
        );
        assert_eq!(
            ui_caps.require(CapSet::COMMUNICAM),
            Err(CapError::PermissionDenied)
        );
    }
}
