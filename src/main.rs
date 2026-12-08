use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use clap::Parser;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;
use u_fanctl::cli::Cli;
use u_fanctl::config::ConfigStore;
use u_fanctl::hardware::cpu_hwmon::HwmonCpuSensor;
use u_fanctl::hardware::fan_i2c::I2cFan;
use u_fanctl::hardware::{CpuSensor, DiskSensor, FanController, SysfsDiskSensor};
use u_fanctl::server::bind::{self, Bound};
use u_fanctl::server::paths;
use u_fanctl::service::control;
use u_fanctl::service::temperature::TemperatureService;
use u_fanctl::{version, AppState};

fn main() -> ExitCode {
    let cli = Cli::parse();

    if cli.help {
        let mut command = <Cli as clap::CommandFactory>::command();
        let _ = command.print_help();
        println!();
        return ExitCode::SUCCESS;
    }

    if cli.version {
        println!("{}", version::CURRENT);
        return ExitCode::SUCCESS;
    }

    init_tracing();

    let config_path = paths::resolve_config_path(cli.config.as_deref());
    let store = match ConfigStore::open(config_path.clone()) {
        Ok(store) => Arc::new(store),
        Err(error) => {
            eprintln!("错误: {error}");
            return ExitCode::from(1);
        }
    };

    let socket = paths::resolve_socket_path(cli.socket.as_deref());

    if cli.port == Some(0) {
        eprintln!("错误: 端口无效：0");
        return ExitCode::from(2);
    }

    let port = match cli.port {
        Some(value) => value,
        None => u16::try_from(store.current().system.port).unwrap_or(3233),
    };

    if socket.is_none() && port == 0 {
        eprintln!("错误: 端口无效：0");
        return ExitCode::from(2);
    }

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("错误: 初始化运行时失败：{error}");
            return ExitCode::from(1);
        }
    };

    let result = runtime.block_on(run(store, socket, port));

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("错误: {error}");
            ExitCode::from(1)
        }
    }
}

async fn run(store: Arc<ConfigStore>, socket: Option<PathBuf>, port: u16) -> anyhow::Result<()> {
    let fan: Arc<dyn FanController> = Arc::new(I2cFan::new());
    let cpu: Arc<dyn CpuSensor> = Arc::new(HwmonCpuSensor);
    let disk: Arc<dyn DiskSensor> = Arc::new(SysfsDiskSensor);
    let temperature = Arc::new(TemperatureService::new(store.clone(), cpu, disk));

    let state = AppState {
        config: store.clone(),
        fan,
        temperature,
        wwwroot: paths::wwwroot(),
    };

    let app = u_fanctl::build_router(state.clone());
    let bound = bind::bind(socket.as_deref(), port).await?;

    match &bound {
        Bound::Unix { path, .. } => info!(
            "U-Fanctl {} 已启动，Socket：{}，配置文件：{}",
            version::CURRENT,
            path.display(),
            store.path().display()
        ),
        Bound::Tcp { .. } => warn!(
            "U-Fanctl {} 已启动，监听端口 {}（未启用 Unix Socket，仅供开发调试），配置文件：{}",
            version::CURRENT,
            port,
            store.path().display()
        ),
    }

    let shutdown = CancellationToken::new();
    let worker = control::spawn(state, shutdown.clone());

    let signal = {
        let shutdown = shutdown.clone();
        async move {
            shutdown_signal().await;
            shutdown.cancel();
        }
    };

    let result = bind::serve(bound, app, signal).await;
    shutdown.cancel();
    worker.abort();

    result.map_err(|error| {
        error!(error = %error, "服务退出");
        error
    })?;

    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {}
        _ = terminate => {}
    }
}
