use std::path::PathBuf;
use std::sync::Arc;

use crate::config::ConfigStore;
use crate::hardware::FanController;
use crate::service::temperature::TemperatureService;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<ConfigStore>,
    pub fan: Arc<dyn FanController>,
    pub temperature: Arc<TemperatureService>,
    pub wwwroot: PathBuf,
}
