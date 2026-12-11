use crate::cues::{SceneCue, StoryCues, WordCue};
use crate::ffmpeg_util::find_binary;
use crate::renderer::write_wav_i16;
use anyhow::{anyhow, Context, Result};
use base64::Engine as _;
use serde_json::json;
use std::collections::HashSet;
use std::env;
use std::f64::consts::PI;
use std::fs;
use std::io::Write as IoWrite;
use std::path::Path;
use std::process::{Command, Stdio};

const GEMINI_MODEL: &str = "gemini-2.5-flash-preview-tts";
const GEMINI_VOICE: &str = "Aoede";

const STORY_SCENES: [(&str, &str, &str); 4] = [
    (
        "drilling_bjp1",
        "Sumur Banjar Panji-1 (Maret–29 Mei 2006)",
        "Maret dua ribu enam. Di Porong, Sidoarjo, pengeboran gas Sumur Banjar Panji Satu dimulai. Padahal, sudah ada peringatan keras. Di kedalaman delapan ribu lima ratus kaki, pipa pengaman casing wajib dipasang. Tapi, peringatan itu diabaikan. Pengeboran tetap dipaksa menembus lebih dari sembilan ribu dua ratus kaki, tanpa pelindung. Sampai akhirnya, terjadi letupan gas dari bawah tanah. Dan tepat pada malam dua puluh sembilan Mei dua ribu enam, lumpur panas pun menyembur. Hanya seratus lima puluh meter, dari lokasi sumur.",
    ),
    (
        "submerged_districts",
        "3 Kecamatan & 60.000+ Warga Tenggelam (2006–2007)",
        "Awalnya, dikira cuma semburan kecil. Ternyata, semburannya makin tak terkendali, hingga memutus Tol Surabaya Gempol. Perlahan, tiga kecamatan tenggelam. Porong, Tanggulangin, dan Jabon. Rumah, pabrik, tempat ibadah, sampai dua puluh tiga sekolah, hilang ditelan lumpur. Lebih dari enam puluh ribu warga kehilangan rumah. Dan lebih dari dua puluh nyawa, ikut melayang.",
    ),
    (
        "law_and_bailout",
        "Fakta Ilmiah, SP3 & Utang Negara (2007–2019)",
        "Pihak Lapindo sempat mengklaim, pemicunya adalah gempa Yogyakarta. Tapi mayoritas ahli geologi dunia, dan jurnal Nature Geoscience, menyimpulkan sebaliknya. Ini dipicu kesalahan teknis pengeboran. Ironisnya, pada Agustus dua ribu sembilan, kasus pidananya dihentikan lewat SP3. Sementara itu, ganti rugi warga terus tersendat. Negara akhirnya menalangi tujuh ratus tujuh puluh tiga miliar rupiah. Utang itu terus membengkak, menembus dua triliun rupiah, dan bertahun-tahun belum juga dilunasi.",
    ),
    (
        "two_decades_2026",
        "20 Tahun Berlalu: Luka Sidoarjo (29 Mei 2026)",
        "Tepat dua puluh sembilan Mei dua ribu dua puluh enam, tragedi ini genap dua puluh tahun. Lumpur, masih terus mengalir. Tanggul masih rawan rembes. Air sumur warga masih tercemar. Dan sebagian korban, masih menunggu hak ganti rugi. Di balik endapannya, riset memang menemukan potensi litium, dan logam tanah jarang. Tapi bagi warga Sidoarjo, keadilan dan luka dua dekade ini, hingga hari ini, tak pernah benar-benar selesai.",
    ),
];

/// Loads `GEMINI_API_KEY` from process env or `.env` file in project root.
pub fn load_gemini_api_key(project_root: &Path) -> Result<String> {
    if let Ok(v) = env::var("GEMINI_API_KEY") {
        if !v.trim().is_empty() {
            return Ok(v.trim().to_string());
        }
    }
    let env_path = project_root.join(".env");
    if env_path.is_file() {
        let content = fs::read_to_string(&env_path)?;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with('#') || !trimmed.contains('=') {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                if k.trim() == "GEMINI_API_KEY" {
                    let cleaned = v.trim().trim_matches('"').trim_matches('\'').to_string();
                    if !cleaned.is_empty() {
                        return Ok(cleaned);
                    }
                }
            }
        }
    }
    Err(anyhow!(
        "GEMINI_API_KEY not found in environment or {}",
        env_path.display()
    ))
}

