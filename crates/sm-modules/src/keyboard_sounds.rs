use anyhow::{Context, Result};
use rodio::{buffer::SamplesBuffer, Decoder, OutputStream, Sink, Source};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

// Embedded MIT-licensed studio-recorded mechanical keyboard sound packs (tplai/kbsim via thock-soundpacks)
static PACK_NK_CREAM: &[u8] = include_bytes!("../assets/soundpacks/nk_cream.zip");
static PACK_HOLY_PANDA: &[u8] = include_bytes!("../assets/soundpacks/holy_panda.zip");
static PACK_ALPACA: &[u8] = include_bytes!("../assets/soundpacks/alpaca.zip");
static PACK_INK_BLACK: &[u8] = include_bytes!("../assets/soundpacks/ink_black.zip");
static PACK_TOPRE: &[u8] = include_bytes!("../assets/soundpacks/topre.zip");
static PACK_TEALIOS: &[u8] = include_bytes!("../assets/soundpacks/tealios.zip");
static PACK_BOX_NAVY: &[u8] = include_bytes!("../assets/soundpacks/box_navy.zip");
static PACK_MODEL_F: &[u8] = include_bytes!("../assets/soundpacks/model_f.zip");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Default,
    Space,
    Enter,
    Backspace,
    MouseClick,
}

