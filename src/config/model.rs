use serde::{Deserialize, Deserializer, Serialize};

use crate::domain::curve;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppConfig {
    pub system: SystemSection,
    pub control: ControlSection,
    pub curve: CurveSection,
    pub temperature: TemperatureSection,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SystemSection {
    pub port: i32,
}

impl Default for SystemSection {
    fn default() -> Self {
        Self { port: 3233 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ControlSection {
    pub manual: bool,
    pub manual_speed: i32,
}

impl Default for ControlSection {
    fn default() -> Self {
        Self {
            manual: false,
            manual_speed: 100,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurveSection {
    #[serde(default = "default_points", deserialize_with = "deserialize_points")]
    pub points: Vec<CurvePoint>,
}

impl Default for CurveSection {
    fn default() -> Self {
        Self {
            points: default_points(),
        }
    }
}

impl CurveSection {
    pub fn domain_points(&self) -> Vec<curve::CurvePoint> {
        self.points.iter().map(CurvePoint::to_domain).collect()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurvePoint {
    pub temperature: i32,
    pub speed: i32,
}

impl CurvePoint {
    pub fn to_domain(&self) -> curve::CurvePoint {
        curve::CurvePoint {
            temperature: self.temperature,
            speed: self.speed,
        }
    }

    pub fn from_domain(point: curve::CurvePoint) -> Self {
        Self {
            temperature: point.temperature,
            speed: point.speed,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TemperatureSection {
    #[serde(default = "default_source", deserialize_with = "deserialize_string")]
    pub source: String,
    pub interval: i32,
    #[serde(default, deserialize_with = "deserialize_string")]
    pub disk_device: String,
}

impl Default for TemperatureSection {
    fn default() -> Self {
        Self {
            source: default_source(),
            interval: 1,
            disk_device: String::new(),
        }
    }
}

pub fn default_points() -> Vec<CurvePoint> {
    curve::default_points()
        .into_iter()
        .map(CurvePoint::from_domain)
        .collect()
}

pub fn default_source() -> String {
    "cpu".to_string()
}

pub fn valid_source(source: &str) -> bool {
    matches!(source, "cpu" | "disk" | "max")
}

fn deserialize_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

fn deserialize_points<'de, D>(deserializer: D) -> Result<Vec<CurvePoint>, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<Vec<CurvePoint>>::deserialize(deserializer)?.unwrap_or_else(default_points))
}
