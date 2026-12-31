//! Native Rust DSP parameters for Bass Boost (biquad low-shelf) and
//! 7 PresetReverb room models matching Android `PresetReverb` & eXMusic `PlayerPreferences.Reverb`.

use vela_domain::ReverbPreset;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiquadCoeffs {
    pub b0: f32,
    pub b1: f32,
    pub b2: f32,
    pub a1: f32,
    pub a2: f32,
}

/// Computes normalized low-shelf filter coefficients for Bass Boost level `0..=1000`.
pub fn bass_boost_low_shelf(sample_rate_hz: f32, level_0_1000: u16) -> BiquadCoeffs {
    let gain_db = (level_0_1000.min(1000) as f32 / 1000.0) * 12.0;
    let freq = 100.0_f32;
    let a = 10.0_f32.powf(gain_db / 40.0);
    let w0 = 2.0 * std::f32::consts::PI * freq / sample_rate_hz.max(8000.0);
    let cos_w0 = w0.cos();
    let sin_w0 = w0.sin();
    let alpha = sin_w0 / 2.0 * std::f32::consts::SQRT_2;
    let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;

    let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
    let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
    let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
    let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
    let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
    let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;

    BiquadCoeffs {
        b0: b0 / a0,
        b1: b1 / a0,
        b2: b2 / a0,
        a1: a1 / a0,
        a2: a2 / a0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReverbParams {
    pub wet_mix: f32,
    pub decay_ms: u32,
    pub pre_delay_ms: u32,
    pub damping: f32,
}

pub fn reverb_params(preset: ReverbPreset) -> ReverbParams {
    match preset {
        ReverbPreset::None => ReverbParams { wet_mix: 0.0, decay_ms: 0, pre_delay_ms: 0, damping: 0.0 },
        ReverbPreset::SmallRoom => ReverbParams { wet_mix: 0.18, decay_ms: 420, pre_delay_ms: 8, damping: 0.55 },
        ReverbPreset::MediumRoom => ReverbParams { wet_mix: 0.24, decay_ms: 780, pre_delay_ms: 14, damping: 0.48 },
        ReverbPreset::LargeRoom => ReverbParams { wet_mix: 0.30, decay_ms: 1200, pre_delay_ms: 20, damping: 0.42 },
        ReverbPreset::MediumHall => ReverbParams { wet_mix: 0.35, decay_ms: 1850, pre_delay_ms: 28, damping: 0.36 },
        ReverbPreset::LargeHall => ReverbParams { wet_mix: 0.42, decay_ms: 2600, pre_delay_ms: 36, damping: 0.30 },
        ReverbPreset::Plate => ReverbParams { wet_mix: 0.38, decay_ms: 1950, pre_delay_ms: 4, damping: 0.22 },
    }
}