impl KeyKind {
    pub fn from_macos_keycode(keycode: i64) -> Self {
        match keycode {
            -1 => Self::MouseClick,
            49 => Self::Space,
            36 | 76 => Self::Enter,
            51 | 117 => Self::Backspace,
            _ => Self::Default,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwitchProfile {
    pub id: String,
    pub name: String,
    pub feel: String,
    pub description: String,
    pub supports_key_up: bool,
    pub is_custom: bool,
}

pub fn switch_profiles() -> Vec<SwitchProfile> {
    vec![
        SwitchProfile {
            id: "nk_cream".into(),
            name: "NovelKeys Cream".into(),
            feel: "Creamy Linear".into(),
            description: "Studio-recorded POM linear switch with warm, creamy marbly bottom-out.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "holy_panda".into(),
            name: "Drop Holy Panda".into(),
            feel: "Thocky Tactile".into(),
            description: "Iconic rounded tactile bump with deep, resonant studio thock.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "alpaca".into(),
            name: "Durock Alpaca".into(),
            feel: "Smooth Linear".into(),
            description: "Buttery smooth JWK linear with clean low-mid housing acoustic.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "ink_black".into(),
            name: "Gateron Ink Black".into(),
            feel: "Deep Linear".into(),
            description: "Heavy darkened linear with muted, deep studio thock.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "topre".into(),
            name: "Topre (HHKB)".into(),
            feel: "Electro-Capacitive".into(),
            description: "Classic rubber-dome capacitive thock with soft cushioned return.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "tealios".into(),
            name: "Turquoise Tealios".into(),
            feel: "Crisp Linear".into(),
            description: "Bright, crisp high-clarity polycarbonate clack.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "box_navy".into(),
            name: "Kailh Box Navy".into(),
            feel: "Thick Clicky".into(),
            description: "Heavy click-bar switch with unmistakable crisp dual actuation.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "model_f".into(),
            name: "IBM Buckling Spring".into(),
            feel: "Buckling Spring".into(),
            description: "Authentic vintage metallic spring snap and resonance.".into(),
            supports_key_up: true,
            is_custom: false,
        },
        SwitchProfile {
            id: "custom".into(),
            name: "Custom Sound".into(),
            feel: "User Audio".into(),
            description: "Your own imported WAV, MP3, OGG, or FLAC key & spacebar audio files.".into(),
            supports_key_up: false,
            is_custom: true,
        },
    ]
}

#[derive(Clone)]
struct DecodedSample {
    channels: u16,
    sample_rate: u32,
    samples: Arc<Vec<f32>>,
}

#[derive(Default)]
struct DecodedPack {
    default_down: Vec<DecodedSample>,
    default_up: Vec<DecodedSample>,
    space_down: Vec<DecodedSample>,
    space_up: Vec<DecodedSample>,
    enter_down: Vec<DecodedSample>,
    enter_up: Vec<DecodedSample>,
    backspace_down: Vec<DecodedSample>,
    backspace_up: Vec<DecodedSample>,
}

#[derive(Deserialize)]
struct PackConfigJson {
    sounds: PackSoundsJson,
}

#[derive(Deserialize)]
struct PackSoundsJson {
    default: KeySoundSet,
    #[serde(default)]
    space: Option<KeySoundSet>,
    #[serde(default)]
    enter: Option<KeySoundSet>,
    #[serde(default)]
    backspace: Option<KeySoundSet>,
}

#[derive(Deserialize, Default)]
struct KeySoundSet {
    #[serde(default)]
    down: Vec<String>,
    #[serde(default)]
    up: Vec<String>,
}

fn decode_audio_bytes(bytes: Vec<u8>) -> Option<DecodedSample> {
    let decoder = Decoder::new(Cursor::new(bytes)).ok()?;
    let channels = decoder.channels();
    let sample_rate = decoder.sample_rate();
    let samples: Vec<f32> = decoder.convert_samples::<f32>().collect();
    if samples.is_empty() {
        return None;
    }
    Some(DecodedSample {
        channels,
        sample_rate,
        samples: Arc::new(samples),
    })
}

fn decode_zip_pack(zip_bytes: &'static [u8]) -> Option<DecodedPack> {
    let mut archive = zip::ZipArchive::new(Cursor::new(zip_bytes)).ok()?;
    let mut files: HashMap<String, Vec<u8>> = HashMap::new();
    for i in 0..archive.len() {
        if let Ok(mut f) = archive.by_index(i) {
            let name = f.name().to_string();
            let mut buf = Vec::with_capacity(f.size() as usize);
            if f.read_to_end(&mut buf).is_ok() {
                files.insert(name, buf);
            }
        }
    }
    let cfg_bytes = files.get("config.json")?;
    let cfg: PackConfigJson = serde_json::from_slice(cfg_bytes).ok()?;

    let mut decoded_files: HashMap<String, DecodedSample> = HashMap::new();
    let mut load_list = |names: &[String]| -> Vec<DecodedSample> {
        let mut out = Vec::new();
        for name in names {
            if let Some(s) = decoded_files.get(name) {
                out.push(s.clone());
            } else if let Some(raw) = files.get(name) {
                if let Some(s) = decode_audio_bytes(raw.clone()) {
                    decoded_files.insert(name.clone(), s.clone());
                    out.push(s);
                }
            }
        }
        out
    };

    let mut pack = DecodedPack {
        default_down: load_list(&cfg.sounds.default.down),
        default_up: load_list(&cfg.sounds.default.up),
        ..Default::default()
    };
    if let Some(sp) = &cfg.sounds.space {
        pack.space_down = load_list(&sp.down);
        pack.space_up = load_list(&sp.up);
    }
    if let Some(en) = &cfg.sounds.enter {
        pack.enter_down = load_list(&en.down);
        pack.enter_up = load_list(&en.up);
    }
    if let Some(bs) = &cfg.sounds.backspace {
        pack.backspace_down = load_list(&bs.down);
        pack.backspace_up = load_list(&bs.up);
    }
    Some(pack)
}

fn builtin_zip_for(profile_id: &str) -> &'static [u8] {
    match profile_id {
        "nk_cream" => PACK_NK_CREAM,
        "holy_panda" => PACK_HOLY_PANDA,
        "alpaca" | "mx_red" => PACK_ALPACA,
        "ink_black" | "mx_black" => PACK_INK_BLACK,
        "topre" => PACK_TOPRE,
        "tealios" | "mx_brown" | "macbook" => PACK_TEALIOS,
        "box_navy" | "mx_blue" => PACK_BOX_NAVY,
        "model_f" => PACK_MODEL_F,
        _ => PACK_NK_CREAM,
    }
}

pub fn custom_sounds_dir() -> PathBuf {
    let base = dirs::data_local_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("superiormac").join("custom_sounds")
}

/// Validates and copies a user-supplied WAV/MP3/OGG/FLAC audio file into SuperiorMac's custom sounds folder.
pub fn import_custom_sound(src: &Path, is_spacebar: bool) -> Result<String> {
    let raw = fs::read(src).with_context(|| format!("Failed to read {}", src.display()))?;
    // Validate decodability before saving
    let decoded = decode_audio_bytes(raw.clone())
        .context("Unsupported or corrupted audio file. Please choose a valid WAV, MP3, OGG, or FLAC file.")?;
    if decoded.samples.len() > (decoded.sample_rate as usize * decoded.channels as usize * 8) {
        anyhow::bail!("Custom keystroke sound must be shorter than 8 seconds");
    }

    let dir = custom_sounds_dir();
    fs::create_dir_all(&dir)?;
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("wav")
        .to_ascii_lowercase();
    let filename = if is_spacebar {
        format!("custom_spacebar.{}", ext)
    } else {
        format!("custom_key.{}", ext)
    };
    let dest = dir.join(filename);
    fs::write(&dest, raw)?;
    // Clear cached custom samples so the newly imported audio plays immediately
    global_player().invalidate_custom_cache();
    Ok(dest.to_string_lossy().to_string())
}

struct PlayRequest {
    profile_id: String,
    volume: f32,
    kind: KeyKind,
    is_key_up: bool,
    custom_key_path: Option<String>,
    custom_space_path: Option<String>,
}

/// Persistent single-CoreAudio-stream low-latency player shared by BOTH live CGEventTap & UI previews.
pub struct KeystrokeAudioPlayer {
    tx: std::sync::mpsc::Sender<PlayRequest>,
    custom_cache: Arc<Mutex<HashMap<String, DecodedSample>>>,
}

static GLOBAL_PLAYER: OnceLock<KeystrokeAudioPlayer> = OnceLock::new();

pub fn global_player() -> &'static KeystrokeAudioPlayer {
    GLOBAL_PLAYER.get_or_init(KeystrokeAudioPlayer::new)
}

impl Default for KeystrokeAudioPlayer {
    fn default() -> Self {
        Self::new()
    }
}

impl KeystrokeAudioPlayer {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel::<PlayRequest>();
        let custom_cache: Arc<Mutex<HashMap<String, DecodedSample>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let custom_cache_worker = Arc::clone(&custom_cache);

