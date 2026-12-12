mod aceh_audio;
mod anim;
mod audio;
mod cats;
mod compositor;
mod cues;
mod ffmpeg_util;
mod mcp;
mod renderer;
mod scenes;

use crate::compositor::StoryId;
use anyhow::Result;
use clap::{Parser, Subcommand};
use std::env;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "cartoon-studio",
    version = "1.1.0",
    about = "100% Rust 9:16 Cel-Shaded Cartoon Storytelling Engine & Local MCP Server"
)]
struct Cli {
    /// Project root containing data/ and public/ (defaults to current working directory or CARTOON_PROJECT_DIR)
    #[arg(long, global = true)]
    project_dir: Option<PathBuf>,

    /// Story composition to target: "lapindo" or "tsunami-aceh"
    #[arg(long, global = true, default_value = "lapindo")]
    story: String,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List registered compositions and scene boundaries
    ListCompositions,
    /// Render a single frame to PNG for visual QA
    RenderStill {
        #[arg(long, default_value_t = 435)]
        frame: u32,
        #[arg(long, default_value_t = 0.5)]
        scale: f32,
        #[arg(long, default_value = "out/qa_still.png")]
        out: PathBuf,
    },
    /// Render full 1080x1920 30fps MP4 with parallel Rayon rasterization + 3-layer audio
    RenderVideo {
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long, default_value_t = 0.34)]
        bgm_volume: f32,
        #[arg(long, default_value_t = 0.65)]
        sfx_volume: f32,
    },
    /// Generate Gemini Native Audio voiceover + multi-mood BGM + synced foley SFX + word cues JSON
    GenerateAudio,
    /// Re-align word & scene cues (plus BGM/SFX timing) directly from existing public/lapindo-vo.mp3
    RealignCues,
    /// Start the native Rust MCP Server over stdio (JSON-RPC 2.0)
    Mcp,
}

fn resolve_project_root(cli_dir: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(d) = cli_dir {
        return Ok(d);
    }
    if let Ok(env_dir) = env::var("CARTOON_PROJECT_DIR").or_else(|_| env::var("REMOTION_PROJECT_DIR")) {
        if !env_dir.trim().is_empty() {
            return Ok(PathBuf::from(env_dir));
        }
    }
    Ok(env::current_dir()?)
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = resolve_project_root(cli.project_dir)?;
    let story = StoryId::from_str_loose(&cli.story);
    let cues_path = root.join(story.cues_rel_path());
    let public_dir = root.join("public");

    match cli.command {
        Commands::ListCompositions => {
            for sid in [StoryId::Lapindo, StoryId::TsunamiAceh] {
                let p = root.join(sid.cues_rel_path());
                if let Ok(cues) = cues::StoryCues::load(&p) {
                    println!(
                        "{} | {}x{} @ {}fps | {} frames ({:.2}s) | voice: {}",
                        sid.composition_id(),
                        compositor::WIDTH,
                        compositor::HEIGHT,
                        cues.fps,
                        cues.duration_in_frames,
                        cues.duration_sec,
                        cues.voice
                    );
                    for s in &cues.scenes {
                        println!(
                            "  Scene {}: {} ({}..{}, {:.2}s..{:.2}s)",
                            s.index + 1,
                            s.title,
                            s.start_frame,
                            s.end_frame,
                            s.start_sec,
                            s.end_sec
                        );
                    }
                } else {
                    println!("{} | cues not yet generated ({})", sid.composition_id(), p.display());
                }
            }
        }
        Commands::RenderStill { frame, scale, out } => {
            let cues = cues::StoryCues::load(&cues_path)?;
            let out_path = if out.is_absolute() { out } else { root.join(out) };
            let engine = renderer::RenderEngine::new(&root)?;
            let png = engine.render_still_png(story, &cues, frame, scale, &out_path)?;
            println!(
                "Rendered {} frame {frame} (scale {scale}) -> {} ({} bytes)",
                story.composition_id(),
                out_path.display(),
                png.len()
            );
        }
        Commands::RenderVideo {
            out,
            bgm_volume,
            sfx_volume,
        } => {
            let cues = cues::StoryCues::load(&cues_path)?;
            let out_rel = out.unwrap_or_else(|| PathBuf::from(story.default_out_rel_path()));
            let out_path = if out_rel.is_absolute() {
                out_rel
            } else {
                root.join(out_rel)
            };
            let engine = renderer::RenderEngine::new(&root)?;
            println!(
                "Rendering {} ({} frames, 1080x1920 @ {}fps) in pure Rust + Rayon...",
                story.composition_id(),
                cues.duration_in_frames,
                cues.fps
            );
            engine.render_video_mp4(story, &cues, &public_dir, &out_path, bgm_volume, sfx_volume)?;
            let bytes = std::fs::metadata(&out_path)?.len();
            println!(
                "DONE -> {} ({:.2} MB)",
                out_path.display(),
                bytes as f64 / 1_048_576.0
            );
        }
        Commands::GenerateAudio => {
            let cues = match story {
                StoryId::Lapindo => audio::generate_all_lapindo_audio(&root, &public_dir, &cues_path)?,
                StoryId::TsunamiAceh => {
                    aceh_audio::generate_all_aceh_audio(&root, &public_dir, &cues_path)?
                }
            };
            println!(
                "Generated {} VO ({}) + BGM + SFX ({:.2}s, {} frames, {} words, {} islands)",
                story.composition_id(),
                cues.voice,
                cues.duration_sec,
                cues.duration_in_frames,
                cues.words.len(),
                cues.speech_islands_count
            );
            for s in &cues.scenes {
                println!(
                    "  Scene {}: {} ({}..{}, {:.2}s..{:.2}s)",
                    s.index + 1,
                    s.title,
                    s.start_frame,
                    s.end_frame,
                    s.start_sec,
                    s.end_sec
                );
            }
        }
        Commands::RealignCues => {
            let cues = match story {
                StoryId::Lapindo => audio::realign_existing_lapindo_audio(&public_dir, &cues_path)?,
                StoryId::TsunamiAceh => {
                    aceh_audio::realign_existing_aceh_audio(&public_dir, &cues_path)?
                }
            };
            println!(
                "Realigned {} cues ({:.2}s, {} frames, {} words, {} speech islands)",
                story.composition_id(),
                cues.duration_sec,
                cues.duration_in_frames,
                cues.words.len(),
                cues.speech_islands_count
            );
            for s in &cues.scenes {
                println!(
                    "  Scene {}: {} ({}..{}, {:.2}s..{:.2}s)",
                    s.index + 1,
                    s.title,
                    s.start_frame,
                    s.end_frame,
                    s.start_sec,
                    s.end_sec
                );
            }
        }
        Commands::Mcp => {
            mcp::run_mcp_stdio(&root)?;
        }
    }

    Ok(())
}
