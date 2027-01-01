//! The sounds of the games. All are computed from a few tones, so that nothing has to be stored.

/// When it starts, the pitch at its start and end in Hertz, how long it lasts, and the wave:
/// 0 sine, 1 triangle, 2 square, 3 saw. Times are seconds.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tone(pub f64, pub f64, pub f64, pub f64, pub u8);

pub const SOUNDS: [(&str, &[Tone]); 13] = [
    ("click", &[Tone(0.0, 1200.0, 1200.0, 0.03, 0)]),
    ("pop", &[Tone(0.0, 300.0, 900.0, 0.09, 0)]),
    ("crack", &[Tone(0.0, 420.0, 90.0, 0.07, 3), Tone(0.03, 260.0, 60.0, 0.12, 3), Tone(0.0, 170.0, 60.0, 0.16, 1)]),
    ("knock", &[Tone(0.0, 240.0, 80.0, 0.14, 1), Tone(0.0, 900.0, 300.0, 0.04, 2), Tone(0.05, 600.0, 200.0, 0.05, 2)]),
    ("thud", &[Tone(0.0, 120.0, 45.0, 0.35, 1), Tone(0.0, 200.0, 50.0, 0.12, 3)]),
    ("coin", &[Tone(0.0, 987.8, 987.8, 0.08, 2), Tone(0.08, 1318.5, 1318.5, 0.35, 2)]),
    ("skid", &[Tone(0.0, 980.0, 880.0, 0.2, 1), Tone(0.02, 1240.0, 1130.0, 0.16, 0)]),
    ("boost", &[Tone(0.0, 140.0, 620.0, 0.45, 3), Tone(0.0, 280.0, 1240.0, 0.4, 0)]),
    ("crash", &[Tone(0.0, 300.0, 40.0, 0.5, 3), Tone(0.0, 120.0, 35.0, 0.6, 1), Tone(0.06, 900.0, 200.0, 0.3, 3), Tone(0.16, 1500.0, 500.0, 0.25, 3), Tone(0.3, 700.0, 120.0, 0.3, 3)]),
    ("jump", &[Tone(0.0, 220.0, 520.0, 0.3, 0), Tone(0.05, 330.0, 780.0, 0.25, 0)]),
    ("wrong", &[Tone(0.0, 220.0, 220.0, 0.18, 2), Tone(0.18, 164.8, 164.8, 0.35, 2)]),
    ("win", &[Tone(0.0, 523.3, 523.3, 0.14, 1), Tone(0.12, 659.3, 659.3, 0.14, 1), Tone(0.24, 784.0, 784.0, 0.14, 1), Tone(0.36, 1046.5, 1046.5, 0.6, 1)]),
    ("lose", &[Tone(0.0, 392.0, 392.0, 0.2, 1), Tone(0.2, 349.2, 349.2, 0.2, 1), Tone(0.4, 311.1, 311.1, 0.2, 1), Tone(0.6, 261.6, 196.0, 0.7, 1)]),
];

/// Plays one of them.
pub fn say(name: &str) {
    if let Some((_, tones)) = SOUNDS.iter().find(|s| s.0 == name) {
        play(tones);
    }
}

/// Set by tests, which must not make a noise.
pub static SILENT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// More tones at once are not started.
#[cfg(not(target_arch = "wasm32"))]
const MOST: usize = 24;
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Voices(Vec<(Tone, f64, f64)>);
#[cfg(not(target_arch = "wasm32"))]
impl Voices {
    fn next(&mut self, dt: f64) -> f32 {
        let mut x = 0.0;
        for (Tone(start, from, to, len, wave), t, phase) in &mut self.0 {
            let at = *t - *start;
            *t += dt;
            if at < 0.0 || at >= *len {
                continue;
            }
            *phase = (*phase + (*from + (*to - *from) * at / *len) * dt).fract();
            let p = *phase;
            // Loudness falls to nothing, so that no end clicks.
            x += (at / 0.005).min(1.0) * (1.0 - at / *len) * match wave {
                0 => (p * std::f64::consts::TAU).sin() * 0.4,
                1 => (1.0 - 4.0 * (p - 0.5).abs()) * 0.4,
                2 => if p < 0.5 { 0.12 } else { -0.12 },
                _ => (p * 2.0 - 1.0) * 0.2,
            };
        }
        self.0.retain(|(Tone(start, _, _, len, _), t, _)| *t - start < *len);
        x.tanh() as f32
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod speaker {
    use super::{MOST, Tone, Voices};
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::cell::RefCell;
    use std::sync::Mutex;
    static VOICES: Mutex<Voices> = Mutex::new(Voices(vec![]));
    thread_local! {
        static STREAM: RefCell<Option<cpal::Stream>> = const { RefCell::new(None) };
    }
    pub fn play(tones: &[Tone]) {
        if super::SILENT.load(std::sync::atomic::Ordering::Relaxed) {
            return;
        }
        // Without a speaker the game goes on in silence.
        if !STREAM.with_borrow_mut(|s| { if s.is_none() { *s = open() } s.is_some() }) {
            return;
        }
        let mut v = VOICES.lock().unwrap_or_else(|e| e.into_inner());
        let room = MOST.saturating_sub(v.0.len());
        v.0.extend(tones.iter().take(room).map(|t| (*t, 0.0, 0.0)));
    }
    fn open() -> Option<cpal::Stream> {
        let dev = cpal::default_host().default_output_device()?;
        let cfg = dev.default_output_config().ok()?;
        if cfg.sample_format() != cpal::SampleFormat::F32 {
            return None;
        }
        let config: cpal::StreamConfig = cfg.into();
        let (channels, dt) = ((config.channels as usize).max(1), 1.0 / config.sample_rate as f64);
        let s = dev.build_output_stream(config, move |o: &mut [f32], _: &cpal::OutputCallbackInfo| {
            let mut v = VOICES.lock().unwrap_or_else(|e| e.into_inner());
            for f in o.chunks_mut(channels) {
                f.fill(v.next(dt));
            }
        }, |_| {}, None).ok()?;
        s.play().ok()?;
        Some(s)
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use speaker::play;
#[cfg(target_arch = "wasm32")]
pub fn play(tones: &[Tone]) {
    let flat: Vec<f64> = tones.iter().flat_map(|t| [t.0, t.1, t.2, t.3, t.4 as f64]).collect();
    crate::web::play_tones(&flat);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_sound_is_too_loud_or_endless() {
        for (name, tones) in SOUNDS {
            let mut v = Voices(tones.iter().map(|t| (*t, 0.0, 0.0)).collect());
            let mut loud = 0f32;
            let mut n = 0;
            while !v.0.is_empty() {
                let x = v.next(1.0 / 48000.0);
                loud = loud.max(x.abs());
                n += 1;
                assert!(x.is_finite() && n < 48000 * 2, "{name}");
            }
            assert!((0.05..0.9).contains(&loud), "{name} {loud}");
            assert_eq!(v.next(0.001), 0.0);
        }
    }
}