        std::thread::spawn(move || {
            let Ok((_stream, handle)) = OutputStream::try_default() else {
                return;
            };
            let mut pack_cache: HashMap<String, DecodedPack> = HashMap::new();
            let counter = AtomicUsize::new(0);

            while let Ok(req) = rx.recv() {
                let sample_opt = if req.profile_id == "custom" {
                    let chosen_path = if req.kind == KeyKind::Space {
                        req.custom_space_path
                            .as_deref()
                            .or(req.custom_key_path.as_deref())
                    } else {
                        req.custom_key_path.as_deref()
                    };
                    if req.is_key_up {
                        None
                    } else if let Some(path_str) = chosen_path {
                        let mut guard = custom_cache_worker.lock().unwrap();
                        if let Some(s) = guard.get(path_str) {
                            Some(s.clone())
                        } else if let Ok(bytes) = fs::read(path_str) {
                            if let Some(s) = decode_audio_bytes(bytes) {
                                guard.insert(path_str.to_string(), s.clone());
                                Some(s)
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        // Fall back to NovelKeys Cream if custom selected before uploading a file
                        let pack = pack_cache
                            .entry("nk_cream".to_string())
                            .or_insert_with(|| decode_zip_pack(PACK_NK_CREAM).unwrap_or_default());
                        pick_from_pack(pack, req.kind, false, &counter)
                    }
                } else {
                    let key = req.profile_id.clone();
                    let pack = pack_cache.entry(key).or_insert_with(|| {
                        decode_zip_pack(builtin_zip_for(&req.profile_id)).unwrap_or_default()
                    });
                    pick_from_pack(pack, req.kind, req.is_key_up, &counter)
                };

                if let Some(sample) = sample_opt {
                    if let Ok(sink) = Sink::try_new(&handle) {
                        // Subtle organic pitch/gain micro-variation (±1.8%) so consecutive keys feel alive
                        let n = counter.fetch_add(1, Ordering::Relaxed);
                        let jitter = 0.985 + ((n % 7) as f32 * 0.005);
                        let up_scale = if req.kind == KeyKind::MouseClick {
                            0.52
                        } else if req.is_key_up {
                            0.62
                        } else {
                            1.0
                        };
                        let speed = if req.kind == KeyKind::MouseClick {
                            1.32
                        } else {
                            0.985 + ((n % 5) as f32 * 0.007)
                        };
                        let gain = (req.volume.clamp(0.0, 1.0) * up_scale * jitter).clamp(0.0, 1.2);
                        let buf = SamplesBuffer::new(
                            sample.channels,
                            sample.sample_rate,
                            (*sample.samples).clone(),
                        );
                        sink.set_volume(gain);
                        sink.set_speed(speed);
                        sink.append(buf);
                        sink.detach();
                    }
                }
            }
        });

        Self { tx, custom_cache }
    }

    pub fn invalidate_custom_cache(&self) {
        self.custom_cache.lock().unwrap().clear();
    }

    pub fn play_key(
        &self,
        profile_id: &str,
        volume: f32,
        kind: KeyKind,
        is_key_up: bool,
        custom_key_path: Option<String>,
        custom_space_path: Option<String>,
    ) {
        let _ = self.tx.send(PlayRequest {
            profile_id: profile_id.to_string(),
            volume,
            kind,
            is_key_up,
            custom_key_path,
            custom_space_path,
        });
    }
}

fn pick_from_pack(
    pack: &DecodedPack,
    kind: KeyKind,
    is_key_up: bool,
    counter: &AtomicUsize,
) -> Option<DecodedSample> {
    let list: &[DecodedSample] = match (kind, is_key_up) {
        (KeyKind::Space, false) if !pack.space_down.is_empty() => &pack.space_down,
        (KeyKind::Space, true) if !pack.space_up.is_empty() => &pack.space_up,
        (KeyKind::Enter, false) if !pack.enter_down.is_empty() => &pack.enter_down,
        (KeyKind::Enter, true) if !pack.enter_up.is_empty() => &pack.enter_up,
        (KeyKind::Backspace, false) if !pack.backspace_down.is_empty() => &pack.backspace_down,
        (KeyKind::Backspace, true) if !pack.backspace_up.is_empty() => &pack.backspace_up,
        (_, true) if !pack.default_up.is_empty() => &pack.default_up,
        (_, false) => &pack.default_down,
        (_, true) => return None,
    };
    if list.is_empty() {
        return None;
    }
    let idx = counter.fetch_add(1, Ordering::Relaxed) % list.len();
    Some(list[idx].clone())
}

/// Plays a real zero-latency studio keystroke preview (down + optional subtle up release 75ms later).
pub fn play_keystroke_preview(
    profile_id: &str,
    volume: f32,
    is_spacebar: bool,
    custom_key_path: Option<String>,
    custom_space_path: Option<String>,
) {
    let kind = if is_spacebar {
        KeyKind::Space
    } else {
        KeyKind::Default
    };
    global_player().play_key(
        profile_id,
        volume,
        kind,
        false,
        custom_key_path.clone(),
        custom_space_path.clone(),
    );
    if profile_id != "custom" {
        let prof = profile_id.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(75));
            global_player().play_key(&prof, volume, kind, true, custom_key_path, custom_space_path);
        });
    }
}

