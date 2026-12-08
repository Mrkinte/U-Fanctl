use std::io;
use std::path::{Path, PathBuf};

use axum::Router;
use tokio::net::{TcpListener, UnixListener};

pub enum Bound {
    Unix {
        path: PathBuf,
        listener: UnixListener,
    },
    Tcp {
        listener: TcpListener,
    },
}

pub async fn bind(socket: Option<&Path>, port: u16) -> io::Result<Bound> {
    match socket {
        Some(path) => bind_unix(path).await,
        None => {
            let listener = TcpListener::bind(("0.0.0.0", port)).await?;
            Ok(Bound::Tcp { listener })
        }
    }
}

async fn bind_unix(path: &Path) -> io::Result<Bound> {
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }

    let listener = UnixListener::bind(path)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o666));
    }

    Ok(Bound::Unix {
        path: path.to_path_buf(),
        listener,
    })
}

pub async fn serve<F>(bound: Bound, app: Router, shutdown: F) -> io::Result<()>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    match bound {
        Bound::Unix { path, listener } => {
            let result = axum::serve(listener, app)
                .with_graceful_shutdown(shutdown)
                .await;
            let _ = std::fs::remove_file(&path);
            result
        }
        Bound::Tcp { listener } => {
            axum::serve(listener, app)
                .with_graceful_shutdown(shutdown)
                .await
        }
    }
}
