use std::fs;
use std::path::{Path, PathBuf};

use crate::hardware::CpuSensor;

const HWMON_ROOT: &str = "/sys/class/hwmon";
const THERMAL_ROOT: &str = "/sys/class/thermal";
const MAX_PLAUSIBLE: f64 = 150.0;

pub struct HwmonCpuSensor;

impl CpuSensor for HwmonCpuSensor {
    fn read(&self) -> Option<f64> {
        read_hwmon().or_else(read_thermal_zone)
    }
}

fn read_hwmon() -> Option<f64> {
    let mut directories = sorted_directories(Path::new(HWMON_ROOT), "hwmon")?;

    for preferred in ["coretemp", "k10temp"] {
        for directory in &directories {
            if !read_trim(&directory.join("name"))
                .map(|name| name.eq_ignore_ascii_case(preferred))
                .unwrap_or(false)
            {
                continue;
            }

            if let Some(value) = read_hwmon_temperature(directory) {
                return Some(value);
            }
        }
    }

    directories.sort();

    for directory in directories {
        if let Some(value) = read_hwmon_temperature(&directory) {
            return Some(value);
        }
    }

    None
}

fn read_hwmon_temperature(directory: &Path) -> Option<f64> {
    if let Some(value) = parse_milli_celsius(&directory.join("temp1_input")) {
        return Some(value);
    }

    let mut files = sorted_files(directory)?;

    for file in files.drain(..) {
        if !is_temperature_input(&file) {
            continue;
        }

        if let Some(value) = parse_milli_celsius(&file) {
            return Some(value);
        }
    }

    None
}

fn read_thermal_zone() -> Option<f64> {
    for directory in sorted_directories(Path::new(THERMAL_ROOT), "thermal_zone")? {
        if let Some(value) = parse_milli_celsius(&directory.join("temp")) {
            return Some(value);
        }
    }

    None
}

fn is_temperature_input(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| {
            name.starts_with("temp")
                && name.ends_with("_input")
                && !name.ends_with("_max")
                && !name.ends_with("_min")
        })
        .unwrap_or(false)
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

fn sorted_directories(root: &Path, prefix: &str) -> Option<Vec<PathBuf>> {
    let mut directories: Vec<PathBuf> = fs::read_dir(root)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with(prefix))
                .unwrap_or(false)
        })
        .collect();

    directories.sort();
    Some(directories)
}

fn sorted_files(directory: &Path) -> Option<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = fs::read_dir(directory)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();

    files.sort();
    Some(files)
}
