use std::fs;
use std::path::{Path, PathBuf};

use crate::hardware::disk_sysfs;

const HWMON_ROOT: &str = "/sys/class/hwmon";
const MAX_PLAUSIBLE: f64 = 150.0;

pub fn read_temperature(block_name: &str) -> Option<f64> {
    let target = disk_sysfs::device_target(block_name)?;
    let controller = nvme_controller(block_name);

    let mut directories: Vec<PathBuf> = fs::read_dir(HWMON_ROOT)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();

    directories.sort();

    for directory in directories {
        let Some(name) = read_trim(&directory.join("name")) else {
            continue;
        };

        if !supported_hwmon(&name) {
            continue;
        }

        let Some(hwmon_target) = canonical(&directory.join("device")) else {
            continue;
        };

        let target_matches = hwmon_target == target;
        let controller_matches = controller
            .as_deref()
            .map(|controller| {
                hwmon_target
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name == controller)
                    .unwrap_or(false)
            })
            .unwrap_or(false);

        if !target_matches && !controller_matches {
            continue;
        }

        if let Some(value) = parse_milli_celsius(&directory.join("temp1_input")) {
            return Some(value);
        }
    }

    None
}

fn supported_hwmon(name: &str) -> bool {
    name.eq_ignore_ascii_case("drivetemp") || name.to_ascii_lowercase().starts_with("nvme")
}

fn nvme_controller(block_name: &str) -> Option<String> {
    if !block_name.starts_with("nvme") {
        return None;
    }

    let rest = &block_name[4..];
    let index: String = rest.chars().take_while(|ch| ch.is_ascii_digit()).collect();

    if index.is_empty() {
        None
    } else {
        Some(format!("nvme{index}"))
    }
}

fn parse_milli_celsius(path: &Path) -> Option<f64> {
    let text = read_trim(path)?;
    let value: f64 = text.parse().ok()?;
    let celsius = value / 1000.0;

    if (0.0..=MAX_PLAUSIBLE).contains(&celsius) {
        Some(celsius)
    } else {
        None
    }
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

fn canonical(path: &Path) -> Option<PathBuf> {
    fs::canonicalize(path).ok()
}