/// Stereo Voss-McCartney Pink Noise + Warm Brown Noise + Rain + Fireplace continuous focus audio.
struct StereoAmbient {
    kind: String,
    vol: f32,
    rng_l: u32,
    rng_r: u32,
    pink_l: [f32; 7],
    pink_r: [f32; 7],
    brown_l: f32,
    brown_r: f32,
    drop_env_l: f32,
    drop_env_r: f32,
    drop_phase: f32,
    drop_freq: f32,
    frame: u64,
    emit_right: bool,
    cached_r: f32,
    fade_in: f32,
    stop_flag: Arc<AtomicBool>,
}

impl StereoAmbient {
    fn new(kind: String, vol: f32, stop_flag: Arc<AtomicBool>) -> Self {
        Self {
            kind,
            vol: vol.clamp(0.02, 0.85),
            rng_l: 0xDEAD_BEEF,
            rng_r: 0xCAFE_BABE,
            pink_l: [0.0; 7],
            pink_r: [0.0; 7],
            brown_l: 0.0,
            brown_r: 0.0,
            drop_env_l: 0.0,
            drop_env_r: 0.0,
            drop_phase: 0.0,
            drop_freq: 950.0,
            frame: 0,
            emit_right: false,
            cached_r: 0.0,
            fade_in: 0.0,
            stop_flag,
        }
    }

    #[inline]
    fn white(state: &mut u32) -> f32 {
        let mut x = *state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *state = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    #[inline]
    fn voss_pink(b: &mut [f32; 7], w: f32) -> f32 {
        b[0] = 0.99886 * b[0] + w * 0.0555179;
        b[1] = 0.99332 * b[1] + w * 0.0750759;
        b[2] = 0.96900 * b[2] + w * 0.153_852;
        b[3] = 0.86650 * b[3] + w * 0.3104856;
        b[4] = 0.55000 * b[4] + w * 0.5329522;
        b[5] = -0.7616 * b[5] - w * 0.0168980;
        let out = b[0] + b[1] + b[2] + b[3] + b[4] + b[5] + b[6] + w * 0.5362;
        b[6] = w * 0.115926;
        out * 0.09
    }
}

impl Iterator for StereoAmbient {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.stop_flag.load(Ordering::Relaxed) {
            return None;
        }
        if self.emit_right {
            self.emit_right = false;
            return Some(self.cached_r);
        }

        let wl = Self::white(&mut self.rng_l);
        let wr = Self::white(&mut self.rng_r);
        self.frame = self.frame.wrapping_add(1);
        self.fade_in = (self.fade_in + 0.00015).min(1.0);

