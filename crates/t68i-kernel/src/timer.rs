/// 1 kHz system tick timer with screensaver / backlight timeout tracking.
#[derive(Debug, Clone, Copy)]
pub struct SysTimer {
    ticks_ms: u64,
    last_activity_ms: u64,
    backlight_timeout_ms: u64,
}

impl Default for SysTimer {
    fn default() -> Self {
        Self::new(15_000)
    }
}

impl SysTimer {
    pub const fn new(backlight_timeout_ms: u64) -> Self {
        Self {
            ticks_ms: 0,
            last_activity_ms: 0,
            backlight_timeout_ms,
        }
    }

    pub fn advance(&mut self, delta_ms: u64) {
        self.ticks_ms = self.ticks_ms.saturating_add(delta_ms);
    }

    pub fn record_activity(&mut self) {
        self.last_activity_ms = self.ticks_ms;
    }

    pub const fn is_backlight_expired(&self) -> bool {
        self.ticks_ms.saturating_sub(self.last_activity_ms) >= self.backlight_timeout_ms
    }

    pub const fn now_ms(&self) -> u64 {
        self.ticks_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_tracks_backlight_timeout() {
        let mut timer = SysTimer::new(10_000);
        timer.advance(5_000);
        assert!(!timer.is_backlight_expired());
        timer.advance(5_000);
        assert!(timer.is_backlight_expired());
        timer.record_activity();
        assert!(!timer.is_backlight_expired());
    }
}
