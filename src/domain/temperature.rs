#[derive(Debug, Clone, PartialEq)]
pub struct DiskReading {
    pub device: String,
    pub model: String,
    pub serial: String,
    pub size_bytes: i64,
    pub temperature: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub cpu_temperature: f64,
    pub disk_temperature: f64,
    pub control_temperature: f64,
    pub control_source: String,
    pub disks: Vec<DiskReading>,
}
