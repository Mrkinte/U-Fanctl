use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs/tags");
    println!("cargo:rustc-env=UFANCTL_VERSION={}", resolve_version());
}

fn resolve_version() -> String {
    if let Some(tag) = git(&[
        "describe",
        "--tags",
        "--exact-match",
        "--match",
        "v*",
        "HEAD",
    ]) {
        if let Some(version) = parse_tag(&tag) {
            return version;
        }
    }

    if let Some(tag) = git(&["describe", "--tags", "--match", "v*", "--abbrev=0"]) {
        if let Some(version) = parse_tag(&tag) {
            return format!("{version}-dev");
        }
    }

    std::env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0-dev".to_string())
}

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;

    if !output.status.success() {
        return None;
    }

    let value = String::from_utf8(output.stdout).ok()?.trim().to_string();

    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn parse_tag(tag: &str) -> Option<String> {
    let version = tag.trim().strip_prefix('v')?;
    let core = version.split('-').next().unwrap_or(version);
    let parts: Vec<&str> = core.split('.').collect();

    if parts.len() != 3 || parts.iter().any(|part| part.parse::<u64>().is_err()) {
        return None;
    }

    Some(version.to_string())
}
