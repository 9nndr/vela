//! Audio playback state machine & DSP pipeline math:
//! - Persistent queue with Play Next, Enqueue, Remove with Undo, Shuffle, Repeat
//! - Equal-power crossfade curve (0–12s)
//! - Volume normalization gain limiter
//! - Skip-silence RMS detector
//! - SponsorBlock auto-skip jump resolver
//! - Sleep timer & FX state

pub mod effects;

use std::f32::consts::FRAC_PI_2;
use vela_domain::{SponsorSegment, Track, VelaPreferences};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepeatMode {
    Off,
    Queue,
    Track,
}

#[derive(Debug, Clone)]
pub struct RemovedItem {
    pub index: usize,
    pub track: Track,
}

#[derive(Debug, Clone)]
pub struct PlaybackQueue {
    items: Vec<Track>,
    current_index: usize,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    last_removed: Option<RemovedItem>,
}

impl Default for PlaybackQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl PlaybackQueue {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            current_index: 0,
            shuffle: false,
            repeat: RepeatMode::Queue,
            last_removed: None,
        }
    }

    pub fn items(&self) -> &[Track] {
        &self.items
    }

    pub fn current(&self) -> Option<&Track> {
        self.items.get(self.current_index)
    }

    pub fn current_index(&self) -> usize {
        self.current_index
    }

    pub fn load(&mut self, tracks: Vec<Track>, start_index: usize) {
        self.items = tracks;
        self.current_index = if self.items.is_empty() {
            0
        } else {
            start_index.min(self.items.len() - 1)
        };
    }

    pub fn play_next(&mut self, track: Track) {
        if self.items.is_empty() {
            self.items.push(track);
            self.current_index = 0;
        } else {
            let insert_at = (self.current_index + 1).min(self.items.len());
            self.items.insert(insert_at, track);
        }
    }

    pub fn enqueue(&mut self, track: Track) {
        self.items.push(track);
    }

    pub fn remove_at(&mut self, index: usize) -> Option<Track> {
        if index >= self.items.len() {
            return None;
        }
        let track = self.items.remove(index);
        if self.current_index >= self.items.len() && !self.items.is_empty() {
            self.current_index = self.items.len() - 1;
        } else if index < self.current_index && self.current_index > 0 {
            self.current_index -= 1;
        }
        self.last_removed = Some(RemovedItem {
            index,
            track: track.clone(),
        });
        Some(track)
    }

    pub fn undo_remove(&mut self) -> Option<Track> {
        let removed = self.last_removed.take()?;
        let idx = removed.index.min(self.items.len());
        self.items.insert(idx, removed.track.clone());
        Some(removed.track)
    }

    pub fn next(&mut self) -> Option<&Track> {
        if self.items.is_empty() {
            return None;
        }
        match self.repeat {
            RepeatMode::Track => self.current(),
            RepeatMode::Queue => {
                self.current_index = (self.current_index + 1) % self.items.len();
                self.current()
            }
            RepeatMode::Off => {
                if self.current_index + 1 < self.items.len() {
                    self.current_index += 1;
                    self.current()
                } else {
                    None
                }
            }
        }
    }

    pub fn prev(&mut self) -> Option<&Track> {
        if self.items.is_empty() {
            return None;
        }
        if self.current_index > 0 {
            self.current_index -= 1;
        } else if self.repeat == RepeatMode::Queue {
            self.current_index = self.items.len() - 1;
        }
        self.current()
    }
}

/// Equal-power crossfade gains `(outgoing_gain, incoming_gain)` for progress `t` in `[0.0, 1.0]`.
pub fn crossfade_gains(t: f32) -> (f32, f32) {
    let clamped = t.clamp(0.0, 1.0);
    let angle = clamped * FRAC_PI_2;
    (angle.cos(), angle.sin())
}

/// Computes linear volume multiplier from track loudness metadata and user base gain.
pub fn normalization_gain_linear(track_loudness_db: f32, base_gain_db: f32) -> f32 {
    let target_db = (base_gain_db - track_loudness_db).clamp(-18.0, 12.0);
    10f32.powf(target_db / 20.0)
}

/// Returns `true` if a PCM frame slice is below the silence threshold.
pub fn is_silent_frame(samples: &[f32], threshold_db: f32) -> bool {
    if samples.is_empty() {
        return true;
    }
    let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
    let rms = (sum_sq / samples.len() as f32).sqrt();
    let threshold = 10f32.powf(threshold_db / 20.0);
    rms < threshold
}

/// If `position_ms` falls inside any SponsorBlock skip segment, returns the jump target `end_ms`.
pub fn sponsorblock_skip_target(position_ms: u64, segments: &[SponsorSegment]) -> Option<u64> {
    segments
        .iter()
        .find(|s| position_ms >= s.start_ms && position_ms < s.end_ms)
        .map(|s| s.end_ms)
}

#[derive(Debug, Clone)]
pub struct AudioEngineState {
    pub queue: PlaybackQueue,
    pub prefs: VelaPreferences,
    pub position_ms: u64,
    pub is_playing: bool,
    pub sleep_timer_end_ms: Option<u64>,
    pub sponsor_segments: Vec<SponsorSegment>,
}

impl Default for AudioEngineState {
    fn default() -> Self {
        Self {
            queue: PlaybackQueue::new(),
            prefs: VelaPreferences::default(),
            position_ms: 0,
            is_playing: false,
            sleep_timer_end_ms: None,
            sponsor_segments: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(id: &str) -> Track {
        Track {
            id: id.into(),
            title: id.into(),
            artists_text: Some("Artist".into()),
            duration_text: Some("3:20".into()),
            duration_ms: 200_000,
            thumbnail_url: None,
            liked_at: None,
            total_play_time_ms: 0,
            loudness_boost: None,
            blacklisted: false,
            explicit: false,
        }
    }

    #[test]
    fn queue_play_next_remove_and_undo() {
        let mut q = PlaybackQueue::new();
        q.load(vec![mk("a"), mk("b"), mk("c")], 0);
        q.play_next(mk("x"));
        assert_eq!(q.items()[1].id, "x");
        q.remove_at(1);
        assert_eq!(q.items()[1].id, "b");
        let restored = q.undo_remove().unwrap();
        assert_eq!(restored.id, "x");
        assert_eq!(q.items()[1].id, "x");
    }

    #[test]
    fn crossfade_is_equal_power() {
        let (out_g, in_g) = crossfade_gains(0.5);
        let energy = out_g * out_g + in_g * in_g;
        assert!((energy - 1.0).abs() < 1e-4);
    }

    #[test]
    fn skip_silence_detects_quiet_buffer() {
        assert!(is_silent_frame(&[0.0001, -0.0002, 0.0], -45.0));
        assert!(!is_silent_frame(&[0.2, -0.25, 0.15], -45.0));
    }
}
