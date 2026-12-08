use std::fs;

use tempfile::tempdir;
use u_fanctl::config::model::{self, CurvePoint};
use u_fanctl::config::ConfigStore;

#[test]
fn creates_default_config_when_missing() {
    let directory = tempdir().expect("创建临时目录");
    let path = directory.path().join("config.json");

    let store = ConfigStore::open(path.clone()).expect("打开配置");
    let config = store.current();

    assert!(path.exists());
    assert_eq!(config.system.port, 3233);
    assert_eq!(config.temperature.interval, 1);
    assert_eq!(config.curve.points, model::default_points());
}

#[test]
fn normalizes_invalid_values() {
    let directory = tempdir().expect("创建临时目录");
    let path = directory.path().join("config.json");

    fs::write(
        &path,
        r#"
        {
          "system": { "port": 0 },
          "control": { "manual": false, "manualSpeed": 1 },
          "curve": { "points": [ { "temperature": 40, "speed": 50 },
                                 { "temperature": 40, "speed": 60 } ] },
          "temperature": { "source": "unknown", "interval": 0, "diskDevice": "  " }
        }
        "#,
    )
    .expect("写入配置");

    let store = ConfigStore::open(path).expect("打开配置");
    let config = store.current();

    assert_eq!(config.system.port, 3233);
    assert_eq!(config.control.manual_speed, 5);
    assert_eq!(config.curve.points, model::default_points());
    assert_eq!(config.temperature.source, "cpu");
    assert_eq!(config.temperature.interval, 1);
    assert_eq!(config.temperature.disk_device, "");
}

#[tokio::test]
async fn update_persists_and_reloads() {
    let directory = tempdir().expect("创建临时目录");
    let path = directory.path().join("config.json");
    let store = ConfigStore::open(path.clone()).expect("打开配置");

    store
        .update(|config| {
            let mut next = config.clone();
            next.system.port = 4000;
            next.curve.points = vec![
                CurvePoint {
                    temperature: 30,
                    speed: 10,
                },
                CurvePoint {
                    temperature: 80,
                    speed: 90,
                },
            ];
            next
        })
        .await
        .expect("更新配置");

    let reloaded = ConfigStore::open(path).expect("重新打开配置");

    assert_eq!(reloaded.current().system.port, 4000);
    assert_eq!(reloaded.current().curve.points.len(), 2);
}

#[cfg(unix)]
#[test]
fn default_config_is_private() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempdir().expect("创建临时目录");
    let path = directory.path().join("config.json");

    ConfigStore::open(path.clone()).expect("打开配置");

    let mode = fs::metadata(&path).expect("读取权限").permissions().mode() & 0o777;

    assert_eq!(mode, 0o600);
}

#[test]
fn ignores_unknown_fields() {
    let directory = tempdir().expect("创建临时目录");
    let path = directory.path().join("config.json");

    fs::write(
        &path,
        r#"{
          "system": { "port": 3234, "legacy": true },
          "unknown": { "value": 1 }
        }"#,
    )
    .expect("写入配置");

    let store = ConfigStore::open(path).expect("打开配置");

    assert_eq!(store.current().system.port, 3234);
}
