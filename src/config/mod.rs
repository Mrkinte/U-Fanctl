pub mod model;
pub mod normalize;
pub mod store;

pub use model::{
    AppConfig, ControlSection, CurvePoint, CurveSection, SystemSection, TemperatureSection,
};
pub use store::{ConfigError, ConfigStore};
