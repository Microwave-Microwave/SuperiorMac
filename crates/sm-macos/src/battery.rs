use crate::run_cmd;
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatteryStatus {
    pub present: bool,
    pub percent: u8,
    pub is_charging: bool,
    pub external_connected: bool,
    pub fully_charged: bool,
    pub cycle_count: u32,
    pub health_percent: f32,
    pub temperature_c: f32,
    pub voltage_v: f32,
    pub amperage_ma: i64,
    pub power_watts: f32,
    pub adapter_watts: Option<u32>,
    pub time_remaining_min: Option<u32>,
    pub design_capacity_mah: u32,
    pub max_capacity_mah: u32,
    pub current_capacity_mah: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessoryBattery {
    pub name: String,
    pub kind: String,
    pub battery_percent: Option<u8>,
    pub left_percent: Option<u8>,
    pub right_percent: Option<u8>,
    pub case_percent: Option<u8>,
    pub connected: bool,
}

fn parse_ioreg_int(text: &str, key: &str) -> Option<i64> {
    let needle_spaced = format!("\"{}\" = ", key);
    let needle_compact = format!("\"{}\"=", key);
    for line in text.lines() {
        for needle in [&needle_spaced, &needle_compact] {
            if let Some(pos) = line.find(needle.as_str()) {
                let rest = line[pos + needle.len()..].trim();
                let num_str: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                if let Ok(v) = num_str.parse::<i64>() {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn parse_ioreg_bool(text: &str, key: &str) -> bool {
    let needle = format!("\"{}\" = ", key);
    for line in text.lines() {
        if let Some(pos) = line.find(&needle) {
            let rest = line[pos + needle.len()..].trim();
            return rest.starts_with("Yes");
        }
    }
    false
}

/// Reads real macOS AppleSmartBattery telemetry via `ioreg`.
pub fn read_battery_status() -> Result<BatteryStatus> {
    let raw = run_cmd("/usr/sbin/ioreg", &["-rn", "AppleSmartBattery"]).unwrap_or_default();
    if raw.is_empty() || !raw.contains("AppleSmartBattery") {
        return Ok(BatteryStatus {
            present: false,
            percent: 100,
            is_charging: false,
            external_connected: true,
            fully_charged: true,
            cycle_count: 0,
            health_percent: 100.0,
            temperature_c: 0.0,
            voltage_v: 0.0,
            amperage_ma: 0,
            power_watts: 0.0,
            adapter_watts: None,
            time_remaining_min: None,
            design_capacity_mah: 0,
            max_capacity_mah: 0,
            current_capacity_mah: 0,
        });
    }

    let current_pct = parse_ioreg_int(&raw, "CurrentCapacity").unwrap_or(0).clamp(0, 100) as u8;
    let raw_max = parse_ioreg_int(&raw, "AppleRawMaxCapacity")
        .or_else(|| parse_ioreg_int(&raw, "NominalChargeCapacity"))
        .unwrap_or(0) as u32;
    let raw_current = parse_ioreg_int(&raw, "AppleRawCurrentCapacity").unwrap_or(0) as u32;
    let design = parse_ioreg_int(&raw, "DesignCapacity").unwrap_or(0) as u32;
    let cycle_count = parse_ioreg_int(&raw, "CycleCount").unwrap_or(0) as u32;
    let temp_raw = parse_ioreg_int(&raw, "Temperature").unwrap_or(0);
    let temp_c = if temp_raw > 1000 {
        (temp_raw as f32 / 100.0).max(0.0)
    } else {
        temp_raw as f32
    };
    let voltage_mv = parse_ioreg_int(&raw, "Voltage").unwrap_or(0);
    let voltage_v = voltage_mv as f32 / 1000.0;
    let amperage_ma = parse_ioreg_int(&raw, "InstantAmperage")
        .or_else(|| parse_ioreg_int(&raw, "Amperage"))
        .unwrap_or(0);
    // macOS reports 64-bit unsigned wrapped negative integers on some builds
    let signed_amp = if amperage_ma > 1_000_000 {
        amperage_ma.wrapping_sub(i64::MAX).wrapping_sub(1)
    } else {
        amperage_ma
    };
    let power_watts = ((voltage_v * (signed_amp as f32 / 1000.0)) * 100.0).round() / 100.0;

    let adapter_watts = raw
        .find("\"Watts\"=")
        .or_else(|| raw.find("\"Watts\" = "))
        .and_then(|pos| {
            let sub = &raw[pos..];
            let eq = sub.find('=')?;
            let digits: String = sub[eq + 1..]
                .trim_start()
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            digits.parse::<u32>().ok()
        });

    let time_rem = parse_ioreg_int(&raw, "TimeRemaining").and_then(|v| {
        if v > 0 && v < 10_000 {
            Some(v as u32)
        } else {
            None
        }
    });

    let health_percent = if design > 0 && raw_max > 0 {
        ((raw_max as f32 / design as f32) * 1000.0).round() / 10.0
    } else {
        100.0
    };

    Ok(BatteryStatus {
        present: true,
        percent: current_pct,
        is_charging: parse_ioreg_bool(&raw, "IsCharging"),
        external_connected: parse_ioreg_bool(&raw, "ExternalConnected"),
        fully_charged: parse_ioreg_bool(&raw, "FullyCharged"),
        cycle_count,
        health_percent: health_percent.min(100.0),
        temperature_c: (temp_c * 10.0).round() / 10.0,
        voltage_v: (voltage_v * 100.0).round() / 100.0,
        amperage_ma: signed_amp,
        power_watts,
        adapter_watts,
        time_remaining_min: time_rem,
        design_capacity_mah: design,
        max_capacity_mah: raw_max,
        current_capacity_mah: raw_current,
    })
}

/// Reads Bluetooth accessory battery levels via `system_profiler SPBluetoothDataType -json`.
pub fn read_bluetooth_batteries() -> Vec<AccessoryBattery> {
    let Ok(raw) = run_cmd("/usr/sbin/system_profiler", &["SPBluetoothDataType", "-json"]) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return Vec::new();
    };
    let mut devices = Vec::new();
    if let Some(bt_list) = val.get("SPBluetoothDataType").and_then(|v| v.as_array()) {
        for entry in bt_list {
            for (section, connected) in [("device_connected", true), ("device_not_connected", false)] {
                if let Some(arr) = entry.get(section).and_then(|v| v.as_array()) {
                    for dev_obj in arr {
                        if let Some(map) = dev_obj.as_object() {
                            for (name, props) in map {
                                let parse_pct = |k: &str| -> Option<u8> {
                                    props
                                        .get(k)
                                        .and_then(|v| v.as_str())
                                        .and_then(|s| s.trim_end_matches('%').trim().parse::<u8>().ok())
                                };
                                let main = parse_pct("device_batteryLevelMain");
                                let left = parse_pct("device_batteryLevelLeft");
                                let right = parse_pct("device_batteryLevelRight");
                                let case = parse_pct("device_batteryLevelCase");
                                if connected || main.is_some() || left.is_some() || right.is_some() {
                                    let kind = props
                                        .get("device_minorType")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("Bluetooth Accessory")
                                        .to_string();
                                    devices.push(AccessoryBattery {
                                        name: name.clone(),
                                        kind,
                                        battery_percent: main,
                                        left_percent: left,
                                        right_percent: right,
                                        case_percent: case,
                                        connected,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    devices
}
