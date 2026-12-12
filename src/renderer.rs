use crate::anim::interpolate;
use crate::compositor::{build_frame_layers, StoryId, HEIGHT, WIDTH};
use crate::cues::StoryCues;
use crate::ffmpeg_util::find_binary;
use crate::scenes::CameraTransform;
use anyhow::{anyhow, Context, Result};
use rayon::prelude::*;
use resvg::tiny_skia::{Color, FilterQuality, Pixmap, PixmapPaint, Transform};
use resvg::usvg::{Options, Tree};
use std::fs;
use std::io::Write as IoWrite;
use std::path::Path;
use std::process::{Command, Stdio};

const BG_FILES: [&str; 14] = [
    "assets/bg_s1_porong_morning.png",       // 0: Lapindo Shot 01
    "assets/bg_s3_geology_cutaway.png",      // 1: Lapindo Shot 02
    "assets/bg_shot03_night_blowout.png",    // 2: Lapindo Shot 03
    "assets/bg_s3_aftermath_law.png",        // 3: Lapindo Shot 04
    "assets/bg_s2_mud_volcano.png",          // 4: Lapindo Shot 05
    "assets/bg_shot06_evacuation_village.png", // 5: Lapindo Shot 06
    "assets/bg_shot07_geology_debate.png",   // 6: Lapindo Shot 07
    "assets/bg_shot08_court_sp3.png",        // 7: Lapindo Shot 08
    "assets/bg_shot09_bailout_posko.png",    // 8: Lapindo Shot 09
    "assets/bg_shot10_dike_2026.png",        // 9: Lapindo Shot 10
    "assets/bg_s4_sunken_dusk.png",          // 10: Lapindo Shot 13
    "assets/bg_aceh_01_morning_quake.png",   // 11: Aceh Shot 01 & Shot 03 (Rumoh Aceh Morning / Black Wave)
    "assets/bg_aceh_04_aftermath_mosque.png",// 12: Aceh Shot 04 (Masjid Raya Baiturrahman Aftermath)
    "assets/bg_aceh_05_world_aid.png",       // 13: Aceh Shot 05 (Humanitarian Relief Camp)
];

pub struct RenderEngine {
    usvg_opts: Options<'static>,
    backgrounds: Vec<Option<Pixmap>>,
}

impl RenderEngine {
    pub fn new(project_root: &Path) -> Result<Self> {
        let mut opts = Options::default();
        opts.fontdb_mut().load_system_fonts();

        let mut backgrounds = Vec::with_capacity(BG_FILES.len());
        for rel in BG_FILES {
            let full = project_root.join(rel);
            if full.is_file() {
                let bytes = fs::read(&full)
                    .with_context(|| format!("Failed to read background illustration: {}", full.display()))?;
                let pm = Pixmap::decode_png(&bytes)
                    .with_context(|| format!("Failed to decode PNG background: {}", full.display()))?;
                backgrounds.push(Some(pm));
            } else {
                backgrounds.push(None);
            }
        }

        Ok(Self {
            usvg_opts: opts,
            backgrounds,
        })
    }

    pub fn render_frame_pixmap(
        &self,
        story: StoryId,
        cues: &StoryCues,
        frame: u32,
        scale: f32,
    ) -> Result<Pixmap> {
        let layers = build_frame_layers(story, cues, frame);
        let out_w = ((WIDTH as f32) * scale).round().max(1.0) as u32;
        let out_h = ((HEIGHT as f32) * scale).round().max(1.0) as u32;
        let mut pixmap =
            Pixmap::new(out_w, out_h).ok_or_else(|| anyhow!("Failed to allocate pixmap"))?;
        pixmap.fill(Color::from_rgba8(20, 16, 22, 255));

        // 1. Exact synchronized camera matrix for BOTH the hand-painted PNG background & world VFX/Cats!
        let cam_ts = camera_to_transform(layers.camera, scale);
        if layers.bg_index != usize::MAX {
            if let Some(Some(bg)) = self.backgrounds.get(layers.bg_index) {
                let paint = PixmapPaint {
                    opacity: 1.0,
                    blend_mode: resvg::tiny_skia::BlendMode::SourceOver,
                    quality: FilterQuality::Bilinear,
                };
                pixmap.draw_pixmap(0, 0, bg.as_ref(), &paint, cam_ts, None);
            }
        }

        // 2. Render camera-locked World SVG (Mochi Cat actors, grounded shadows, soft volumetric VFX)
        let world_tree = Tree::from_str(&layers.world_svg_doc, &self.usvg_opts)
            .with_context(|| format!("Failed to parse World SVG at frame {frame}"))?;
        resvg::render(&world_tree, cam_ts, &mut pixmap.as_mut());

        // 3. Render un-transformed Screen-Space HUD SVG (vignette, kinetic badges, 1-word pop captions, transitions)
        let hud_tree = Tree::from_str(&layers.hud_svg_doc, &self.usvg_opts)
            .with_context(|| format!("Failed to parse HUD SVG at frame {frame}"))?;
        resvg::render(&hud_tree, Transform::from_scale(scale, scale), &mut pixmap.as_mut());

        Ok(pixmap)
    }

