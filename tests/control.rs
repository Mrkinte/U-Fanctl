use std::time::{Duration, Instant};

use u_fanctl::config::{AppConfig, ControlSection};
use u_fanctl::domain::temperature::Snapshot;
use u_fanctl::service::control::{interval_seconds, next_speed, next_speed_at, SpeedHistory};

fn snapshot(control_temperature: f64) -> Snapshot {
    Snapshot {
        cpu_temperature: control_temperature,
        disk_temperature: -1.0,
        control_temperature,
        control_source: "cpu".to_string(),
        disks: Vec::new(),
    }
}

fn config(manual: bool) -> AppConfig {
    AppConfig {
        control: ControlSection {
            manual,
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn manual_mode_skips_evaluation() {
    let mut history = SpeedHistory::default();

    let speed = next_speed(&config(true), &snapshot(55.0), &mut history);

    assert_eq!(speed, None);
    assert!(history.is_empty());
}

#[test]
fn negative_temperature_forces_full_speed() {
    let mut history = SpeedHistory::default();

    let speed = next_speed(&config(false), &snapshot(-1.0), &mut history);

    assert_eq!(speed, Some(100));
    assert!(history.is_empty());
}

#[test]
fn temperature_is_smoothed_over_time() {
    let mut history = SpeedHistory::default();
    let start = Instant::now();

    assert_eq!(history.update(30.0, "cpu", start), 30.0);

    let filtered = history.update(50.0, "cpu", start + Duration::from_secs(5));
    let expected = 30.0 + (1.0 - (-1.0f64).exp()) * 20.0;

    assert!((filtered - expected).abs() < 1e-9);
}

#[test]
fn source_change_resets_history() {
    let mut history = SpeedHistory::default();
    let start = Instant::now();

    history.update(30.0, "cpu", start);
    let value = history.update(80.0, "disk", start + Duration::from_secs(1));

    assert_eq!(value, 80.0);
}

#[test]
fn disk_change_resets_history() {
    let mut history = SpeedHistory::default();
    let start = Instant::now();
    let mut config = config(false);
    config.temperature.source = "disk".to_string();
    config.temperature.disk_device = "/dev/sda".to_string();

    let mut snap = snapshot(30.0);
    snap.control_source = "disk".to_string();
    snap.disk_temperature = 30.0;

    next_speed_at(&config, &snap, &mut history, start);

    config.temperature.disk_device = "/dev/sdb".to_string();
    snap.control_temperature = 80.0;
    snap.disk_temperature = 80.0;

    let speed = next_speed_at(&config, &snap, &mut history, start + Duration::from_secs(1));

    assert_eq!(speed, Some(100));
}

#[test]
fn speed_uses_filtered_temperature() {
    let mut history = SpeedHistory::default();
    let start = Instant::now();

    let speed = next_speed_at(&config(false), &snapshot(40.0), &mut history, start);
    assert_eq!(speed, Some(20));

    let speed = next_speed_at(
        &config(false),
        &snapshot(50.0),
        &mut history,
        start + Duration::from_secs(5),
    );
    assert!((30..=35).contains(&speed.unwrap()));

    let speed = next_speed_at(
        &config(false),
        &snapshot(50.0),
        &mut history,
        start + Duration::from_secs(10),
    );
    assert!(speed.unwrap() > 35);
}

#[test]
fn interval_is_clamped() {
    assert_eq!(interval_seconds(0), 1);
    assert_eq!(interval_seconds(1), 1);
    assert_eq!(interval_seconds(30), 30);
    assert_eq!(interval_seconds(60), 60);
    assert_eq!(interval_seconds(600), 60);
}
