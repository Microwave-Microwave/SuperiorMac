use crate::{run_cmd, run_osascript};
use anyhow::Result;
use serde::{Deserialize, Serialize};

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

/// Reads currently playing media from Apple Music or Spotify without launching them.
pub fn get_now_playing() -> Option<NowPlayingInfo> {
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
    })
}

pub fn media_command(action: &str) -> Result<()> {
    let cmd = match action {
        "play_pause" | "toggle" => "playpause",
        "next" => "next track",
        "previous" | "prev" => "previous track",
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
