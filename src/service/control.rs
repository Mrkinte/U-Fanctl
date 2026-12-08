use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tracing::error;

use crate::config::model::AppConfig;
use crate::domain::curve;
use crate::domain::fan::{MAX_SPEED, MIN_SPEED};
use crate::domain::temperature::Snapshot;
use crate::state::AppState;

const STARTUP_DELAY: Duration = Duration::from_secs(2);
const SMOOTHING_TAU: f64 = 5.0;
const DEADBAND: i32 = 2;
const RAMP_UP_PER_SEC: f64 = 10.0;
const RAMP_DOWN_PER_SEC: f64 = 5.0;
const I2C_RETRY_INTERVAL: Duration = Duration::from_secs(30);

enum StartupOutcome {
    Ready,
    NotInitialized,
    Cancelled,
}

#[derive(Debug, Default)]
pub struct SpeedHistory {
    value: Option<f64>,
    last_at: Option<Instant>,
    source: String,
}

impl SpeedHistory {
    pub fn update(&mut self, value: f64, source: &str, now: Instant) -> f64 {
        if self.source != source {
            self.reset();
            self.source = source.to_string();
        }

        let filtered = match (self.value, self.last_at) {
            (Some(previous), Some(last_at)) if now > last_at => {
                let seconds = now.duration_since(last_at).as_secs_f64();
                let alpha = 1.0 - (-seconds / SMOOTHING_TAU).exp();
                previous + alpha * (value - previous)
            }
            _ => value,
        };

        self.value = Some(filtered);
        self.last_at = Some(now);
        filtered
    }

    pub fn reset(&mut self) {
        self.value = None;
        self.last_at = None;
        self.source.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_none()
    }
}

struct SpeedGovernor {
    last: i32,
    last_at: Instant,
    primed: bool,
}

impl SpeedGovernor {
    fn new(speed: i32) -> Self {
        Self {
            last: speed.clamp(MIN_SPEED, MAX_SPEED),
            last_at: Instant::now(),
            primed: false,
        }
    }

    #[cfg(test)]
    fn new_at(speed: i32, now: Instant) -> Self {
        Self {
            last: speed.clamp(MIN_SPEED, MAX_SPEED),
            last_at: now,
            primed: true,
        }
    }

    fn sync(&mut self, speed: i32, now: Instant) {
        if speed < 0 {
            return;
        }

        let speed = speed.clamp(MIN_SPEED, MAX_SPEED);
        if (speed - self.last).abs() > DEADBAND {
            self.last = speed;
            self.last_at = now;
        }
    }

    fn apply(&mut self, target: i32, now: Instant, critical: bool) -> Option<i32> {
        let target = target.clamp(MIN_SPEED, MAX_SPEED);

        if !self.primed {
            self.primed = true;
            self.last = target;
            self.last_at = now;
            return Some(target);
        }

        if critical {
            if self.last == target {
                return None;
            }
            self.last = target;
            self.last_at = now;
            return Some(target);
        }

        let delta = target - self.last;
        if delta.abs() <= DEADBAND {
            return None;
        }

        let seconds = now.saturating_duration_since(self.last_at).as_secs_f64();
        let max_up = (seconds * RAMP_UP_PER_SEC).floor() as i32;
        let max_down = (seconds * RAMP_DOWN_PER_SEC).floor() as i32;

        let next = if delta > 0 {
            (self.last + max_up).min(target)
        } else {
            (self.last - max_down).max(target)
        };

        if next == self.last {
            return None;
        }

        self.last = next;
        self.last_at = now;
        Some(next)
    }
}

pub fn next_speed(
    config: &AppConfig,
    snapshot: &Snapshot,
    history: &mut SpeedHistory,
) -> Option<i32> {
    next_speed_at(config, snapshot, history, Instant::now())
}

pub fn next_speed_at(
    config: &AppConfig,
    snapshot: &Snapshot,
    history: &mut SpeedHistory,
    now: Instant,
) -> Option<i32> {
    if config.control.manual {
        history.reset();
        return None;
    }

    if snapshot.control_temperature < 0.0 {
        history.reset();
        return Some(MAX_SPEED);
    }

    let source = if snapshot.control_source == "disk" || snapshot.control_source == "max" {
        format!(
            "{}:{}",
            snapshot.control_source, config.temperature.disk_device
        )
    } else {
        snapshot.control_source.clone()
    };

    let temperature = history.update(snapshot.control_temperature, &source, now);
    let points = config.curve.domain_points();

    Some(curve::evaluate(&points, temperature))
}

fn is_critical(config: &AppConfig, snapshot: &Snapshot) -> bool {
    if snapshot.control_temperature < 0.0 {
        return true;
    }

    config.curve.points.last().map_or(true, |point| {
        snapshot.control_temperature > point.temperature as f64
    })
}

pub fn interval_seconds(interval: i32) -> u64 {
    interval.clamp(1, 60) as u64
}

pub fn spawn(state: AppState, shutdown: CancellationToken) -> JoinHandle<()> {
    tokio::spawn(async move {
        run(state, shutdown).await;
    })
}

