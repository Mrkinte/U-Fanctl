use std::path::PathBuf;

use clap::{ArgAction, Parser};

#[derive(Debug, Parser)]
#[command(
    name = "u-fanctl",
    about = "U-Fanctl 风扇控制服务",
    disable_help_flag = true,
    disable_version_flag = true,
    help_template = "{about-with-newline}\n用法：\n  {usage}\n\n选项：\n{options}"
)]
pub struct Cli {
    #[arg(
        short = 'c',
        long = "config",
        value_name = "路径",
        help = "指定配置文件路径（默认：可执行文件目录/config.json）"
    )]
    pub config: Option<PathBuf>,

    #[arg(
        short = 's',
        long = "socket",
        value_name = "路径",
        help = "指定 Unix Socket 路径（默认：${TRIM_APPDEST}/app.sock）"
    )]
    pub socket: Option<PathBuf>,

    #[arg(
        short = 'p',
        long = "port",
        value_name = "端口",
        help = "监听 TCP 端口，仅用于本地开发（默认：3233）"
    )]
    pub port: Option<u16>,

    #[arg(short = 'V', long = "version", action = ArgAction::SetTrue, help = "显示版本")]
    pub version: bool,

    #[arg(short = 'h', long = "help", action = ArgAction::SetTrue, help = "显示帮助")]
    pub help: bool,
}
