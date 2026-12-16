use rodio::{OutputStream, Sink, Source};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchProfile {
    pub id: String,
    pub name: String,
    pub feel: String,
    pub description: String,
    pub click_hz: f32,
    pub body_hz: f32,
    pub decay_ms: f32,
    pub clickiness: f32,
}

pub fn switch_profiles() -> Vec<SwitchProfile> {
    vec![
        SwitchProfile {
            id: "topre".into(),
            name: "Topre (HHKB)".into(),
            feel: "Thocky Tactile".into(),
            description: "Deep electrostatic-capacitive thock with soft bottom-out.".into(),
            click_hz: 420.0,
            body_hz: 165.0,
            decay_ms: 48.0,
            clickiness: 0.22,
        },
        SwitchProfile {
            id: "mx_blue".into(),
            name: "Cherry MX Blue".into(),
            feel: "Clicky".into(),
            description: "Crisp high-frequency click jacket snap.".into(),
            click_hz: 2600.0,
            body_hz: 320.0,
            decay_ms: 36.0,
            clickiness: 0.85,
        },
        SwitchProfile {
            id: "mx_brown".into(),
            name: "Cherry MX Brown".into(),
            feel: "Tactile".into(),
            description: "Gentle tactile bump with balanced housing resonance.".into(),
            click_hz: 1100.0,
            body_hz: 240.0,
            decay_ms: 40.0,
            clickiness: 0.38,
        },
        SwitchProfile {
            id: "mx_red".into(),
            name: "Cherry MX Red".into(),
            feel: "Linear".into(),
            description: "Smooth linear travel with clean bottom-out clack.".into(),
            click_hz: 820.0,
            body_hz: 210.0,
            decay_ms: 34.0,
            clickiness: 0.25,
        },
        SwitchProfile {
            id: "mx_black".into(),
            name: "Cherry MX Black".into(),
            feel: "Heavy Linear".into(),
            description: "Weighted linear switch with muted low resonance.".into(),
            click_hz: 640.0,
            body_hz: 185.0,
            decay_ms: 38.0,
            clickiness: 0.20,
        },
        SwitchProfile {
            id: "model_f".into(),
            name: "IBM Model F".into(),
            feel: "Buckling Spring".into(),
            description: "Iconic metallic ping and crisp spring actuation.".into(),
            click_hz: 3200.0,
            body_hz: 480.0,
            decay_ms: 62.0,
            clickiness: 0.95,
        },
        SwitchProfile {
            id: "macbook".into(),
            name: "MacBook Scissor".into(),
            feel: "Low Profile".into(),
            description: "Short-travel crisp aluminum chassis tap.".into(),
            click_hz: 1700.0,
            body_hz: 290.0,
            decay_ms: 24.0,
            clickiness: 0.42,
        },
    ]
}

/// Clean-room pure-Rust DSP mechanical keystroke synthesizer (zero external copyrighted audio needed).
struct KeystrokeSynth {
    sample_rate: u32,
    idx: usize,
    total_samples: usize,
    click_hz: f32,
    body_hz: f32,
    decay_samples: f32,
    clickiness: f32,
    volume: f32,
    rng_state: u32,
}

impl KeystrokeSynth {
    fn new(profile: &SwitchProfile, volume: f32, is_spacebar: bool) -> Self {
        let sample_rate = 44_100;
        let pitch_scale = if is_spacebar { 0.72 } else { 1.0 };
        let decay_samples = (profile.decay_ms / 1000.0) * sample_rate as f32;
        let total_samples = ((profile.decay_ms * 2.2) / 1000.0 * sample_rate as f32) as usize;
        Self {
            sample_rate,
            idx: 0,
            total_samples: total_samples.max(800),
            click_hz: profile.click_hz * pitch_scale,
            body_hz: profile.body_hz * pitch_scale,
            decay_samples,
            clickiness: profile.clickiness,
            volume: volume.clamp(0.0, 1.0),
            rng_state: 0x9E37_79B9 ^ (if is_spacebar { 0x55AA } else { 0x1337 }),
        }
    }

    fn next_noise(&mut self) -> f32 {
        // xorshift32
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

impl Iterator for KeystrokeSynth {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.idx >= self.total_samples {
            return None;
        }
        let t = self.idx as f32 / self.sample_rate as f32;
        let env_body = (-(self.idx as f32) / self.decay_samples).exp();
        let env_click = (-(self.idx as f32) / (self.decay_samples * 0.18)).exp();
        let body = (2.0 * PI * self.body_hz * t).sin() * env_body * 0.65;
        let click = (2.0 * PI * self.click_hz * t).sin() * env_click * self.clickiness * 0.55;
        let transient = self.next_noise() * env_click * (0.35 + self.clickiness * 0.4);
        self.idx += 1;
        Some(((body + click + transient) * self.volume).clamp(-0.95, 0.95))
    }
}

impl Source for KeystrokeSynth {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.total_samples.saturating_sub(self.idx))
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(
            self.total_samples as f32 / self.sample_rate as f32,
        ))
    }
}