/// Generates dramatic Indonesian female voiceover (`gemini:Aoede`, pure Indonesian prompt, lossless chain),
/// aligns word cues from WAV RMS speech islands, and synthesizes multi-mood BGM + synced foley SFX in pure Rust!
pub fn generate_all_lapindo_audio(
    project_root: &Path,
    public_dir: &Path,
    cues_path: &Path,
) -> Result<StoryCues> {
    fs::create_dir_all(public_dir)?;
    let api_key = load_gemini_api_key(project_root)?;
    let ffmpeg = find_binary("ffmpeg")?;

    let full_narration: String = STORY_SCENES
        .iter()
        .map(|(_, _, text)| *text)
        .collect::<Vec<_>>()
        .join(" ");

    // Exact 0b2202e warm, soft, slow, intimate storytelling prompt (anti-newsreader, deep gentle tone!)
    let prompt = format!(
        "Bacakan kisah dokumenter pendek berikut dengan suara narator perempuan Indonesia yang sangat hangat, \
         lembut, pelan, tenang, ekspresif, dan penuh penghayatan—seperti pencerita kisah nyata yang akrab di malam hari \
         atau dokumenter sains pendek yang memikat. \
         Jangan terdengar seperti iklan, robot, atau pembaca berita yang kaku maupun terburu-buru. \
         Jaga tempo bicara tetap santai dan bernapas alami dengan jeda dramatis yang tenang di setiap titik dan koma, \
         artikulasi bahasa Indonesia asli yang sangat halus, jernih, dan tegas pada setiap angka (terutama 'tiga', 'dua', 'delapan', 'sembilan'), \
         sedikit menegangkan di bagian semburan dan tekanan bumi, lalu melambat hangat dan menyentuh di bagian akhir:\n\n{full_narration}"
    );

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{GEMINI_MODEL}:generateContent"
    );
    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": {
                        "voiceName": GEMINI_VOICE
                    }
                }
            }
        }
    });
    let payload_bytes = serde_json::to_vec(&body)?;
    let tmp_req = public_dir.join("_gemini_req_tmp.json");
    fs::write(&tmp_req, &payload_bytes)?;

    eprintln!("Calling Gemini 2.5 Flash Native Audio TTS ({GEMINI_VOICE})...");
    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let mut child = Command::new(curl_bin)
        .args([
            "-sS",
            "--fail-with-body",
            "-X",
            "POST",
            "-K",
            "-",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            &format!("@{}", tmp_req.display()),
            &url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Failed to spawn curl for Gemini TTS")?;

    if let Some(mut stdin) = child.stdin.take() {
        // Pass API key header via stdin config so it never appears in process args
        writeln!(stdin, "header = \"x-goog-api-key: {api_key}\"")?;
    }
    let output = child.wait_with_output()?;
    let _ = fs::remove_file(&tmp_req);
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(anyhow!("Gemini TTS HTTP error: {stderr} {stdout}"));
    }

    let resp: serde_json::Value =
        serde_json::from_slice(&output.stdout).context("Failed to parse Gemini TTS JSON")?;

    let b64_audio = resp["candidates"][0]["content"]["parts"][0]["inlineData"]["data"]
        .as_str()
        .ok_or_else(|| anyhow!("No inlineData audio found in Gemini response"))?;
    let raw_pcm_bytes = base64::engine::general_purpose::STANDARD
        .decode(b64_audio)
        .context("Base64 decode failed for Gemini PCM")?;

    // Gemini Native Audio returns 24kHz mono signed 16-bit LE PCM
    let mut pcm_i16: Vec<i16> = raw_pcm_bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();

    // Lossless trim of dead air + 0b2202e's exact 450ms warm lead-in & 1.4s poignant outro tail
    let trimmed = trim_clean_edges(&pcm_i16, 24_000);
    let mut padded = Vec::with_capacity(trimmed.len() + 24_000 * 2);
    padded.resize(24_000 * 45 / 100, 0_i16); // 450ms lead-in
    padded.extend_from_slice(&trimmed);
    padded.resize(padded.len() + 24_000 * 14 / 10, 0_i16); // 1.4s outro breathing tail
    pcm_i16 = padded;

    let duration_sec = pcm_i16.len() as f64 / 24_000.0;
    let fps: u32 = 30;
    let duration_in_frames = (duration_sec * fps as f64).ceil() as u32;

    let tmp_vo_wav = public_dir.join("_vo_raw_tmp.wav");
    write_wav_i16(&tmp_vo_wav, 24_000, 1, &pcm_i16)?;

    // Exact 0b2202e warm stereo mastering: 44.1kHz, 2-channel stereo, loudnorm LRA=9, 192k MP3!
    let vo_mp3 = public_dir.join("lapindo-vo.mp3");
    let status = Command::new(&ffmpeg)
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            tmp_vo_wav.to_str().unwrap_or(""),
            "-af",
            "loudnorm=I=-15:TP=-1.5:LRA=9",
            "-ar",
            "44100",
            "-ac",
            "2",
            "-c:a",
            "libmp3lame",
            "-b:a",
            "192k",
            vo_mp3.to_str().unwrap_or(""),
        ])
        .status()?;
    let _ = fs::remove_file(&tmp_vo_wav);
    if !status.success() {
        return Err(anyhow!("FFmpeg loudnorm failed on lapindo-vo.mp3"));
    }

    // Align 1-word cues against real 10ms waveform speech islands using DP clause alignment
    let islands = detect_speech_islands(&pcm_i16, 24_000);
    let (scenes, words) = build_aligned_cues(&islands, duration_sec, fps);

    // Synthesize Multi-Mood Cinematic Piano & Suspense BGM + Synced Foley SFX in pure Rust
    synth_bgm_and_sfx(&ffmpeg, public_dir, duration_sec, &scenes)?;

    let cues = StoryCues {
        voice: format!("gemini:{GEMINI_VOICE}"),
        fps,
        duration_sec: (duration_sec * 1000.0).round() / 1000.0,
        duration_in_frames,
        audio_file: "lapindo-vo.mp3".to_string(),
        bgm_file: "lapindo-bgm.mp3".to_string(),
        sfx_file: "lapindo-sfx.mp3".to_string(),
        speech_islands_count: islands.len(),
        scenes,
        words,
    };
    cues.save(cues_path)?;
    Ok(cues)
}

