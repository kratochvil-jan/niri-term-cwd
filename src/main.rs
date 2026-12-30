use std::{env, fs, path::PathBuf, process::Command};

use anyhow::{Context, Error, Result, bail, ensure};
use clap::Parser;
use niri_ipc::{Request, Response, Window, socket::Socket};

/// Get the CWD of the most recently focused Alacritty window, in niri
#[derive(Parser)]
struct Args {
    /// Which app_id to match
    app: Option<String>,
}

fn main() {
    let args = Args::parse();

    let cwd = focused_window()
        .ok()
        .flatten()
        .filter(|w| {
            args.app.as_ref().is_none_or(|app| {
                let matches = w.app_id.as_ref() == Some(app);

                if !matches {
                    eprintln!("Focused window is not {:?}: {:?}", args.app, w.app_id);
                }

                eprintln!("{:?}", args.app);
                eprintln!("{:?}", matches);
                matches
            })
        })
        .and_then(|window| window_cwd(&window).ok())
        .unwrap_or_else(fallback);

    println!("{}", cwd.display());
}

fn focused_window() -> Result<Option<Window>> {
    let response = Socket::connect()?
        .send(Request::FocusedWindow)?
        .map_err(Error::msg)?;
    let Response::FocusedWindow(window) = response else {
        bail!("expected Response::FocusedWindow, got {response:?}");
    };
    Ok(window)
}

fn window_cwd(window: &Window) -> Result<PathBuf> {
    let pid = window.pid.context("no pid")?;

    let pgrep = Command::new("pgrep")
        .args(["--newest", "--parent", &format!("{pid}")])
        .output()?;
    ensure!(pgrep.status.success());
    let child_pid: i32 = String::from_utf8(pgrep.stdout)?.trim().parse()?;

    let cwd = fs::read_link(format!("/proc/{child_pid}/cwd"))?;
    Ok(cwd)
}

fn fallback() -> PathBuf {
    eprintln!("Falling back to home directory");
    if let Some(path) = env::home_dir() {
        return path;
    };
    eprintln!("Falling back to /");
    "/".into()
}