/// Persistent low-latency audio thread so real-time typing never re-opens CoreAudio per keypress.
pub struct KeystrokeAudioPlayer {
    tx: std::sync::mpsc::Sender<(String, f32, bool)>,
}

impl Default for KeystrokeAudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl KeystrokeAudioPlayer {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<(String, f32, bool)>();
        std::thread::spawn(move || {
            let Ok((_stream, handle)) = OutputStream::try_default() else {
                return;
            };
            while let Ok((profile_id, volume, is_spacebar)) = rx.recv() {
                let profile = switch_profiles()
                    .into_iter()
                    .find(|p| p.id == profile_id)
                    .unwrap_or_else(|| switch_profiles().remove(0));
                if let Ok(sink) = Sink::try_new(&handle) {
                    sink.append(KeystrokeSynth::new(&profile, volume, is_spacebar));
                    sink.detach();
                }
            }
        });
        Self { tx }
    }

    pub fn play(&self, profile_id: &str, volume: f32, is_spacebar: bool) {
        let _ = self.tx.send((profile_id.to_string(), volume, is_spacebar));
    }
}

/// Plays a single synthesized keystroke preview in a detached thread (non-blocking).
pub fn play_keystroke_preview(profile_id: &str, volume: f32, is_spacebar: bool) {
    let profile = switch_profiles()
        .into_iter()
        .find(|p| p.id == profile_id)
        .unwrap_or_else(|| switch_profiles().remove(0));

    std::thread::spawn(move || {
        if let Ok((_stream, handle)) = OutputStream::try_default() {
            if let Ok(sink) = Sink::try_new(&handle) {
                sink.append(KeystrokeSynth::new(&profile, volume, is_spacebar));
                sink.sleep_until_end();
            }
        }
    });
}

struct ContinuousAmbient {
    kind: String,
    vol: f32,
    rng: u32,
    last_out: f32,
    stop_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Iterator for ContinuousAmbient {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.stop_flag.load(std::sync::atomic::Ordering::Relaxed) {
            return None;
        }
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        let white = (x as f32 / u32::MAX as f32) * 2.0 - 1.0;
        let sample = match self.kind.as_str() {
            "brown_noise" | "rain" => {
                self.last_out = (self.last_out + 0.03 * white) / 1.03;
                self.last_out * 3.2
            }
            "pink_noise" => {
                self.last_out = 0.85 * self.last_out + 0.15 * white;
                self.last_out * 1.8
            }
            _ => white * 0.35,
        };
        Some((sample * self.vol).clamp(-0.85, 0.85))
    }
}

impl Source for ContinuousAmbient {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        44_100
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Real continuous Start/Stop ambient focus sound controller.
pub struct FocusSoundController {
    active_kind: std::sync::Mutex<Option<String>>,
    stop_flag: std::sync::Mutex<Option<std::sync::Arc<std::sync::atomic::AtomicBool>>>,
}

impl Default for FocusSoundController {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusSoundController {
    pub fn new() -> Self {
        Self {
            active_kind: std::sync::Mutex::new(None),
            stop_flag: std::sync::Mutex::new(None),
        }
    }

    pub fn stop(&self) {
        if let Some(flag) = self.stop_flag.lock().unwrap().take() {
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        }
        *self.active_kind.lock().unwrap() = None;
    }

    pub fn start(&self, kind: &str, volume: f32) -> Option<String> {
        self.stop();
        if kind == "none" || kind.is_empty() {
            return None;
        }
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let thread_flag = std::sync::Arc::clone(&flag);
        let k = kind.to_string();
        *self.stop_flag.lock().unwrap() = Some(flag);
        *self.active_kind.lock().unwrap() = Some(k.clone());

        std::thread::spawn(move || {
            if let Ok((_stream, handle)) = OutputStream::try_default() {
                if let Ok(sink) = Sink::try_new(&handle) {
                    sink.append(ContinuousAmbient {
                        kind: k,
                        vol: volume.clamp(0.05, 0.8),
                        rng: 0xDEAD_BEEF,
                        last_out: 0.0,
                        stop_flag: thread_flag,
                    });
                    sink.sleep_until_end();
                }
            }
        });
        Some(kind.to_string())
    }

    pub fn current(&self) -> Option<String> {
        self.active_kind.lock().unwrap().clone()
    }
}

/// Plays a short preview of an ambient focus soundscape.
pub fn play_focus_sound_sample(kind: &str, volume: f32, duration_secs: f32) {
    let kind = kind.to_string();
    std::thread::spawn(move || {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stop_clone = std::sync::Arc::clone(&flag);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs_f32(duration_secs));
            stop_clone.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        if let Ok((_stream, handle)) = OutputStream::try_default() {
            if let Ok(sink) = Sink::try_new(&handle) {
                sink.append(ContinuousAmbient {
                    kind,
                    vol: volume.clamp(0.05, 0.8),
                    rng: 0xDEAD_BEEF,
                    last_out: 0.0,
                    stop_flag: flag,
                });
                sink.sleep_until_end();
            }
        }
    });
}
