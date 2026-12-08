use std::fs;
use std::path::{Path, PathBuf};

use crate::hardware::DiskDevice;

const BLOCK_ROOT: &str = "/sys/block";

const DISK_PREFIXES: [&str; 5] = ["sd", "hd", "vd", "nvme", "xvd"];
const EXCLUDED_PREFIXES: [&str; 6] = ["loop", "ram", "zram", "dm", "md", "sr"];

pub fn list_devices() -> Vec<DiskDevice> {
    let Ok(entries) = fs::read_dir(BLOCK_ROOT) else {
        return Vec::new();
    };

    let mut devices: Vec<DiskDevice> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?.to_string();

            if !is_disk(&name) {
                return None;
            }

            let model =
                read_trim(&path.join("device").join("model")).unwrap_or_else(|| name.clone());
            let serial = read_trim(&path.join("device").join("serial")).unwrap_or_default();
            let size_bytes = read_trim(&path.join("size"))
                .and_then(|value| value.parse::<i64>().ok())
                .map(|sectors| sectors.saturating_mul(512))
                .unwrap_or(0);

            Some(DiskDevice {
                device: format!("/dev/{name}"),
                name,
                model: model.trim().to_string(),
                serial: serial.trim().to_string(),
                size_bytes,
            })
        })
        .collect();

    devices.sort_by(|left, right| left.name.cmp(&right.name));
    devices
}

fn is_disk(name: &str) -> bool {
    !EXCLUDED_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
        && DISK_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

fn read_trim(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

#[allow(dead_code)]
pub fn device_target(name: &str) -> Option<PathBuf> {
    fs::canonicalize(Path::new(BLOCK_ROOT).join(name).join("device")).ok()
}
