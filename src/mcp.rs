use crate::aceh_audio::generate_all_aceh_audio;
use crate::audio::generate_all_lapindo_audio;
use crate::compositor::{StoryId, HEIGHT, WIDTH};
use crate::cues::StoryCues;
use crate::ffmpeg_util::{find_binary, run_ffmpeg, run_ffprobe};
use crate::renderer::RenderEngine;
use anyhow::Result;
use base64::Engine as _;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Native Rust Model Context Protocol (MCP) Server over JSON-RPC 2.0 stdio.
pub fn run_mcp_stdio(project_root: &Path) -> Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let engine = RenderEngine::new(project_root)?;

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) if !l.trim().is_empty() => l,
            Ok(_) => continue,
            Err(_) => break,
        };

        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(json!({}));

        if id.is_none() {
            continue;
        }
        let id = id.unwrap();

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "cartoon-storytelling-rust-mcp",
                        "version": "1.1.0"
                    }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tool_schemas() }
            }),
            "tools/call" => {
                let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                match dispatch_tool(tool_name, &args, project_root, &engine) {
                    Ok(content) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "content": content, "isError": false }
                    }),
                    Err(e) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": format!("Error: {e:#}") }],
                            "isError": true
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }),
        };

        writeln!(out, "{}", serde_json::to_string(&resp)?)?;
        out.flush()?;
    }
    Ok(())
}

fn tool_schemas() -> Value {
    json!([
        {
            "name": "studio_info",
            "description": "Inspect Rust Cartoon Studio project folder, cues metadata, rendered files in out/, and FFmpeg availability.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "cargo_check",
            "description": "Run `cargo check` on the Rust Cartoon Studio project to validate code before rendering.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "list_compositions",
            "description": "List all registered Rust cartoon storytelling compositions (LumpurLapindoStory & TsunamiAcehStory) with resolution, fps, and duration.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "render_still",
            "description": "Render a single frame to PNG natively in Rust (resvg + tiny-skia) and return the image inline for multimodal visual QA.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "story": { "type": "string", "enum": ["lapindo", "tsunami-aceh"], "default": "lapindo" },
                    "frame": { "type": "integer", "default": 435 },
                    "scale": { "type": "number", "default": 0.5 },
                    "output": { "type": "string", "default": "out/qa_still.png" }
                }
            }
        },
        {
            "name": "render_video",
            "description": "Render a Rust cartoon storytelling composition (LumpurLapindoStory or TsunamiAcehStory) natively in Rust (Rayon parallel SVG->RGBA -> FFmpeg H.264 + 3-layer AAC stereo audio) to MP4.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "story": { "type": "string", "enum": ["lapindo", "tsunami-aceh"], "default": "lapindo" },
                    "output": { "type": "string" },
                    "bgmVolume": { "type": "number", "default": 0.34 },
                    "sfxVolume": { "type": "number", "default": 0.65 }
                }
            }
        },
        {
            "name": "ffmpeg",
            "description": "Run ffmpeg or ffprobe command using the resolved FFmpeg binary.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "binary": { "type": "string", "enum": ["ffmpeg", "ffprobe"], "default": "ffprobe" },
                    "args": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["args"]
            }
        },
        {
            "name": "generate_voiceover",
            "description": "Generate dramatic Indonesian voiceover via Gemini Native Audio TTS + multi-mood BGM + synced foley SFX + waveform word cues JSON in pure Rust.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "story": { "type": "string", "enum": ["lapindo", "tsunami-aceh"], "default": "lapindo" }
                }
            }
        }
    ])
}

