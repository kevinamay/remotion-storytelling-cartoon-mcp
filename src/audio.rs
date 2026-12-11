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
        "Maret dua ribu enam. Di Porong, Sidoarjo, pengeboran gas Sumur Banjar Panji Satu dimulai. Padahal, sudah ada peringatan keras agar pipa pengaman casing segera dipasang di kedalaman delapan ribu lima ratus kaki. Tapi peringatan itu diabaikan. Pengeboran tetap dipaksa menembus lebih dari sembilan ribu dua ratus kaki, tanpa pelindung. Sampai akhirnya terjadi letupan gas dari bawah tanah. Dan tepat pada malam dua puluh sembilan Mei dua ribu enam, lumpur panas pun menyembur, hanya seratus lima puluh meter dari lokasi sumur.",
    ),
    (
        "submerged_districts",
        "3 Kecamatan & 60.000+ Warga Tenggelam (2006–2007)",
        "Awalnya dikira kecil. Ternyata, semburannya makin tak terkendali hingga memutus Tol Surabaya Gempol. Perlahan, tiga kecamatan tenggelam. Porong, Tanggulangin, dan Jabon. Rumah, pabrik, tempat ibadah, sampai dua puluh tiga sekolah hilang ditelan lumpur. Lebih dari enam puluh ribu warga terpaksa kehilangan tempat tinggal, dan lebih dari dua puluh nyawa ikut melayang.",
    ),
    (
        "law_and_bailout",
        "Fakta Ilmiah, SP3 & Utang Negara (2007–2019)",
        "Pihak Lapindo sempat mengklaim pemicunya adalah gempa Yogyakarta. Tapi mayoritas ahli geologi dunia dan jurnal Nature Geoscience justru menyimpulkan sebaliknya: ini dipicu kesalahan teknis pengeboran. Ironisnya, pada Agustus dua ribu sembilan, kasus pidananya dihentikan lewat SP3. Sementara ganti rugi warga terus tersendat, sampai negara menalangi tujuh ratus tujuh puluh tiga miliar rupiah. Utang yang membengkak menembus dua triliun rupiah, dan bertahun-tahun belum juga dilunasi.",
    ),
    (
        "two_decades_2026",
        "20 Tahun Berlalu: Luka Sidoarjo (29 Mei 2026)",
        "Tepat dua puluh sembilan Mei dua ribu dua puluh enam, tragedi ini genap dua puluh tahun. Lumpur masih mengalir. Tanggul masih rawan rembes, air sumur warga masih tercemar, dan sebagian korban masih menunggu hak ganti rugi. Di balik endapannya, riset memang menemukan potensi litium dan logam tanah jarang. Tapi bagi warga Sidoarjo, keadilan dan luka dua dekade ini, hingga hari ini, tak pernah benar-benar selesai.",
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

    // Exact golden conversational storytelling prompt (anti-newsreader, warm, intimate, expressive!)
    let prompt = format!(
        "Bacakan kisah dokumenter pendek berikut dengan suara narator perempuan Indonesia yang hangat, \
         tenang, ekspresif, dan penuh penghayatan—seperti pencerita kisah nyata atau dokumenter sains pendek yang memikat. \
         Jangan terdengar seperti iklan, robot, atau pembaca berita yang kaku. \
         Gunakan artikulasi bahasa Indonesia asli yang sangat halus dan jernih, jeda dramatis yang terasa alami di setiap titik dan koma, \
         sedikit menegangkan di bagian pengeboran dan semburan, lalu melambat hangat dan menyentuh di bagian akhir:\n\n{full_narration}"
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

    // Lossless trim of leading/trailing dead air only (NEVER apply tanh/EQ to Gemini output)
    pcm_i16 = trim_clean_edges(&pcm_i16, 24_000);
    let duration_sec = pcm_i16.len() as f64 / 24_000.0;
    let fps: u32 = 30;
    let duration_in_frames = (duration_sec * fps as f64).ceil() as u32;

    let tmp_vo_wav = public_dir.join("_vo_raw_tmp.wav");
    write_wav_i16(&tmp_vo_wav, 24_000, 1, &pcm_i16)?;

    // Encode crisp 44.1kHz normalized MP3 via FFmpeg loudnorm
    let vo_mp3 = public_dir.join("lapindo-vo.mp3");
    let status = Command::new(&ffmpeg)
        .args([
            "-y",
            "-i",
            tmp_vo_wav.to_str().unwrap_or(""),
            "-ar",
            "44100",
            "-af",
            "loudnorm=I=-15:TP=-1.5:LRA=11",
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

    // Align 1-word cues against real waveform speech islands
    let islands = detect_speech_islands(&pcm_i16, 24_000);
    let (scenes, words) = build_aligned_cues(&islands, duration_sec, fps);

    // Synthesize Multi-Mood Cinematic Piano & Suspense BGM in pure Rust
    let bgm_wav = public_dir.join("_bgm_tmp.wav");
    let bgm_samples = synth_multi_mood_bgm(duration_sec, &scenes, 44_100);
    write_wav_i16(&bgm_wav, 44_100, 2, &bgm_samples)?;
    let bgm_mp3 = public_dir.join("lapindo-bgm.mp3");
    Command::new(&ffmpeg)
        .args([
            "-y",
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

    // Synthesize Synced Foley SFX in pure Rust
    let sfx_wav = public_dir.join("_sfx_tmp.wav");
    let sfx_samples = synth_foley_sfx(duration_sec, &scenes, 44_100);
    write_wav_i16(&sfx_wav, 44_100, 2, &sfx_samples)?;
    let sfx_mp3 = public_dir.join("lapindo-sfx.mp3");
    Command::new(&ffmpeg)
        .args([
            "-y",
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

fn trim_clean_edges(samples: &[i16], sr: usize) -> Vec<i16> {
    let thresh: i32 = 220;
    let first = samples
        .iter()
        .position(|&s| (s as i32).abs() > thresh)
        .unwrap_or(0);
    let last = samples
        .iter()
        .rposition(|&s| (s as i32).abs() > thresh)
        .unwrap_or(samples.len().saturating_sub(1));
    let pad_start = (sr / 4).min(first);
    let start = first.saturating_sub(pad_start);
    let end = (last + sr / 2).min(samples.len());
    samples[start..end].to_vec()
}

fn detect_speech_islands(samples: &[i16], sr: usize) -> Vec<(f64, f64)> {
    let win = sr / 50; // 20ms windows
    let mut active = Vec::new();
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
            islands.push((start_idx as f64 * 0.02, i as f64 * 0.02));
        }
    }
    if in_seg {
        islands.push((start_idx as f64 * 0.02, active.len() as f64 * 0.02));
    }
    // Merge very short gaps (< 140ms)
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (s, e) in islands {
        if let Some(last) = merged.last_mut() {
            if s - last.1 < 0.14 {
                last.1 = e;
                continue;
            }
        }
        if e - s >= 0.08 {
            merged.push((s, e));
        }
    }
    merged
}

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

    let mut all_tokens: Vec<(usize, String, f64)> = Vec::new();
    for (scene_idx, (_, _, text)) in STORY_SCENES.iter().enumerate() {
        for raw in text.split_whitespace() {
            let clean = raw.trim_matches(|c: char| matches!(c, '.' | ',' | '!' | '?' | ':'));
            if !clean.is_empty() {
                let vowels = clean
                    .to_lowercase()
                    .chars()
                    .filter(|c| matches!(c, 'a' | 'i' | 'u' | 'e' | 'o'))
                    .count() as f64;
                let mut w = (vowels * 1.15 + clean.chars().count() as f64 * 0.35).max(1.4);
                if raw.ends_with(['.', '!', '?']) {
                    w += 0.6;
                } else if raw.ends_with([',', ':']) {
                    w += 0.3;
                }
                all_tokens.push((scene_idx, clean.to_string(), w));
            }
        }
    }

    let total_weight: f64 = all_tokens.iter().map(|(_, _, w)| *w).sum();
    let active_total: f64 = islands.iter().map(|(s, e)| e - s).sum::<f64>().max(1.0);
    let speech_start = islands.first().map(|(s, _)| *s).unwrap_or(0.3);

    // Map each word proportionally across active speech time using Indonesian vowel-syllable weight
    let mut words = Vec::with_capacity(all_tokens.len());
    let mut acc_speech = 0.0_f64;
    for (scene_idx, word, weight) in &all_tokens {
        let dur = (*weight / total_weight) * active_total;
        let start_sec = map_speech_time(islands, acc_speech, speech_start, duration_sec);
        acc_speech += dur;
        let end_sec = map_speech_time(islands, acc_speech, speech_start, duration_sec);
        let hl = highlight_words.contains(word.to_lowercase().as_str());
        words.push(WordCue {
            word: word.clone(),
            scene_index: *scene_idx,
            start_sec: (start_sec * 1000.0).round() / 1000.0,
            end_sec: (end_sec * 1000.0).round() / 1000.0,
            start_frame: (start_sec * fps as f64).round() as u32,
            end_frame: (end_sec * fps as f64).round() as u32,
            highlight: hl,
        });
    }

    // Close tiny gaps between consecutive words for steady captions
    for i in 0..words.len().saturating_sub(1) {
        let next_s = words[i + 1].start_sec;
        let next_f = words[i + 1].start_frame;
        words[i].end_sec = next_s;
        words[i].end_frame = next_f;
    }

    let mut scenes = Vec::new();
    for (idx, (id, title, _)) in STORY_SCENES.iter().enumerate() {
        let start_sec = if idx == 0 {
            0.0
        } else {
            words
                .iter()
                .find(|w| w.scene_index == idx)
                .map(|w| w.start_sec)
                .unwrap_or(duration_sec * (idx as f64 / 4.0))
        };
        let end_sec = if idx == 3 {
            duration_sec
        } else {
            words
                .iter()
                .find(|w| w.scene_index == idx + 1)
                .map(|w| w.start_sec)
                .unwrap_or(duration_sec * ((idx + 1) as f64 / 4.0))
        };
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