        let (l, r) = match self.kind.as_str() {
            "brown_noise" => {
                self.brown_l = (self.brown_l + 0.022 * wl) / 1.022;
                self.brown_r = (self.brown_r + 0.022 * wr) / 1.022;
                (self.brown_l * 2.8, self.brown_r * 2.8)
            }
            "pink_noise" => {
                let pl = Self::voss_pink(&mut self.pink_l, wl);
                let pr = Self::voss_pink(&mut self.pink_r, wr);
                (pl * 0.72, pr * 0.72)
            }
            "rain" => {
                let pl = Self::voss_pink(&mut self.pink_l, wl) * 0.52;
                let pr = Self::voss_pink(&mut self.pink_r, wr) * 0.52;
                // Subtle organic raindrop resonances scattered across stereo field
                if (self.rng_l & 0x3FFF) == 1 {
                    self.drop_env_l = 0.28;
                    self.drop_freq = 780.0 + ((self.rng_r & 0x3FF) as f32 * 0.9);
                }
                if (self.rng_r & 0x3FFF) == 1 {
                    self.drop_env_r = 0.25;
                }
                self.drop_phase += std::f32::consts::TAU * self.drop_freq / 44_100.0;
                let ping = self.drop_phase.sin();
                self.drop_env_l *= 0.993;
                self.drop_env_r *= 0.993;
                (pl + ping * self.drop_env_l, pr + ping * self.drop_env_r)
            }
            "fireplace" => {
                self.brown_l = (self.brown_l + 0.018 * wl) / 1.018;
                self.brown_r = (self.brown_r + 0.018 * wr) / 1.018;
                let crackle_l = if (self.rng_l & 0x1FFF) == 7 { wl * 0.65 } else { 0.0 };
                let crackle_r = if (self.rng_r & 0x1FFF) == 7 { wr * 0.65 } else { 0.0 };
                (self.brown_l * 2.4 + crackle_l, self.brown_r * 2.4 + crackle_r)
            }
            _ => (wl * 0.25, wr * 0.25),
        };

        let scale = self.vol * self.fade_in;
        self.cached_r = (r * scale).clamp(-0.85, 0.85);
        self.emit_right = true;
        Some((l * scale).clamp(-0.85, 0.85))
    }
}

impl Source for StereoAmbient {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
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
    active_kind: Mutex<Option<String>>,
    stop_flag: Mutex<Option<Arc<AtomicBool>>>,
}

impl Default for FocusSoundController {
    fn default() -> Self {
        Self::new()
    }
}

impl FocusSoundController {
    pub fn new() -> Self {
        Self {
            active_kind: Mutex::new(None),
            stop_flag: Mutex::new(None),
        }
    }

    pub fn stop(&self) {
        if let Some(flag) = self.stop_flag.lock().unwrap().take() {
            flag.store(true, Ordering::Relaxed);
        }
        *self.active_kind.lock().unwrap() = None;
    }

    pub fn start(&self, kind: &str, volume: f32) -> Option<String> {
        self.stop();
        if kind == "none" || kind.is_empty() {
            return None;
        }
        let flag = Arc::new(AtomicBool::new(false));
        let thread_flag = Arc::clone(&flag);
        let k = kind.to_string();
        *self.stop_flag.lock().unwrap() = Some(flag);
        *self.active_kind.lock().unwrap() = Some(k.clone());

        std::thread::spawn(move || {
            if let Ok((_stream, handle)) = OutputStream::try_default() {
                if let Ok(sink) = Sink::try_new(&handle) {
                    sink.append(StereoAmbient::new(k, volume, thread_flag));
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
        let flag = Arc::new(AtomicBool::new(false));
        let stop_clone = Arc::clone(&flag);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs_f32(duration_secs));
            stop_clone.store(true, Ordering::Relaxed);
        });
        if let Ok((_stream, handle)) = OutputStream::try_default() {
            if let Ok(sink) = Sink::try_new(&handle) {
                sink.append(StereoAmbient::new(kind, volume, flag));
                sink.sleep_until_end();
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_builtin_soundpacks_decode_cleanly() {
        for p in switch_profiles() {
            if p.is_custom {
                continue;
            }
            let pack = decode_zip_pack(builtin_zip_for(&p.id))
                .unwrap_or_else(|| panic!("pack {} failed to decode", p.id));
            assert!(
                !pack.default_down.is_empty(),
                "pack {} has no default_down samples",
                p.id
            );
        }
    }
}
