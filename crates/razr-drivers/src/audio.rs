/// 24-voice polyphonic + MP3 ringtone synthesizer and vibration motor driver.
pub const MAX_POLYPHONY_VOICES: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingMode {
    RingAndVibrate,
    VibrateOnly,
    Silent,
}

#[derive(Debug, Clone, Copy)]
pub struct AudioDriver {
    pub active_voices: u8,
    pub mp3_playing: bool,
    pub speakerphone: bool,
    pub vibrating: bool,
    pub mode: RingMode,
}

impl Default for AudioDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioDriver {
    pub const fn new() -> Self {
        Self {
            active_voices: 0,
            mp3_playing: false,
            speakerphone: false,
            vibrating: false,
            mode: RingMode::RingAndVibrate,
        }
    }

    pub fn trigger_incoming_ring(&mut self, use_mp3: bool) {
        match self.mode {
            RingMode::RingAndVibrate => {
                self.vibrating = true;
                self.mp3_playing = use_mp3;
                self.active_voices = if use_mp3 {
                    0
                } else {
                    MAX_POLYPHONY_VOICES as u8
                };
            }
            RingMode::VibrateOnly => {
                self.vibrating = true;
                self.mp3_playing = false;
                self.active_voices = 0;
            }
            RingMode::Silent => {
                self.stop_ring();
            }
        }
    }

    pub fn stop_ring(&mut self) {
        self.vibrating = false;
        self.mp3_playing = false;
        self.active_voices = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_supports_24_voice_and_mp3_ring() {
        let mut audio = AudioDriver::new();
        audio.trigger_incoming_ring(false);
        assert_eq!(audio.active_voices, 24);
        assert!(audio.vibrating);
        audio.trigger_incoming_ring(true);
        assert!(audio.mp3_playing);
        audio.stop_ring();
        assert!(!audio.vibrating);
    }
}