async fn run(state: AppState, shutdown: CancellationToken) {
    match startup_sequence(&state, &shutdown).await {
        StartupOutcome::Cancelled => return,
        StartupOutcome::Ready | StartupOutcome::NotInitialized => {}
    }

    let mut history = SpeedHistory::default();
    let mut governor = SpeedGovernor::new(MAX_SPEED);
    let mut last_retry = Instant::now();

    loop {
        if shutdown.is_cancelled() {
            break;
        }

        let config = state.config.current();
        let interval = Duration::from_secs(interval_seconds(config.temperature.interval));

        let was_valid = state.fan.is_valid();

        if !was_valid && last_retry.elapsed() >= I2C_RETRY_INTERVAL {
            last_retry = Instant::now();
            let fan = state.fan.clone();
            let _ = tokio::task::spawn_blocking(move || fan.try_initialize()).await;
        }

        if !state.fan.is_valid() {
            let retry_interval = interval.min(I2C_RETRY_INTERVAL);
            if sleep_or_shutdown(retry_interval, &shutdown).await {
                break;
            }
            continue;
        }

        if config.control.manual {
            history.reset();
            if !was_valid {
                set_speed(&state, config.control.manual_speed).await;
            }
        } else {
            match read_snapshot(&state).await {
                Some(snapshot) => {
                    let current = read_speed(&state).await;
                    let now = Instant::now();

                    if let Some(current) = current {
                        governor.sync(current, now);
                    }

                    if is_critical(&config, &snapshot) {
                        history.reset();
                        if let Some(speed) = governor.apply(MAX_SPEED, now, true) {
                            set_speed(&state, speed).await;
                        }
                    } else if let Some(target) =
                        next_speed_at(&config, &snapshot, &mut history, now)
                    {
                        if let Some(speed) = governor.apply(target, now, false) {
                            set_speed(&state, speed).await;
                        }
                    }
                }
                None => error!("读取温度失败"),
            }
        }

        if sleep_or_shutdown(interval, &shutdown).await {
            break;
        }
    }
}

async fn sleep_or_shutdown(interval: Duration, shutdown: &CancellationToken) -> bool {
    tokio::select! {
        _ = tokio::time::sleep(interval) => false,
        _ = shutdown.cancelled() => true,
    }
}

async fn startup_sequence(state: &AppState, shutdown: &CancellationToken) -> StartupOutcome {
    let fan = state.fan.clone();
    let initialized = tokio::task::spawn_blocking(move || fan.try_initialize())
        .await
        .unwrap_or(false);

    if !initialized {
        return StartupOutcome::NotInitialized;
    }

    set_speed(state, 100).await;

    tokio::select! {
        _ = tokio::time::sleep(STARTUP_DELAY) => {}
        _ = shutdown.cancelled() => return StartupOutcome::Cancelled,
    }

    let control = state.config.current().control.clone();

    if control.manual {
        set_speed(state, control.manual_speed).await;
    }

    StartupOutcome::Ready
}

async fn read_snapshot(state: &AppState) -> Option<Snapshot> {
    let service = state.temperature.clone();
    tokio::task::spawn_blocking(move || service.read())
        .await
        .ok()
}

async fn read_speed(state: &AppState) -> Option<i32> {
    let fan = state.fan.clone();
    let speed = tokio::task::spawn_blocking(move || fan.read_speed())
        .await
        .ok()?;

    (speed >= 0).then_some(speed)
}

async fn set_speed(state: &AppState, percent: i32) {
    let fan: Arc<dyn crate::hardware::FanController> = state.fan.clone();

    if tokio::task::spawn_blocking(move || fan.set_speed(percent))
        .await
        .is_err()
    {
        error!("风扇调速任务异常");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> AppConfig {
        AppConfig::default()
    }

    fn snapshot(temperature: f64) -> Snapshot {
        Snapshot {
            cpu_temperature: temperature,
            disk_temperature: -1.0,
            control_temperature: temperature,
            control_source: "cpu".to_string(),
            disks: Vec::new(),
        }
    }

    #[test]
    fn governor_ignores_changes_within_deadband() {
        let start = Instant::now();
        let mut governor = SpeedGovernor::new_at(50, start);

        assert_eq!(
            governor.apply(51, start + Duration::from_secs(1), false),
            None
        );
    }

    #[test]
    fn governor_limits_ramp() {
        let start = Instant::now();
        let mut governor = SpeedGovernor::new_at(50, start);

        assert_eq!(
            governor.apply(100, start + Duration::from_secs(1), false),
            Some(60)
        );
        assert_eq!(
            governor.apply(100, start + Duration::from_secs(2), false),
            Some(70)
        );
        assert_eq!(
            governor.apply(5, start + Duration::from_secs(3), false),
            Some(65)
        );
    }

    #[test]
    fn governor_bypasses_limit_when_critical() {
        let start = Instant::now();
        let mut governor = SpeedGovernor::new_at(50, start);

        assert_eq!(
            governor.apply(100, start + Duration::from_millis(1), true),
            Some(100)
        );
    }

    #[test]
    fn critical_temperature_above_last_point() {
        let config = config();

        assert!(is_critical(&config, &snapshot(101.0)));
        assert!(is_critical(&config, &snapshot(-1.0)));
        assert!(!is_critical(&config, &snapshot(80.0)));
    }
}
