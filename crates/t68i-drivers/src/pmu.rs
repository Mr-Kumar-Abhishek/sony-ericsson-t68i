/// Removable Li-Ion 700 mAh BST-14 battery PMU (up to 300h standby, 11h talk).
pub const BATTERY_MAH: u16 = 700;
pub const STANDBY_HOURS: u16 = 300;
pub const TALK_HOURS: u16 = 11;

#[derive(Debug, Clone, Copy)]
pub struct PmuDriver {
    pub capacity_mah: u16,
    pub charge_pct: u8,
    pub charging: bool,
}

impl Default for PmuDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl PmuDriver {
    pub const fn new() -> Self {
        Self {
            capacity_mah: BATTERY_MAH,
            charge_pct: 100,
            charging: false,
        }
    }

    pub fn drain_pct(&mut self, delta: u8) {
        self.charge_pct = self.charge_pct.saturating_sub(delta);
    }

    pub const fn estimated_standby_hours(&self) -> u16 {
        (STANDBY_HOURS * self.charge_pct as u16) / 100
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pmu_models_700mah_bst14() {
        let mut pmu = PmuDriver::new();
        assert_eq!(pmu.capacity_mah, 700);
        assert_eq!(pmu.estimated_standby_hours(), 300);
        pmu.drain_pct(50);
        assert_eq!(pmu.estimated_standby_hours(), 150);
    }
}
