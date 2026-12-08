pub mod cpu_hwmon;
pub mod disk_ata;
pub mod disk_hwmon;
pub mod disk_nvme;
pub mod disk_sysfs;
pub mod fan_i2c;
pub mod smart_data;

use std::collections::HashMap;
use std::path::Path;

use tracing::debug;

#[derive(Debug, Clone)]
pub struct DiskDevice {
    pub name: String,
    pub device: String,
    pub model: String,
    pub serial: String,
    pub size_bytes: i64,
}

pub trait FanController: Send + Sync {
    fn try_initialize(&self) -> bool;
    fn set_speed(&self, percent: i32);
    fn read_speed(&self) -> i32;
    fn is_valid(&self) -> bool;
}

pub trait CpuSensor: Send + Sync {
    fn read(&self) -> Option<f64>;
}

pub trait DiskSensor: Send + Sync {
    fn list_devices(&self) -> Vec<DiskDevice>;
    fn read_temperatures(&self, devices: &[DiskDevice]) -> HashMap<String, f64>;
}

pub struct SysfsDiskSensor;

impl DiskSensor for SysfsDiskSensor {
    fn list_devices(&self) -> Vec<DiskDevice> {
        disk_sysfs::list_devices()
    }

    fn read_temperatures(&self, devices: &[DiskDevice]) -> HashMap<String, f64> {
        let mut result = HashMap::new();

        for device in devices {
            if let Some(temperature) = read_temperature(device) {
                result.insert(device.device.clone(), temperature);
            }
        }

        result
    }
}

fn read_temperature(device: &DiskDevice) -> Option<f64> {
    if let Some(temperature) = disk_hwmon::read_temperature(&device.name) {
        return Some(temperature);
    }

    let value = if disk_nvme::is_nvme(&device.name) {
        disk_nvme::read_temperature(&device.name)
    } else if disk_ata::is_ata(&device.name) {
        disk_ata::read_temperature(Path::new(&device.device))
    } else {
        None
    };

    if value.is_none() {
        debug!(device = %device.device, "未能读取磁盘温度");
    }

    value
}