fn dispatch_tool(
    name: &str,
    args: &Value,
    project_root: &Path,
    engine: &RenderEngine,
) -> Result<Value> {
    let story = StoryId::from_str_loose(
        args.get("story").and_then(|v| v.as_str()).unwrap_or("lapindo"),
    );
    let cues_path = project_root.join(story.cues_rel_path());
    let public_dir = project_root.join("public");

    match name {
        "studio_info" => {
            let ffmpeg = find_binary("ffmpeg")
                .map(|p| p.display().to_string())
                .unwrap_or_else(|e| format!("NOT FOUND ({e})"));
            let out_dir = project_root.join("out");
            let mut outputs = Vec::new();
            if let Ok(rd) = fs::read_dir(&out_dir) {
                for entry in rd.flatten() {
                    if let Ok(meta) = entry.metadata() {
                        outputs.push(json!({
                            "file": entry.file_name().to_string_lossy(),
                            "bytes": meta.len()
                        }));
                    }
                }
            }
            let info = json!({
                "engine": "Rust (resvg + tiny-skia + rayon + FFmpeg)",
                "projectRoot": project_root.display().to_string(),
                "lapindoCuesExists": project_root.join("data/lapindo-cues.json").is_file(),
                "acehCuesExists": project_root.join("data/aceh-cues.json").is_file(),
                "ffmpeg": ffmpeg,
                "outputs": outputs
            });
            Ok(json!([{ "type": "text", "text": serde_json::to_string_pretty(&info)? }]))
        }
        "cargo_check" => {
            let out = Command::new("cargo")
                .arg("check")
                .current_dir(project_root)
                .output()?;
            let combined = format!(
                "exit={}\n{}\n{}",
                out.status,
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            Ok(json!([{ "type": "text", "text": combined }]))
        }
        "list_compositions" => {
            let mut list = Vec::new();
            for sid in [StoryId::Lapindo, StoryId::TsunamiAceh] {
                let p = project_root.join(sid.cues_rel_path());
                if let Ok(cues) = StoryCues::load(&p) {
                    list.push(json!({
                        "id": sid.composition_id(),
                        "story": if sid == StoryId::TsunamiAceh { "tsunami-aceh" } else { "lapindo" },
                        "width": WIDTH,
                        "height": HEIGHT,
                        "fps": cues.fps,
                        "durationInFrames": cues.duration_in_frames,
                        "durationSec": cues.duration_sec,
                        "voice": cues.voice,
                        "scenes": cues.scenes
                    }));
                }
            }
            Ok(json!([{ "type": "text", "text": serde_json::to_string_pretty(&list)? }]))
        }
        "render_still" => {
            let cues = StoryCues::load(&cues_path)?;
            let frame = args.get("frame").and_then(|v| v.as_u64()).unwrap_or(435) as u32;
            let scale = args.get("scale").and_then(|v| v.as_f64()).unwrap_or(0.5) as f32;
            let rel_out = args
                .get("output")
                .and_then(|v| v.as_str())
                .unwrap_or("out/qa_still.png");
            let out_path = resolve_path(project_root, rel_out);
            let png = engine.render_still_png(story, &cues, frame, scale, &out_path)?;
            let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
            Ok(json!([
                {
                    "type": "text",
                    "text": format!("Rendered {} frame {frame} (scale {scale}) -> {} ({} bytes)", story.composition_id(), out_path.display(), png.len())
                },
                {
                    "type": "image",
                    "data": b64,
                    "mimeType": "image/png"
                }
            ]))
        }
        "render_video" => {
            let cues = StoryCues::load(&cues_path)?;
            let rel_out = args
                .get("output")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| story.default_out_rel_path());
            let bgm_vol = args.get("bgmVolume").and_then(|v| v.as_f64()).unwrap_or(0.34) as f32;
            let sfx_vol = args.get("sfxVolume").and_then(|v| v.as_f64()).unwrap_or(0.65) as f32;
            let out_path = resolve_path(project_root, rel_out);
            engine.render_video_mp4(story, &cues, &public_dir, &out_path, bgm_vol, sfx_vol)?;
            let size = fs::metadata(&out_path)?.len();
            Ok(json!([{
                "type": "text",
                "text": format!("Rendered {} -> {} ({:.2} MB, {} frames @ {}fps)", story.composition_id(), out_path.display(), size as f64 / 1_048_576.0, cues.duration_in_frames, cues.fps)
            }]))
        }
        "ffmpeg" => {
            let bin = args.get("binary").and_then(|v| v.as_str()).unwrap_or("ffprobe");
            let cli_args: Vec<String> = args
                .get("args")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let text = if bin == "ffmpeg" {
                run_ffmpeg(&cli_args)?
            } else {
                run_ffprobe(&cli_args)?
            };
            Ok(json!([{ "type": "text", "text": text }]))
        }
        "generate_voiceover" => {
            let cues = match story {
                StoryId::Lapindo => generate_all_lapindo_audio(project_root, &public_dir, &cues_path)?,
                StoryId::TsunamiAceh => generate_all_aceh_audio(project_root, &public_dir, &cues_path)?,
            };
            Ok(json!([{
                "type": "text",
                "text": format!(
                    "Generated {} VO ({}) + multi-mood BGM + foley SFX ({:.2}s, {} frames, {} words) -> {}",
                    story.composition_id(),
                    cues.voice,
                    cues.duration_sec,
                    cues.duration_in_frames,
                    cues.words.len(),
                    cues_path.display()
                )
            }]))
        }
        other => anyhow::bail!("Unknown tool: {other}"),
    }
}

fn resolve_path(root: &Path, p: &str) -> PathBuf {
    let pb = PathBuf::from(p);
    if pb.is_absolute() {
        pb
    } else {
        root.join(pb)
    }
}