    pub fn render_still_png(
        &self,
        story: StoryId,
        cues: &StoryCues,
        frame: u32,
        scale: f32,
        out_path: &Path,
    ) -> Result<Vec<u8>> {
        let pixmap = self.render_frame_pixmap(story, cues, frame, scale)?;
        let png_bytes = pixmap.encode_png()?;
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(out_path, &png_bytes)?;
        Ok(png_bytes)
    }

    /// Renders all frames in parallel batches with Rayon and pipes raw RGBA frames + mixed 3-layer audio to FFmpeg.
    pub fn render_video_mp4(
        &self,
        story: StoryId,
        cues: &StoryCues,
        public_dir: &Path,
        out_path: &Path,
        bgm_volume: f32,
        sfx_volume: f32,
    ) -> Result<()> {
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let ffmpeg = find_binary("ffmpeg")?;

        // 1. Mix VO + BGM (with outro swell) + SFX in pure Rust into a temporary 48kHz stereo WAV
        let tmp_wav = out_path.with_extension("mix_tmp.wav");
        mix_three_audio_tracks(
            &ffmpeg,
            &public_dir.join(&cues.audio_file),
            &public_dir.join(&cues.bgm_file),
            &public_dir.join(&cues.sfx_file),
            cues.duration_in_frames,
            cues.fps,
            bgm_volume,
            sfx_volume,
            &tmp_wav,
        )?;

        // 2. Spawn FFmpeg receiving PNG frames over image2pipe + mixed stereo WAV
        let mut child = Command::new(&ffmpeg)
            .args([
                "-y",
                "-f",
                "image2pipe",
                "-framerate",
                &cues.fps.to_string(),
                "-vcodec",
                "png",
                "-i",
                "pipe:0",
                "-i",
                tmp_wav.to_str().unwrap_or("mix_tmp.wav"),
                "-c:v",
                "libx264",
                "-preset",
                "medium",
                "-crf",
                "18",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-b:a",
                "192k",
                "-ar",
                "48000",
                "-shortest",
                "-movflags",
                "+faststart",
                out_path.to_str().unwrap_or("out/lumpur-lapindo.mp4"),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .context("Failed to spawn ffmpeg encoder")?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| anyhow!("Failed to open ffmpeg stdin"))?;

        let total = cues.duration_in_frames;
        let batch_size: u32 = 32;
        let mut start: u32 = 0;
        let mut write_err: Option<anyhow::Error> = None;
        while start < total {
            let end = (start + batch_size).min(total);
            let frames: Vec<u32> = (start..end).collect();

            // Parallel SVG->RGBA->PNG rasterization across all CPU cores
            let rendered: Result<Vec<Vec<u8>>> = frames
                .into_par_iter()
                .map(|f| {
                    let pixmap = self.render_frame_pixmap(story, cues, f, 1.0)?;
                    let png = pixmap.encode_png()?;
                    Ok(png)
                })
                .collect();

            for buf in rendered? {
                if let Err(e) = stdin.write_all(&buf) {
                    write_err = Some(e.into());
                    break;
                }
            }
            if write_err.is_some() {
                break;
            }

            if end % 160 == 0 || end == total {
                eprintln!(
                    "Rendered {end}/{total} frames ({:.1}%)",
                    (end as f64 / total as f64) * 100.0
                );
            }
            start = end;
        }

        drop(stdin);
        let output = child.wait_with_output()?;
        let _ = fs::remove_file(&tmp_wav);

        if !output.status.success() || write_err.is_some() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(anyhow!(
                "FFmpeg video encode failed ({:?}): {stderr}",
                write_err
            ));
        }
        Ok(())
    }
}

