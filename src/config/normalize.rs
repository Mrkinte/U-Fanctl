use crate::config::model::{self, AppConfig};
use crate::domain::curve;

pub fn normalize(mut config: AppConfig) -> AppConfig {
    if !(1..=65535).contains(&config.system.port) {
        config.system.port = 3233;
    }

    config.control.manual_speed = config.control.manual_speed.clamp(5, 100);

    if curve::validate(&config.curve.domain_points()).is_err() {
        config.curve.points = model::default_points();
    }

    if !model::valid_source(&config.temperature.source) {
        config.temperature.source = model::default_source();
    }

    config.temperature.interval = config.temperature.interval.clamp(1, 60);
    config.temperature.disk_device = config.temperature.disk_device.trim().to_string();

    config
}