/// Re-aligns `data/lapindo-cues.json` (and re-synthesizes BGM & SFX scene transitions) directly
/// from the existing `public/lapindo-vo.mp3` waveform without re-calling Gemini TTS.
pub fn realign_existing_lapindo_audio(public_dir: &Path, cues_path: &Path) -> Result<StoryCues> {
    let ffmpeg = find_binary("ffmpeg")?;
    let vo_mp3 = public_dir.join("lapindo-vo.mp3");
    if !vo_mp3.is_file() {
        return Err(anyhow!("Voiceover MP3 not found: {}", vo_mp3.display()));
    }

    // Decode existing lapindo-vo.mp3 to 16kHz mono s16le WAV in memory for 10ms RMS speech detection
    let sr: usize = 16_000;
    let out = Command::new(&ffmpeg)
        .args([
            "-v",
            "error",
            "-i",
            vo_mp3.to_str().unwrap_or(""),
            "-ac",
            "1",
            "-ar",
            "16000",
            "-f",
            "wav",
            "-",
        ])
        .output()
        .context("Failed to decode lapindo-vo.mp3 via FFmpeg")?;
    if !out.status.success() {
        return Err(anyhow!(
            "FFmpeg decode failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    let raw = &out.stdout;
    let data_pos = raw
        .windows(4)
        .position(|w| w == b"data")
        .ok_or_else(|| anyhow!("Missing WAV data chunk when decoding lapindo-vo.mp3"))?;
    let pcm_bytes = &raw[data_pos + 8..];
    let pcm_i16: Vec<i16> = pcm_bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();

    let duration_sec = pcm_i16.len() as f64 / sr as f64;
    let fps: u32 = 30;
    let duration_in_frames = (duration_sec * fps as f64).ceil() as u32;

    let islands = detect_speech_islands(&pcm_i16, sr);
    let (scenes, words) = build_aligned_cues(&islands, duration_sec, fps);

    // Keep BGM chord changes & foley SFX locked to the exact real scene boundaries!
    synth_bgm_and_sfx(&ffmpeg, public_dir, duration_sec, &scenes)?;

    let cues = StoryCues {
        voice: format!("gemini:{GEMINI_VOICE}"),
        fps,
        duration_sec: (duration_sec * 1000.0).round() / 1000.0,
        duration_in_frames,
        audio_file: "lapindo-vo.mp3".to_string(),
        bgm_file: "lapindo-bgm.mp3".to_string(),
        sfx_file: "lapindo-sfx.mp3".to_string(),
        speech_islands_count: islands.len(),
        scenes,
        words,
    };
    cues.save(cues_path)?;
    Ok(cues)
}

fn synth_bgm_and_sfx(
    ffmpeg: &Path,
    public_dir: &Path,
    duration_sec: f64,
    scenes: &[SceneCue],
) -> Result<()> {
    let bgm_wav = public_dir.join("_bgm_tmp.wav");
    let bgm_samples = synth_multi_mood_bgm(duration_sec, scenes, 44_100);
    write_wav_i16(&bgm_wav, 44_100, 2, &bgm_samples)?;
    let bgm_mp3 = public_dir.join("lapindo-bgm.mp3");
    let st_bgm = Command::new(ffmpeg)
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            bgm_wav.to_str().unwrap_or(""),
            "-c:a",
            "libmp3lame",
            "-b:a",
            "160k",
            bgm_mp3.to_str().unwrap_or(""),
        ])
        .status()?;
    let _ = fs::remove_file(&bgm_wav);
    if !st_bgm.success() {
        return Err(anyhow!("FFmpeg failed encoding lapindo-bgm.mp3"));
    }

    let sfx_wav = public_dir.join("_sfx_tmp.wav");
    let sfx_samples = synth_foley_sfx(duration_sec, scenes, 44_100);
    write_wav_i16(&sfx_wav, 44_100, 2, &sfx_samples)?;
    let sfx_mp3 = public_dir.join("lapindo-sfx.mp3");
    let st_sfx = Command::new(ffmpeg)
        .args([
            "-y",
            "-v",
            "error",
            "-i",
            sfx_wav.to_str().unwrap_or(""),
            "-c:a",
            "libmp3lame",
            "-b:a",
            "160k",
            sfx_mp3.to_str().unwrap_or(""),
        ])
        .status()?;
    let _ = fs::remove_file(&sfx_wav);
    if !st_sfx.success() {
        return Err(anyhow!("FFmpeg failed encoding lapindo-sfx.mp3"));
    }
    Ok(())
}

fn trim_clean_edges(samples: &[i16], sr: usize) -> Vec<i16> {
    let thresh: i32 = 200;
    let first = samples
        .iter()
        .position(|&s| (s as i32).abs() > thresh)
        .unwrap_or(0);
    let last = samples
        .iter()
        .rposition(|&s| (s as i32).abs() > thresh)
        .unwrap_or(samples.len().saturating_sub(1));
    let pad = (sr * 35 / 1000).min(first);
    let start = first.saturating_sub(pad);
    let end = (last + sr * 35 / 1000).min(samples.len());
    let mut out = samples[start..end].to_vec();
    let fade = (sr * 8 / 1000).min(out.len() / 4);
    for i in 0..fade {
        let g = i as f64 / fade as f64;
        out[i] = (out[i] as f64 * g).round() as i16;
        let ri = out.len() - 1 - i;
        out[ri] = (out[ri] as f64 * g).round() as i16;
    }
    out
}

fn detect_speech_islands(samples: &[i16], sr: usize) -> Vec<(f64, f64)> {
    let win = (sr / 100).max(1); // 10ms high-precision RMS windows
    let step_sec = win as f64 / sr as f64;
    let mut active = Vec::with_capacity(samples.len() / win + 1);
    for chunk in samples.chunks(win) {
        let sum_sq: f64 = chunk.iter().map(|&s| (s as f64) * (s as f64)).sum();
        let rms = (sum_sq / chunk.len().max(1) as f64).sqrt();
        active.push(rms > 320.0);
    }
    let mut islands = Vec::new();
    let mut in_seg = false;
    let mut start_idx = 0;
    for (i, &on) in active.iter().enumerate() {
        if on && !in_seg {
            in_seg = true;
            start_idx = i;
        } else if !on && in_seg {
            in_seg = false;
            islands.push((start_idx as f64 * step_sec, i as f64 * step_sec));
        }
    }
    if in_seg {
        islands.push((start_idx as f64 * step_sec, active.len() as f64 * step_sec));
    }
    // Merge micro-gaps inside words/plosive stops (< 180ms), preserving natural comma & sentence pauses
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (s, e) in islands {
        if let Some(last) = merged.last_mut() {
            if s - last.1 < 0.18 {
                last.1 = e;
                continue;
            }
        }
        if e - s >= 0.06 {
            merged.push((s, e));
        }
    }
    merged
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ClauseBreak {
    Comma,
    Sentence,
    SceneEnd,
}

struct ScriptClause {
    scene_index: usize,
    words: Vec<(String, f64)>,
    weight: f64,
    brk: ClauseBreak,
}

fn word_syllable_weight(clean: &str) -> f64 {
    let vowels = clean
        .to_lowercase()
        .chars()
        .filter(|c| matches!(c, 'a' | 'i' | 'u' | 'e' | 'o'))
        .count() as f64;
    // Acronyms like SP3 are spelled out ("es-pe-tiga")
    let extra = if clean.eq_ignore_ascii_case("sp3") {
        3.2
    } else {
        0.0
    };
    (vowels * 1.15 + clean.chars().count() as f64 * 0.32 + extra).max(1.35)
}

fn extract_clauses() -> Vec<ScriptClause> {
    let mut clauses = Vec::new();
    for (scene_idx, (_, _, text)) in STORY_SCENES.iter().enumerate() {
        let mut cur_words: Vec<(String, f64)> = Vec::new();
        let tokens: Vec<&str> = text.split_whitespace().collect();
        for (ti, raw) in tokens.iter().enumerate() {
            let clean = raw.trim_matches(|c: char| matches!(c, '.' | ',' | '!' | '?' | ':'));
            if !clean.is_empty() {
                cur_words.push((clean.to_string(), word_syllable_weight(clean)));
            }
            let is_last = ti + 1 == tokens.len();
            let ends_major = raw.ends_with(['.', '!', '?']);
            let ends_comma = raw.ends_with([',', ':']);
            if is_last || ends_major || ends_comma {
                if !cur_words.is_empty() {
                    let weight = cur_words.iter().map(|(_, w)| *w).sum();
                    let brk = if is_last {
                        ClauseBreak::SceneEnd
                    } else if ends_major {
                        ClauseBreak::Sentence
                    } else {
                        ClauseBreak::Comma
                    };
                    clauses.push(ScriptClause {
                        scene_index: scene_idx,
                        words: std::mem::take(&mut cur_words),
                        weight,
                        brk,
                    });
                }
            }
        }
    }
    clauses
}

/// Aligns script clauses to real waveform speech islands via Dynamic Programming so captions stay
/// locked to the narrator's exact voice onset and pauses across the entire video (zero drift!).
fn build_aligned_cues(
    islands: &[(f64, f64)],
    duration_sec: f64,
    fps: u32,
) -> (Vec<SceneCue>, Vec<WordCue>) {
    let highlight_words: HashSet<&str> = [
        "lapindo", "pengeboran", "banjar", "panji", "casing", "pelindung", "letupan", "gas",
        "mei", "lumpur", "panas", "menyembur", "tol", "surabaya", "gempol", "porong",
        "tanggulangin", "jabon", "tenggelam", "sekolah", "enam", "puluh", "ribu", "nyawa",
        "nature", "geoscience", "kesalahan", "teknis", "sp3", "dihentikan", "dana", "talangan",
        "miliar", "triliun", "dilunasi", "dua", "tahun", "rembes", "tercemar", "ganti", "rugi",
        "litium", "tanah", "jarang", "keadilan", "selesai",
    ]
    .into_iter()
    .collect();

    let clauses = extract_clauses();
    let c_len = clauses.len();
    let m_len = islands.len();

    let total_weight: f64 = clauses.iter().map(|c| c.weight).sum::<f64>().max(1.0);
    let active_total: f64 = islands.iter().map(|(s, e)| e - s).sum::<f64>().max(1.0);
    let sec_per_weight = active_total / total_weight;

    // Helper: silence gap right AFTER island index `last_m`
    let gap_after = |last_m: usize| -> f64 {
        if last_m + 1 < m_len {
            (islands[last_m + 1].0 - islands[last_m].1).max(0.0)
        } else {
            1.2 // end of narration
        }
    };

    let boundary_cost = |brk: ClauseBreak, gap: f64, is_final: bool| -> f64 {
        if is_final {
            return 0.0;
        }
        match brk {
            ClauseBreak::SceneEnd => {
                if gap >= 0.85 {
                    -1.2
                } else if gap >= 0.60 {
                    0.0
                } else {
                    4.5
                }
            }
            ClauseBreak::Sentence => {
                if gap >= 0.70 {
                    -0.7
                } else if gap >= 0.28 {
                    0.1
                } else {
                    2.5
                }
            }
            ClauseBreak::Comma => {
                if gap >= 0.85 {
                    2.8 // commas should not steal a big full-sentence breath pause
                } else if gap >= 0.18 {
                    -0.25
                } else {
                    0.4
                }
            }
        }
    };

    let dur_cost = |weight: f64, actual_dur: f64| -> f64 {
        let exp = (weight * sec_per_weight).max(0.28);
        let rel = (actual_dur - exp) / exp.max(0.40);
        rel * rel * 2.4 + (actual_dur - exp).abs() * 1.4
    };

    // DP table: dp[i][j] = min cost to align clauses[0..i] with islands[0..j]
    let inf = 1e12_f64;
    let mut dp = vec![vec![inf; m_len + 1]; c_len + 1];
    let mut back: Vec<Vec<Option<(usize, usize)>>> = vec![vec![None; m_len + 1]; c_len + 1];
    dp[0][0] = 0.0;

    for i in 0..c_len {
        for j in 0..m_len {
            let cur = dp[i][j];
            if cur >= inf * 0.5 {
                continue;
            }
            let cl = &clauses[i];

            // Transition 1: 1 clause -> 1 island
            {
                let d_act = islands[j].1 - islands[j].0;
                let cost = cur
                    + dur_cost(cl.weight, d_act)
                    + boundary_cost(cl.brk, gap_after(j), i + 1 == c_len);
                if cost < dp[i + 1][j + 1] {
                    dp[i + 1][j + 1] = cost;
                    back[i + 1][j + 1] = Some((1, 1));
                }
            }

            // Transition 2: 2 clauses -> 1 island (only when speaker didn't pause at a comma)
            if i + 1 < c_len
                && cl.brk == ClauseBreak::Comma
                && cl.scene_index == clauses[i + 1].scene_index
            {
                let cl2 = &clauses[i + 1];
                let d_act = islands[j].1 - islands[j].0;
                let cost = cur
                    + 0.35
                    + dur_cost(cl.weight + cl2.weight, d_act)
                    + boundary_cost(cl2.brk, gap_after(j), i + 2 == c_len);
                if cost < dp[i + 2][j + 1] {
                    dp[i + 2][j + 1] = cost;
                    back[i + 2][j + 1] = Some((2, 1));
                }
            }

            // Transition 3: 1 multi-word clause -> 2 islands (dramatic mid-clause breath pause)
            if j + 1 < m_len && cl.words.len() >= 2 {
                let mid_gap = (islands[j + 1].0 - islands[j].1).max(0.0);
                let d_act = (islands[j].1 - islands[j].0) + (islands[j + 1].1 - islands[j + 1].0);
                let split_pen = if mid_gap > 0.55 { 5.0 } else { 0.55 };
                let cost = cur
                    + split_pen
                    + dur_cost(cl.weight, d_act)
                    + boundary_cost(cl.brk, gap_after(j + 1), i + 1 == c_len);
                if cost < dp[i + 1][j + 2] {
                    dp[i + 1][j + 2] = cost;
                    back[i + 1][j + 2] = Some((1, 2));
                }
            }
        }
    }

    // Reconstruct optimal clause-to-island spans (fallback to global proportional if DP unreachable)
    let mut words: Vec<WordCue> = Vec::new();
    if dp[c_len][m_len] < inf * 0.5 {
        let mut steps: Vec<(usize, usize, usize, usize)> = Vec::new();
        let (mut ci, mut mi) = (c_len, m_len);
        while ci > 0 && mi > 0 {
            if let Some((dc, dm)) = back[ci][mi] {
                steps.push((ci - dc, ci, mi - dm, mi));
                ci -= dc;
                mi -= dm;
            } else {
                break;
            }
        }
        steps.reverse();

        for (c0, c1, m0, m1) in steps {
            let span_islands = &islands[m0..m1];
            let span_active: f64 = span_islands.iter().map(|(s, e)| e - s).sum::<f64>().max(0.05);
            let span_start = span_islands[0].0;
            let span_end = span_islands[span_islands.len() - 1].1;
            let span_weight: f64 = clauses[c0..c1].iter().map(|c| c.weight).sum::<f64>().max(0.1);

            let mut acc = 0.0_f64;
            let mut span_word_indices: Vec<usize> = Vec::new();
            for cl in &clauses[c0..c1] {
                for (w_txt, w_wt) in &cl.words {
                    let dur = (*w_wt / span_weight) * span_active;
                    let start_sec = map_speech_time(span_islands, acc, span_start, span_end);
                    acc += dur;
                    let end_sec = map_speech_time(span_islands, acc, span_start, span_end);
                    let hl = highlight_words.contains(w_txt.to_lowercase().as_str());
                    span_word_indices.push(words.len());
                    words.push(WordCue {
                        word: w_txt.clone(),
                        scene_index: cl.scene_index,
                        start_sec: (start_sec * 1000.0).round() / 1000.0,
                        end_sec: (end_sec * 1000.0).round() / 1000.0,
                        start_frame: (start_sec * fps as f64).round() as u32,
                        end_frame: (end_sec * fps as f64).round() as u32,
                        highlight: hl,
                    });
                }
            }
            // Close tiny micro-gaps inside the same spoken phrase for smooth flow
            for pair in span_word_indices.windows(2) {
                let a = pair[0];
                let b = pair[1];
                if words[b].start_sec - words[a].end_sec < 0.22 {
                    words[a].end_sec = words[b].start_sec;
                    words[a].end_frame = words[b].start_frame;
                }
            }
        }
    } else {
        // Safe fallback if islands count differs dramatically
        let speech_start = islands.first().map(|(s, _)| *s).unwrap_or(0.3);
        let mut acc = 0.0_f64;
        for cl in &clauses {
            for (w_txt, w_wt) in &cl.words {
                let dur = (*w_wt / total_weight) * active_total;
                let start_sec = map_speech_time(islands, acc, speech_start, duration_sec);
                acc += dur;
                let end_sec = map_speech_time(islands, acc, speech_start, duration_sec);
                let hl = highlight_words.contains(w_txt.to_lowercase().as_str());
                words.push(WordCue {
                    word: w_txt.clone(),
                    scene_index: cl.scene_index,
                    start_sec: (start_sec * 1000.0).round() / 1000.0,
                    end_sec: (end_sec * 1000.0).round() / 1000.0,
                    start_frame: (start_sec * fps as f64).round() as u32,
                    end_frame: (end_sec * fps as f64).round() as u32,
                    highlight: hl,
                });
            }
        }
    }

    // Between spoken phrases separated by a real breath pause: gently linger the last spoken word
    // for up to 140ms, then stay blank during the pause so the NEXT word never enters early!
    for i in 0..words.len().saturating_sub(1) {
        let gap = words[i + 1].start_sec - words[i].end_sec;
        if gap <= 0.22 {
            words[i].end_sec = words[i + 1].start_sec;
            words[i].end_frame = words[i + 1].start_frame;
        } else {
            let linger = (words[i].end_sec + 0.14).min(words[i + 1].start_sec - 0.06);
            words[i].end_sec = (linger * 1000.0).round() / 1000.0;
            words[i].end_frame = (linger * fps as f64).round() as u32;
        }
    }
    if let Some(last) = words.last_mut() {
        let linger = (last.end_sec + 0.25).min(duration_sec);
        last.end_sec = (linger * 1000.0).round() / 1000.0;
        last.end_frame = (linger * fps as f64).round() as u32;
    }

    // Place scene cuts right in the calm breath pause just before the first word of each new Act!
    let mut scenes = Vec::new();
    let mut boundaries = [0.0_f64; 5];
    boundaries[0] = 0.0;
    boundaries[4] = duration_sec;
    for idx in 1..4 {
        let first_w = words.iter().find(|w| w.scene_index == idx).map(|w| w.start_sec);
        let prev_w_end = words
            .iter()
            .rev()
            .find(|w| w.scene_index == idx - 1)
            .map(|w| w.end_sec);
        boundaries[idx] = match (prev_w_end, first_w) {
            (Some(pe), Some(fs)) if fs > pe => pe + (fs - pe) * 0.55,
            (_, Some(fs)) => fs,
            _ => duration_sec * (idx as f64 / 4.0),
        };
    }

    for (idx, (id, title, _)) in STORY_SCENES.iter().enumerate() {
        let start_sec = boundaries[idx];
        let end_sec = boundaries[idx + 1];
        scenes.push(SceneCue {
            index: idx,
            id: (*id).to_string(),
            title: (*title).to_string(),
            start_sec: (start_sec * 1000.0).round() / 1000.0,
            end_sec: (end_sec * 1000.0).round() / 1000.0,
            start_frame: (start_sec * fps as f64).round() as u32,
            end_frame: (end_sec * fps as f64).round() as u32,
        });
    }

    (scenes, words)
}

fn map_speech_time(islands: &[(f64, f64)], speech_offset: f64, fallback_start: f64, max_t: f64) -> f64 {
    if islands.is_empty() {
        return (fallback_start + speech_offset).min(max_t);
    }
    let mut rem = speech_offset;
    for &(s, e) in islands {
        let len = e - s;
        if rem <= len {
            return (s + rem).min(max_t);
        }
        rem -= len;
    }
    islands.last().map(|(_, e)| *e).unwrap_or(max_t).min(max_t)
}

/// Pure-Rust multi-mood D-minor cinematic piano & suspense drone score.
fn synth_multi_mood_bgm(duration_sec: f64, scenes: &[SceneCue], sr: usize) -> Vec<i16> {
    let n = (duration_sec * sr as f64).ceil() as usize;
    let mut out = vec![0.0_f64; n * 2];

    let chords: [[f64; 4]; 4] = [
        [146.83, 220.00, 261.63, 349.23], // Dm7 (warm cinematic opening)
        [116.54, 174.61, 220.00, 293.66], // Bbmaj7 (rising tension)
        [196.00, 233.08, 293.66, 349.23], // Gm7 (somber investigation/law)
        [146.83, 220.00, 293.66, 329.63], // Dm9 (poignant emotional dusk)
    ];

    let s1 = scenes.get(1).map(|s| s.start_sec).unwrap_or(35.0);
    let s2 = scenes.get(2).map(|s| s.start_sec).unwrap_or(60.0);
    let s3 = scenes.get(3).map(|s| s.start_sec).unwrap_or(90.0);

    for i in 0..n {
        let t = i as f64 / sr as f64;
        let scene_idx = if t < s1 {
            0
        } else if t < s2 {
            1
        } else if t < s3 {
            2
        } else {
            3
        };
        let chord = chords[scene_idx];

        // Gentle warm felt-piano arpeggio + subtle atmospheric pad
        let beat_idx = ((t / 0.75) as usize) % 4;
        let beat_t = t % 0.75;
        let note_freq = chord[beat_idx] * 2.0;
        let piano_env = (1.0 - (-beat_t * 55.0).exp()) * (-beat_t * 3.1).exp();
        let piano = ((2.0 * PI * note_freq * t).sin() + 0.25 * (2.0 * PI * note_freq * 2.0 * t).sin())
            * 0.085
            * piano_env;

        let pad = (2.0 * PI * chord[0] * t).sin() * 0.11
            + (2.0 * PI * chord[1] * t).sin() * 0.06
            + (2.0 * PI * chord[2] * t).sin() * 0.04;

        // Subtle low cinematic pulse during Acts 1-2 eruption & tension
        let suspense = if scene_idx == 0 || scene_idx == 1 {
            let pulse_env = (-(t % 0.9) * 7.5).exp();
            (2.0 * PI * 55.0 * t).sin() * 0.10 * pulse_env
        } else {
            0.0
        };

        let fade_in = (t / 1.5).min(1.0);
        let fade_out = ((duration_sec - t) / 2.2).clamp(0.0, 1.0);
        let val = (piano + pad + suspense) * fade_in * fade_out;
        let stereo_diff = (2.0 * PI * 0.25 * t).sin() * 0.04;
        out[i * 2] = val * (1.0 + stereo_diff);
        out[i * 2 + 1] = val * (1.0 - stereo_diff);
    }

    out.into_iter()
        .map(|v| (v.clamp(-0.95, 0.95) * 32767.0) as i16)
        .collect()
}

/// Pure-Rust synced procedural foley SFX (earth tremor, crack boom, steam hiss, mud bubbles).
fn synth_foley_sfx(duration_sec: f64, scenes: &[SceneCue], sr: usize) -> Vec<i16> {
    let n = (duration_sec * sr as f64).ceil() as usize;
    let mut out = vec![0.0_f64; n * 2];

    let s1 = scenes.get(1).map(|s| s.start_sec).unwrap_or(15.4);
    let s2 = scenes.get(2).map(|s| s.start_sec).unwrap_or(34.9);
    let s3 = scenes.get(3).map(|s| s.start_sec).unwrap_or(52.5);

    let mut rng: u64 = 0x5EED_1A91_D006;
    let mut next_noise = || -> f64 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = ((rng >> 33) as f64) / (u32::MAX as f64);
        v * 2.0 - 1.0
    };

    let crack_t = (s1 - 3.6).max(8.0);
    for i in 0..n {
        let t = i as f64 / sr as f64;
        let mut s = 0.0_f64;

        // 1. Earth crack + mud burst near end of Scene 1
        if t >= crack_t && t < s1 + 1.5 {
            let dt = t - crack_t;
            let boom = (2.0 * PI * (48.0 - dt * 6.0).max(24.0) * dt).sin() * (-dt * 1.4).exp();
            let hiss = next_noise() * 0.18 * (dt / 1.2).min(1.0) * (-((dt - 1.4).max(0.0)) * 2.0).exp();
            s += boom * 0.42 + hiss;
        }

        // 2. Bubbling hot mud pops during Scene 2
        if t >= s1 && t < s2 {
            let pop_phase = t % 1.35;
            if pop_phase < 0.12 {
                let freq = 140.0 + pop_phase * 950.0;
                s += (2.0 * PI * freq * pop_phase).sin() * (-pop_phase * 26.0).exp() * 0.22;
            }
            s += next_noise() * 0.035; // gentle continuous steam hiss
        }

        // 3. Subsurface pressure riser into blowout during Scene 3
        if t >= s2 + 6.0 && t < s3 {
            let prog = ((t - (s2 + 6.0)) / (s3 - s2 - 6.0).max(1.0)).clamp(0.0, 1.0);
            let rumble = (2.0 * PI * (38.0 + prog * 34.0) * t).sin() * 0.25 * prog;
            s += rumble + next_noise() * 0.08 * prog;
        }

        // 4. Gentle dusk wind bed in Scene 4
        if t >= s3 {
            let wind_env = 0.5 + 0.5 * (2.0 * PI * 0.15 * t).sin();
            s += next_noise() * 0.025 * wind_env;
        }

        out[i * 2] = s;
        out[i * 2 + 1] = s;
    }

    out.into_iter()
        .map(|v| (v.clamp(-0.95, 0.95) * 32767.0) as i16)
        .collect()
}