/// Decodes an MP3/WAV file into 48kHz stereo f32 samples using FFmpeg (standard WAV pcm_s16le).
fn decode_audio_stereo_48k(ffmpeg: &Path, path: &Path) -> Result<Vec<f32>> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let tmp_wav = path.with_extension("dec_tmp.wav");
    let out = Command::new(ffmpeg)
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            path.to_str().unwrap_or(""),
            "-ac",
            "2",
            "-ar",
            "48000",
            "-c:a",
            "pcm_s16le",
            tmp_wav.to_str().unwrap_or(""),
        ])
        .output()
        .with_context(|| format!("Failed to decode audio {}", path.display()))?;
    if !out.status.success() {
        let _ = fs::remove_file(&tmp_wav);
        return Err(anyhow!(
            "FFmpeg audio decode error for {}: {}",
            path.display(),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let bytes = fs::read(&tmp_wav)?;
    let _ = fs::remove_file(&tmp_wav);

    // Find "data" chunk offset cleanly
    let data_pos = bytes
        .windows(4)
        .position(|w| w == b"data")
        .map(|i| i + 8)
        .unwrap_or(44)
        .min(bytes.len());
    let pcm = &bytes[data_pos..];
    let mut samples = Vec::with_capacity(pcm.len() / 2);
    for chunk in pcm.chunks_exact(2) {
        let s = i16::from_le_bytes([chunk[0], chunk[1]]);
        samples.push(s as f32 / 32768.0);
    }
    Ok(samples)
}

#[allow(clippy::too_many_arguments)]
fn mix_three_audio_tracks(
    ffmpeg: &Path,
    vo_path: &Path,
    bgm_path: &Path,
    sfx_path: &Path,
    total_frames: u32,
    fps: u32,
    bgm_vol: f32,
    sfx_vol: f32,
    out_wav: &Path,
) -> Result<()> {
    let sr: usize = 48_000;
    let total_samples_per_ch = ((total_frames as f64 / fps as f64) * sr as f64).ceil() as usize;
    let total_interleaved = total_samples_per_ch * 2;

    let vo = decode_audio_stereo_48k(ffmpeg, vo_path)?;
    let bgm = decode_audio_stereo_48k(ffmpeg, bgm_path)?;
    let sfx = decode_audio_stereo_48k(ffmpeg, sfx_path)?;

    let mut mixed_i16 = Vec::with_capacity(total_interleaved);
    let swell_start = (total_frames as f64 - 90.0).max(0.0);
    let swell_peak = (total_frames as f64 - 45.0).max(swell_start + 1.0);
    for frame_sample in 0..total_samples_per_ch {
        let video_frame = (frame_sample as f64 / sr as f64) * (fps as f64);
        let cur_bgm_vol = if video_frame > swell_start {
            interpolate(
                video_frame,
                &[swell_start, swell_peak, total_frames as f64],
                &[bgm_vol as f64, (bgm_vol * 1.25) as f64, 0.0],
            ) as f32
        } else {
            bgm_vol
        };

        for ch in 0..2 {
            let idx = frame_sample * 2 + ch;
            let s_vo = vo.get(idx).copied().unwrap_or(0.0);
            let s_bgm = bgm.get(idx).copied().unwrap_or(0.0) * cur_bgm_vol;
            let s_sfx = sfx.get(idx).copied().unwrap_or(0.0) * sfx_vol;
            let sum = (s_vo + s_bgm + s_sfx).clamp(-0.98, 0.98);
            mixed_i16.push((sum * 32767.0) as i16);
        }
    }

    write_wav_i16(out_wav, sr as u32, 2, &mixed_i16)
}

fn camera_to_transform(cam: CameraTransform, output_scale: f32) -> Transform {
    Transform::from_translate(-cam.pivot_x + cam.pan_x, -cam.pivot_y + cam.pan_y)
        .post_scale(cam.zoom, cam.zoom)
        .post_rotate(cam.tilt_deg)
        .post_translate(cam.pivot_x, cam.pivot_y)
        .post_scale(output_scale, output_scale)
}

pub fn write_wav_i16(path: &Path, sample_rate: u32, channels: u16, samples: &[i16]) -> Result<()> {
    let data_bytes = (samples.len() * 2) as u32;
    let byte_rate = sample_rate * (channels as u32) * 2;
    let block_align = channels * 2;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&channels.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&byte_rate.to_le_bytes());
    buf.extend_from_slice(&block_align.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(path, buf)?;
    Ok(())
}
