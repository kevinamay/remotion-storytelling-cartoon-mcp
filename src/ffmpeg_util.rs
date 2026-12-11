use anyhow::{bail, Result};
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Resolves the path to `ffmpeg` or `ffprobe` across env vars, PATH, or local compositor cache.
pub fn find_binary(name: &str) -> Result<PathBuf> {
    let env_key = if name == "ffmpeg" { "FFMPEG_BIN" } else { "FFPROBE_BIN" };
    if let Ok(val) = env::var(env_key) {
        let p = PathBuf::from(&val);
        if p.exists() {
            return Ok(p);
        }
    }

    let exe_name = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };

    // 1. Check PATH
    if let Ok(paths) = env::var("PATH") {
        for dir in env::split_paths(&paths) {
            let candidate = dir.join(&exe_name);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }

    // 2. Check common local Antigravity/Remotion sibling locations on Windows
    if let Ok(home) = env::var("USERPROFILE") {
        let candidates = [
            Path::new(&home)
                .join(".gemini/antigravity/scratch/remotion-video-studio/node_modules/@remotion/compositor-win32-x64-msvc")
                .join(&exe_name),
            Path::new(&home).join("ffmpeg/bin").join(&exe_name),
            PathBuf::from("C:/ffmpeg/bin").join(&exe_name),
        ];
        for c in candidates {
            if c.is_file() {
                return Ok(c);
            }
        }
    }

    bail!(
        "Could not find `{exe_name}` on PATH or in FFMPEG_BIN/FFPROBE_BIN. Install FFmpeg or set FFMPEG_BIN."
    )
}

pub fn run_ffmpeg(args: &[String]) -> Result<String> {
    let bin = find_binary("ffmpeg")?;
    let out = Command::new(&bin).args(args).output()?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        bail!("ffmpeg failed ({}): {}", out.status, stderr);
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

pub fn run_ffprobe(args: &[String]) -> Result<String> {
    let bin = find_binary("ffprobe")?;
    let out = Command::new(&bin).args(args).output()?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        bail!("ffprobe failed ({}): {}", out.status, stderr);
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}
