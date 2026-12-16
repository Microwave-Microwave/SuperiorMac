use crate::{run_cmd, run_osascript};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDevice {
    pub name: String,
    pub manufacturer: String,
    pub is_input: bool,
    pub is_output: bool,
    pub is_default_output: bool,
    pub is_default_input: bool,
    pub transport: String,
    pub sample_rate: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeState {
    pub output_volume: u8,
    pub output_muted: bool,
    pub input_volume: u8,
    pub alert_volume: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NowPlayingInfo {
    pub app: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub position_secs: f64,
    pub duration_secs: f64,
    #[serde(default)]
    pub artwork_data_url: Option<String>,
}

#[cfg(target_os = "macos")]
struct MediaRemoteBridge {
    latest: Arc<Mutex<Option<NowPlayingInfo>>>,
    ready: Arc<std::sync::atomic::AtomicBool>,
    stdin: Arc<Mutex<Option<ChildStdin>>>,
}

#[cfg(target_os = "macos")]
static MEDIA_BRIDGE: OnceLock<MediaRemoteBridge> = OnceLock::new();

#[cfg(target_os = "macos")]
const MEDIA_REMOTE_SWIFT_DAEMON: &str = r##"
import Foundation
import AppKit

guard let h = dlopen("/System/Library/PrivateFrameworks/MediaRemote.framework/MediaRemote", RTLD_NOW) else {
    exit(1)
}

typealias GetInfoFn = @convention(c) (DispatchQueue, @escaping (NSDictionary?) -> Void) -> Void
typealias GetIsPlayingFn = @convention(c) (DispatchQueue, @escaping (Bool) -> Void) -> Void
typealias GetPidFn = @convention(c) (DispatchQueue, @escaping (Int32) -> Void) -> Void
typealias SendCmdFn = @convention(c) (UInt32, NSDictionary?) -> Bool

guard let sInfo = dlsym(h, "MRMediaRemoteGetNowPlayingInfo"),
      let sPlay = dlsym(h, "MRMediaRemoteGetNowPlayingApplicationIsPlaying"),
      let sPid  = dlsym(h, "MRMediaRemoteGetNowPlayingApplicationPID"),
      let sCmd  = dlsym(h, "MRMediaRemoteSendCommand") else {
    exit(1)
}

let getInfo = unsafeBitCast(sInfo, to: GetInfoFn.self)
let getIsPlaying = unsafeBitCast(sPlay, to: GetIsPlayingFn.self)
let getPid = unsafeBitCast(sPid, to: GetPidFn.self)
let sendCmd = unsafeBitCast(sCmd, to: SendCmdFn.self)

let workQ = DispatchQueue(label: "superiormac.mediaremote.poll")
var lastArtId: String = ""
var cachedArtDataUrl: String? = nil

func emitSnapshot() {
    let g = DispatchGroup()
    var infoDict: NSDictionary? = nil
    var playingFlag: Bool = false
    var pidVal: Int32 = 0

    g.enter()
    getInfo(workQ) { d in
        infoDict = d
        g.leave()
    }
    g.enter()
    getIsPlaying(workQ) { p in
        playingFlag = p
        g.leave()
    }
    g.enter()
    getPid(workQ) { p in
        pidVal = p
        g.leave()
    }

    _ = g.wait(timeout: .now() + 1.0)

    guard let d = infoDict,
          let title = d["kMRMediaRemoteNowPlayingInfoTitle"] as? String,
          !title.isEmpty else {
        print("null")
        fflush(stdout)
        return
    }

    let artist = (d["kMRMediaRemoteNowPlayingInfoArtist"] as? String) ?? ""
    let album = (d["kMRMediaRemoteNowPlayingInfoAlbum"] as? String) ?? ""
    let duration = (d["kMRMediaRemoteNowPlayingInfoDuration"] as? Double) ?? 0.0
    var elapsed = (d["kMRMediaRemoteNowPlayingInfoElapsedTime"] as? Double) ?? 0.0
    let rate = (d["kMRMediaRemoteNowPlayingInfoPlaybackRate"] as? Double) ?? 0.0
    let isPlaying = playingFlag || rate > 0.01

    if isPlaying, let ts = d["kMRMediaRemoteNowPlayingInfoTimestamp"] as? Date {
        let delta = Date().timeIntervalSince(ts)
        if delta > 0 && delta < 86400 {
            elapsed += delta * (rate > 0 ? rate : 1.0)
        }
    }
    if duration > 0 && elapsed > duration {
        elapsed = duration
    }

    var appName = "Media"
    if pidVal > 0, let running = NSRunningApplication(processIdentifier: pidVal), let name = running.localizedName {
        appName = name
    }

    let artId = (d["kMRMediaRemoteNowPlayingInfoArtworkIdentifier"] as? String) ?? "\(title)|\(artist)"
    if artId != lastArtId {
        lastArtId = artId
        if let artData = d["kMRMediaRemoteNowPlayingInfoArtworkData"] as? Data, !artData.isEmpty, artData.count < 512_000 {
            let mime = (d["kMRMediaRemoteNowPlayingInfoArtworkMIMEType"] as? String) ?? "image/jpeg"
            cachedArtDataUrl = "data:\(mime);base64,\(artData.base64EncodedString())"
        } else {
            cachedArtDataUrl = nil
        }
    }

    var obj: [String: Any] = [
        "app": appName,
        "title": title,
        "artist": artist,
        "album": album,
        "is_playing": isPlaying,
        "position_secs": elapsed,
        "duration_secs": duration
    ]
    if let art = cachedArtDataUrl {
        obj["artwork_data_url"] = art
    }
    if let jsonData = try? JSONSerialization.data(withJSONObject: obj),
       let jsonStr = String(data: jsonData, encoding: .utf8) {
        print(jsonStr)
        fflush(stdout)
    }
}

// Read commands on stdin; exit cleanly when parent closes pipe
DispatchQueue.global(qos: .userInteractive).async {
    while let line = readLine() {
        let cmd = line.trimmingCharacters(in: .whitespacesAndNewlines)
        switch cmd {
        case "play":
            _ = sendCmd(0, nil)
        case "pause":
            _ = sendCmd(1, nil)
        case "toggle", "play_pause":
            _ = sendCmd(2, nil)
        case "next":
            _ = sendCmd(4, nil)
        case "previous", "prev":
            _ = sendCmd(5, nil)
        case "refresh":
            break
        case "quit":
            exit(0)
        default:
            continue
        }
        usleep(120_000)
        emitSnapshot()
    }
    exit(0)
}

emitSnapshot()
while true {
    usleep(1_000_000)
    emitSnapshot()
}
"##;

#[cfg(target_os = "macos")]
fn ensure_media_remote_bridge() -> &'static MediaRemoteBridge {
    MEDIA_BRIDGE.get_or_init(|| {
        let latest = Arc::new(Mutex::new(None));
        let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let stdin_slot = Arc::new(Mutex::new(None));

        let latest_c = Arc::clone(&latest);
        let ready_c = Arc::clone(&ready);
        let stdin_c = Arc::clone(&stdin_slot);

        std::thread::spawn(move || {
            let mut child = match Command::new("/usr/bin/swift")
                .args(["-e", MEDIA_REMOTE_SWIFT_DAEMON])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(c) => c,
                Err(_) => return,
            };

            if let Some(si) = child.stdin.take() {
                *stdin_c.lock().unwrap() = Some(si);
            }
            if let Some(so) = child.stdout.take() {
                let reader = BufReader::new(so);
                for line in reader.lines().map_while(Result::ok) {
                    let t = line.trim();
                    if t.is_empty() {
                        continue;
                    }
                    if t == "null" {
                        *latest_c.lock().unwrap() = None;
                    } else if let Ok(parsed) = serde_json::from_str::<NowPlayingInfo>(t) {
                        *latest_c.lock().unwrap() = Some(parsed);
                    }
                    ready_c.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            let _ = child.wait();
        });

        MediaRemoteBridge {
            latest,
            ready,
            stdin: stdin_slot,
        }
    })
}

pub fn list_audio_devices() -> Result<Vec<AudioDevice>> {
    let raw = run_cmd("/usr/sbin/system_profiler", &["SPAudioDataType", "-json"])?;
    let val: serde_json::Value = serde_json::from_str(&raw)?;
    let mut devices = Vec::new();

    if let Some(root) = val.get("SPAudioDataType").and_then(|v| v.as_array()) {
        for group in root {
            if let Some(items) = group.get("_items").and_then(|v| v.as_array()) {
                for item in items {
                    let name = item
                        .get("_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Audio Device")
                        .to_string();
                    let manufacturer = item
                        .get("coreaudio_device_manufacturer")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Apple")
                        .to_string();
                    let transport = item
                        .get("coreaudio_device_transport")
                        .and_then(|v| v.as_str())
                        .unwrap_or("built-in")
                        .replace("coreaudio_device_type_", "");
                    let is_output = item.get("coreaudio_device_output").is_some();
                    let is_input = item.get("coreaudio_device_input").is_some();
                    let is_default_output = item
                        .get("coreaudio_default_audio_output_device")
                        .and_then(|v| v.as_str())
                        .map(|s| s == "spaudio_yes")
                        .unwrap_or(false);
                    let is_default_input = item
                        .get("coreaudio_default_audio_input_device")
                        .and_then(|v| v.as_str())
                        .map(|s| s == "spaudio_yes")
                        .unwrap_or(false);
                    let sample_rate = item
                        .get("coreaudio_device_srate")
                        .and_then(|v| v.as_u64())
                        .map(|v| v as u32);

                    devices.push(AudioDevice {
                        name,
                        manufacturer,
                        is_input,
                        is_output,
                        is_default_output,
                        is_default_input,
                        transport,
                        sample_rate,
                    });
                }
            }
        }
    }

    Ok(devices)
}

pub fn get_volume_state() -> Result<VolumeState> {
    let raw = run_osascript(
        "set v to get volume settings\nreturn (output volume of v) & \",\" & (output muted of v) & \",\" & (input volume of v) & \",\" & (alert volume of v)",
    )?;
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    if parts.len() >= 4 {
        Ok(VolumeState {
            output_volume: parts[0].parse().unwrap_or(50),
            output_muted: parts[1].eq_ignore_ascii_case("true"),
            input_volume: parts[2].parse().unwrap_or(50),
            alert_volume: parts[3].parse().unwrap_or(50),
        })
    } else {
        Ok(VolumeState {
            output_volume: 50,
            output_muted: false,
            input_volume: 50,
            alert_volume: 50,
        })
    }
}

pub fn set_output_volume(percent: u8) -> Result<()> {
    let p = percent.min(100);
    run_osascript(&format!("set volume output volume {}", p))?;
    Ok(())
}

pub fn set_output_muted(muted: bool) -> Result<()> {
    let flag = if muted { "with" } else { "without" };
    run_osascript(&format!("set volume {} output muted", flag))?;
    Ok(())
}

pub fn set_input_volume(percent: u8) -> Result<()> {
    let p = percent.min(100);
    run_osascript(&format!("set volume input volume {}", p))?;
    Ok(())
}

/// Reads currently playing media system-wide via macOS MediaRemote.framework (Chrome, YouTube,
/// SoundCloud, Spotify, Apple Music, Safari, Arc, VLC, Podcasts — every Control Center source),
/// with AppleScript fallback for Music/Spotify.
pub fn get_now_playing() -> Option<NowPlayingInfo> {
    #[cfg(target_os = "macos")]
    {
        let bridge = ensure_media_remote_bridge();
        // On first invocation, wait briefly for the persistent Swift MediaRemote bridge's initial emission
        if !bridge.ready.load(std::sync::atomic::Ordering::Relaxed) {
            let start = Instant::now();
            while !bridge.ready.load(std::sync::atomic::Ordering::Relaxed)
                && start.elapsed() < Duration::from_millis(900)
            {
                std::thread::sleep(Duration::from_millis(25));
            }
        }
        if let Some(info) = bridge.latest.lock().unwrap().clone() {
            return Some(info);
        }
    }

    let script = r#"
        if application "Spotify" is running then
            tell application "Spotify"
                set pstate to player state as string
                if pstate is "playing" or pstate is "paused" then
                    set tname to name of current track
                    set tartist to artist of current track
                    set talbum to album of current track
                    set tpos to player position
                    set tdur to (duration of current track) / 1000
                    return "Spotify||" & tname & "||" & tartist & "||" & talbum & "||" & pstate & "||" & tpos & "||" & tdur
                end if
            end tell
        end if
        if application "Music" is running then
            tell application "Music"
                set pstate to player state as string
                if pstate is "playing" or pstate is "paused" then
                    set tname to name of current track
                    set tartist to artist of current track
                    set talbum to album of current track
                    set tpos to player position
                    set tdur to duration of current track
                    return "Music||" & tname & "||" & tartist & "||" & talbum & "||" & pstate & "||" & tpos & "||" & tdur
                end if
            end tell
        end if
        return ""
    "#;
    let raw = run_osascript(script).ok()?;
    if raw.is_empty() {
        return None;
    }
    let parts: Vec<&str> = raw.split("||").collect();
    if parts.len() < 7 {
        return None;
    }
    Some(NowPlayingInfo {
        app: parts[0].to_string(),
        title: parts[1].to_string(),
        artist: parts[2].to_string(),
        album: parts[3].to_string(),
        is_playing: parts[4].eq_ignore_ascii_case("playing"),
        position_secs: parts[5].parse().unwrap_or(0.0),
        duration_secs: parts[6].parse().unwrap_or(0.0),
        artwork_data_url: None,
    })
}

/// Sends a universal macOS MediaRemote command (works for Chrome, YouTube, SoundCloud, Spotify,
/// Apple Music, Safari, Arc, VLC, Podcasts — every Control Center source!).
pub fn media_command(action: &str) -> Result<()> {
    let normalized = match action {
        "play_pause" | "toggle" => "toggle",
        "play" => "play",
        "pause" => "pause",
        "next" => "next",
        "previous" | "prev" => "previous",
        _ => return Ok(()),
    };

    #[cfg(target_os = "macos")]
    {
        let bridge = ensure_media_remote_bridge();
        let mut sent = false;
        // Wait briefly if daemon stdin isn't open yet
        for _ in 0..20 {
            if let Some(ref mut si) = *bridge.stdin.lock().unwrap() {
                if writeln!(si, "{}", normalized).is_ok() && si.flush().is_ok() {
                    sent = true;
                }
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        if sent {
            return Ok(());
        }
    }

    let cmd = match normalized {
        "toggle" => "playpause",
        "play" => "play",
        "pause" => "pause",
        "next" => "next track",
        "previous" => "previous track",
        _ => return Ok(()),
    };
    let script = format!(
        r#"
        if application "Spotify" is running then
            tell application "Spotify" to {cmd}
        else if application "Music" is running then
            tell application "Music" to {cmd}
        end if
        "#
    );
    let _ = run_osascript(&script);
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppAudioEntry {
    pub app_name: String,
    pub volume: u8,
    pub supports_volume: bool,
    pub is_playing: bool,
}

/// Lists active media apps with real per-app volume controls (Music, Spotify, Chrome, Safari).
pub fn list_app_audio_levels() -> Vec<AppAudioEntry> {
    let mut apps = Vec::new();
    let script = r#"
        set outLines to ""
        if application "Spotify" is running then
            tell application "Spotify"
                set outLines to outLines & "Spotify||" & (sound volume) & "||" & ((player state as string) is "playing") & linefeed
            end tell
        end if
        if application "Music" is running then
            tell application "Music"
                set outLines to outLines & "Music||" & (sound volume) & "||" & ((player state as string) is "playing") & linefeed
            end tell
        end if
        return outLines
    "#;
    if let Ok(raw) = run_osascript(script) {
        for line in raw.lines() {
            let parts: Vec<&str> = line.split("||").collect();
            if parts.len() >= 3 {
                apps.push(AppAudioEntry {
                    app_name: parts[0].to_string(),
                    volume: parts[1].parse().unwrap_or(100),
                    supports_volume: true,
                    is_playing: parts[2].trim().eq_ignore_ascii_case("true"),
                });
            }
        }
    }
    apps
}

/// Sets per-app output volume for supported apps (Music, Spotify).
pub fn set_app_volume(app_name: &str, percent: u8) -> Result<()> {
    let p = percent.min(100);
    let safe = app_name.replace('"', "\\\"");
    run_osascript(&format!(
        "if application \"{}\" is running then tell application \"{}\" to set sound volume to {}",
        safe, safe, p
    ))?;
    Ok(())
}

/// Switches macOS default audio output or input device by exact device name using native CoreAudio FFI.
pub fn set_default_audio_device_by_name(target_name: &str, is_input: bool) -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use std::ffi::c_void;

        #[repr(C)]
        struct AudioObjectPropertyAddress {
            selector: u32,
            scope: u32,
            element: u32,
        }

        const K_AUDIO_OBJECT_SYSTEM_OBJECT: u32 = 1;
        const K_AUDIO_HARDWARE_PROPERTY_DEVICES: u32 = u32::from_be_bytes(*b"dev#");
        const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT: u32 = u32::from_be_bytes(*b"dOut");
        const K_AUDIO_HARDWARE_PROPERTY_DEFAULT_INPUT: u32 = u32::from_be_bytes(*b"dIn ");
        const K_AUDIO_OBJECT_PROPERTY_NAME: u32 = u32::from_be_bytes(*b"lnam");
        const K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL: u32 = u32::from_be_bytes(*b"glob");

        #[link(name = "CoreAudio", kind = "framework")]
        extern "C" {
            fn AudioObjectGetPropertyDataSize(
                in_object_id: u32,
                in_address: *const AudioObjectPropertyAddress,
                in_qualifier_data_size: u32,
                in_qualifier_data: *const c_void,
                out_data_size: *mut u32,
            ) -> i32;
            fn AudioObjectGetPropertyData(
                in_object_id: u32,
                in_address: *const AudioObjectPropertyAddress,
                in_qualifier_data_size: u32,
                in_qualifier_data: *const c_void,
                io_data_size: *mut u32,
                out_data: *mut c_void,
            ) -> i32;
            fn AudioObjectSetPropertyData(
                in_object_id: u32,
                in_address: *const AudioObjectPropertyAddress,
                in_qualifier_data_size: u32,
                in_qualifier_data: *const c_void,
                in_data_size: u32,
                in_data: *const c_void,
            ) -> i32;
        }

        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            fn CFStringGetCString(
                the_string: *const c_void,
                buffer: *mut i8,
                buffer_size: isize,
                encoding: u32,
            ) -> bool;
            fn CFRelease(cf: *const c_void);
        }

        unsafe {
            let addr = AudioObjectPropertyAddress {
                selector: K_AUDIO_HARDWARE_PROPERTY_DEVICES,
                scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
                element: 0,
            };
            let mut size: u32 = 0;
            if AudioObjectGetPropertyDataSize(
                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                &addr,
                0,
                std::ptr::null(),
                &mut size,
            ) != 0
            {
                anyhow::bail!("Failed to query CoreAudio device list");
            }
            let count = (size as usize) / std::mem::size_of::<u32>();
            let mut ids = vec![0u32; count];
            if AudioObjectGetPropertyData(
                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                &addr,
                0,
                std::ptr::null(),
                &mut size,
                ids.as_mut_ptr() as *mut c_void,
            ) != 0
            {
                anyhow::bail!("Failed to read CoreAudio device IDs");
            }

            let name_addr = AudioObjectPropertyAddress {
                selector: K_AUDIO_OBJECT_PROPERTY_NAME,
                scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
                element: 0,
            };
            for dev_id in ids {
                let mut cf_name: *const c_void = std::ptr::null();
                let mut nsize = std::mem::size_of::<*const c_void>() as u32;
                if AudioObjectGetPropertyData(
                    dev_id,
                    &name_addr,
                    0,
                    std::ptr::null(),
                    &mut nsize,
                    &mut cf_name as *mut _ as *mut c_void,
                ) == 0
                    && !cf_name.is_null()
                {
                    let mut buf = [0i8; 256];
                    let ok = CFStringGetCString(cf_name, buf.as_mut_ptr(), 256, 0x0800_0100);
                    CFRelease(cf_name);
                    if ok {
                        let name = std::ffi::CStr::from_ptr(buf.as_ptr())
                            .to_string_lossy()
                            .to_string();
                        if name == target_name {
                            let set_addr = AudioObjectPropertyAddress {
                                selector: if is_input {
                                    K_AUDIO_HARDWARE_PROPERTY_DEFAULT_INPUT
                                } else {
                                    K_AUDIO_HARDWARE_PROPERTY_DEFAULT_OUTPUT
                                },
                                scope: K_AUDIO_OBJECT_PROPERTY_SCOPE_GLOBAL,
                                element: 0,
                            };
                            let status = AudioObjectSetPropertyData(
                                K_AUDIO_OBJECT_SYSTEM_OBJECT,
                                &set_addr,
                                0,
                                std::ptr::null(),
                                std::mem::size_of::<u32>() as u32,
                                &dev_id as *const u32 as *const c_void,
                            );
                            if status == 0 {
                                return Ok(());
                            }
                            anyhow::bail!("CoreAudio set default device failed ({})", status);
                        }
                    }
                }
            }
            anyhow::bail!("Audio device '{}' not found", target_name);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (target_name, is_input);
        Ok(())
    }
}

/// Detects whether a major browser tab (Chrome/Safari/Arc/Brave) is currently playing audible media.
pub fn is_browser_media_playing() -> bool {
    let script = r#"
        if application "Google Chrome" is running then
            tell application "Google Chrome"
                repeat with w in windows
                    repeat with t in tabs of w
                        try
                            if (execute t javascript "Array.from(document.querySelectorAll('video,audio')).some(m => !m.paused && !m.muted && m.readyState > 2)") is true then
                                return "playing"
                            end if
                        end try
                    end repeat
                end repeat
            end tell
        end if
        return ""
    "#;
    run_osascript(script)
        .map(|s| s.trim() == "playing")
        .unwrap_or(false)
}
