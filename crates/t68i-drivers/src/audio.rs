/// Monophonic ringtone synthesizer, Melody Composer, vibration, and 1,000s voice memo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioMode {
    Silent,
    MonophonicRing(u16),
    ComposerPreview,
    VoiceMemoRecording,
}

#[derive(Debug, Clone, Copy)]
pub struct AudioDriver {
    pub mode: AudioMode,
    pub vibration_on: bool,
    pub composed_notes: u16,
}

impl Default for AudioDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioDriver {
    pub const fn new() -> Self {
        Self {
            mode: AudioMode::Silent,
            vibration_on: false,
            composed_notes: 0,
        }
    }

    pub fn play_monophonic_ring(&mut self, freq_hz: u16, vibrate: bool) {
        self.mode = AudioMode::MonophonicRing(freq_hz);
        self.vibration_on = vibrate;
    }

    pub fn compose_note(&mut self) {
        self.mode = AudioMode::ComposerPreview;
        self.composed_notes = self.composed_notes.saturating_add(1);
    }

    pub fn stop(&mut self) {
        self.mode = AudioMode::Silent;
        self.vibration_on = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_supports_monophonic_ring_and_composer() {
        let mut audio = AudioDriver::new();
        audio.compose_note();
        assert_eq!(audio.mode, AudioMode::ComposerPreview);
        assert_eq!(audio.composed_notes, 1);

        audio.play_monophonic_ring(880, true);
        assert_eq!(audio.mode, AudioMode::MonophonicRing(880));
        assert!(audio.vibration_on);
    }
}
