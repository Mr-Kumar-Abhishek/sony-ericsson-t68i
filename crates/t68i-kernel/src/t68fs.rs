/// Total internal dynamic NOR flash storage on Sony Ericsson T68i: 1 MB (no card slot).
pub const MAX_FLASH_BYTES: usize = 1_048_576;
pub const MAX_CONTACTS: u16 = 500;
pub const MAX_CONTACT_FIELDS: u8 = 8;
pub const MAX_CALL_LOGS_PER_BUCKET: u8 = 10;
pub const MAX_CALENDAR_EVENTS: u16 = 300;
pub const MAX_VOICE_MEMO_SECS: u16 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallBucket {
    Dialed,
    Received,
    Missed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsError {
    FlashFull,
    QuotaExceeded,
}

/// Shared dynamic 1 MB flash store enforcing exact Sony Ericsson T68i quotas.
#[derive(Debug, Clone, Copy)]
pub struct T68Fs {
    used_bytes: usize,
    contacts: u16,
    dialed_calls: u8,
    received_calls: u8,
    missed_calls: u8,
    calendar_events: u16,
    voice_memo_secs: u16,
    media_items: u16,
}

impl Default for T68Fs {
    fn default() -> Self {
        Self::new()
    }
}

impl T68Fs {
    pub const fn new() -> Self {
        Self {
            used_bytes: 0,
            contacts: 0,
            dialed_calls: 0,
            received_calls: 0,
            missed_calls: 0,
            calendar_events: 0,
            voice_memo_secs: 0,
            media_items: 0,
        }
    }

    pub fn store_media(&mut self, size_bytes: usize) -> Result<(), FsError> {
        let next = self
            .used_bytes
            .checked_add(size_bytes)
            .ok_or(FsError::FlashFull)?;
        if next > MAX_FLASH_BYTES {
            return Err(FsError::FlashFull);
        }
        self.used_bytes = next;
        self.media_items = self.media_items.saturating_add(1);
        Ok(())
    }

    pub fn add_contact(&mut self, fields: u8) -> Result<(), FsError> {
        if self.contacts >= MAX_CONTACTS || fields == 0 || fields > MAX_CONTACT_FIELDS {
            return Err(FsError::QuotaExceeded);
        }
        self.store_media(256)?;
        self.contacts += 1;
        Ok(())
    }

    pub fn record_call(&mut self, bucket: CallBucket) {
        let slot = match bucket {
            CallBucket::Dialed => &mut self.dialed_calls,
            CallBucket::Received => &mut self.received_calls,
            CallBucket::Missed => &mut self.missed_calls,
        };
        if *slot < MAX_CALL_LOGS_PER_BUCKET {
            *slot += 1;
        }
    }

    pub fn add_calendar_event(&mut self) -> Result<(), FsError> {
        if self.calendar_events >= MAX_CALENDAR_EVENTS {
            return Err(FsError::QuotaExceeded);
        }
        self.store_media(128)?;
        self.calendar_events += 1;
        Ok(())
    }

    pub fn record_voice_memo(&mut self, seconds: u16) -> Result<(), FsError> {
        let next_secs = self
            .voice_memo_secs
            .checked_add(seconds)
            .ok_or(FsError::QuotaExceeded)?;
        if next_secs > MAX_VOICE_MEMO_SECS {
            return Err(FsError::QuotaExceeded);
        }
        self.store_media((seconds as usize) * 512)?;
        self.voice_memo_secs = next_secs;
        Ok(())
    }

    pub const fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub const fn media_items(&self) -> u16 {
        self.media_items
    }

    pub const fn contacts(&self) -> u16 {
        self.contacts
    }

    pub const fn voice_memo_secs(&self) -> u16 {
        self.voice_memo_secs
    }

    pub fn call_log_counts(&self) -> (u8, u8, u8) {
        (self.dialed_calls, self.received_calls, self.missed_calls)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t68fs_enforces_1mb_limit_and_quotas() {
        let mut fs = T68Fs::new();
        assert!(fs.store_media(MAX_FLASH_BYTES - 512).is_ok());
        assert_eq!(fs.store_media(1024), Err(FsError::FlashFull));

        let mut pim = T68Fs::new();
        assert_eq!(pim.add_contact(9), Err(FsError::QuotaExceeded));
        assert!(pim.add_contact(8).is_ok());
        assert_eq!(pim.record_voice_memo(1_001), Err(FsError::QuotaExceeded));
        assert!(pim.record_voice_memo(60).is_ok());
        for _ in 0..15 {
            pim.record_call(CallBucket::Missed);
        }
        assert_eq!(pim.call_log_counts(), (0, 0, MAX_CALL_LOGS_PER_BUCKET));
    }
}
