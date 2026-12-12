use crate::audio::{load_gemini_api_key, map_speech_time};
use crate::cues::{SceneCue, StoryCues, WordCue};
use crate::ffmpeg_util::find_binary;
use crate::renderer::write_wav_i16;
use anyhow::{anyhow, Context, Result};
use base64::Engine as _;
use serde_json::json;
use std::collections::HashSet;
use std::f64::consts::PI;
use std::fs;
use std::io::Write as IoWrite;
use std::path::Path;
use std::process::{Command, Stdio};

// Primary engine: ElevenLabs Eleven v3 (when ELEVENLABS_API_KEY is present in env or .env)
// Verified most natural conversational Indonesian female storyteller on Free Tier API:
// Laura (FGY2WhTYpPnrIDTdsKH5) with stability=0.0 (Creative) + language_code="id"
// Fallback: Gemini 2.5 Flash Preview TTS + Sulafat
const ELEVENLABS_DEFAULT_MODEL: &str = "eleven_v3";
const ELEVENLABS_DEFAULT_VOICE_ID: &str = "FGY2WhTYpPnrIDTdsKH5"; // Laura (female, Creative)
const PRIMARY_MODEL: &str = "gemini-2.5-flash-preview-tts";
const PRIMARY_VOICE: &str = "Sulafat";
const FALLBACK_MODEL: &str = "gemini-3.8-flash-tts";
const FALLBACK_VOICE: &str = "Aoede";

/// Expressive ElevenLabs v3 tagged version of the exact same 4 acts (tags are NOT shown in captions!)
const ACEH_ELEVENLABS_TAGGED: [&str; 4] = [
    "[warm, calm] Pagi Minggu, dua puluh enam Desember dua ribu empat itu, awalnya beneran tenang banget di Banda Aceh. Nggak ada satu pun dari kami yang nyangka semuanya bakal berubah dalam hitungan menit. [tense, surprised] Tepat jam tujuh lewat lima puluh delapan pagi, tiba-tiba bumi di bawah kakiku bergetar hebat! Awalnya aku kira cuma gempa biasa, tapi guncangannya makin kencang sampai dinding rumah retak dan kami susah berdiri. [serious] Belakangan baru aku tahu, itu gempa megathrust sembilan koma satu sampai sembilan koma tiga magnitudo di lepas pantai barat Sumatra. [urgent] Begitu reda, terdengar teriakan dari arah pesisir, air laut tiba-tiba surut jauh banget!",
    "[tense, fearful] Nggak lama setelah itu, suara gemuruh yang jauh lebih ngeri terdengar dari arah laut. Orang-orang langsung lari menjauh dari pantai sambil teriak, [shouting, panicked] \"AIR LAUT NAIK!!\" [urgent] Dari kejauhan kelihatan dinding air hitam pekat setinggi hampir tiga puluh meter melaju cepat menyapu kota. Tiga gelombang besar menghantam jam delapan empat puluh dua, delapan lima puluh tiga, sampai yang paling dahsyat jam sembilan lima belas pagi. Aku cuma bisa terus lari cari tempat tinggi. [somber, emotional] Pas air akhirnya surut, kota yang aku kenal nyaris rata sama tanah, tapi Masjid Raya Baiturrahman tetap berdiri utuh di tengah puing. Hampir dua ratus tiga puluh ribu jiwa melayang di empat belas negara, sekitar seratus tujuh puluh ribunya adalah saudara kami sendiri di Aceh.",
    "[reflective, sincere] Hari-hari pertama setelah tsunami itu rasanya sunyi sekaligus berat banget. Kami cari keluarga yang hilang di pengungsian. [warm] Tapi untungnya, kami nggak dibiarin sendirian. Relawan dan bantuan kemanusiaan terus berdatangan dari seluruh Indonesia sampai berbagai negara di dunia. [thoughtful, hopeful] Di balik luka paling dalam itu, ada satu hal besar yang nggak pernah aku duga: tragedi ini justru membuka jalan damai buat konflik puluhan tahun di tanah kami. Perundingan dimulai sejak Januari dua ribu lima, sampai akhirnya MoU Helsinki antara Pemerintah Republik Indonesia dan GAM resmi ditandatangani pada lima belas Agustus dua ribu lima.",
    "[warm, hopeful] Masuk tahun dua ribu enam, wajah Aceh pelan-pelan mulai bangkit lewat rehabilitasi dan rekonstruksi. Rumah baru dibangun, sekolah dan pasar hidup lagi. [reflective] Meski udah bangkit, kami milih buat nggak pernah lupa sejarah. Kapal PLTD Apung yang terhempas jauh ke tengah kota dibiarin tetap di tempatnya sebagai saksi bisu. Tanggal dua puluh tiga Februari dua ribu sembilan, Museum Tsunami Aceh rancangan Ridwan Kamil juga berdiri sebagai pengingat dan ruang edukasi bencana. [peaceful, heartfelt] Kini, lebih dari dua dekade sejak pagi Minggu kelabu itu, setiap dua puluh enam Desember aku selalu berhenti sejenak buat mendoakan mereka yang udah nggak ada, sambil menjaga damai yang begitu berharga sampai hari ini.",
];

/// Natural First-Person Spoken Indonesian Script (100% faithful to every historical fact & number,
/// phrased like a real survivor telling their story directly to a close friend!)
pub const ACEH_STORY_SCENES: [(&str, &str, &str); 4] = [
    (
        "morning_quake",
        "Pagi yang Berguncang (26 Desember 2004, 07.58 WIB)",
        "Pagi Minggu, dua puluh enam Desember dua ribu empat itu, awalnya beneran tenang banget di Banda Aceh. Nggak ada satu pun dari kami yang nyangka semuanya bakal berubah dalam hitungan menit. Tepat jam tujuh lewat lima puluh delapan pagi, tiba-tiba bumi di bawah kakiku bergetar hebat! Awalnya aku kira cuma gempa biasa, tapi guncangannya makin kencang sampai dinding rumah retak dan kami susah berdiri. Belakangan baru aku tahu, itu gempa megathrust sembilan koma satu sampai sembilan koma tiga magnitudo di lepas pantai barat Sumatra. Begitu reda, terdengar teriakan dari arah pesisir, air laut tiba-tiba surut jauh banget!",
    ),
    (
        "black_wave",
        "Dinding Air Hitam yang Menyapu Kota (08.42–09.15 WIB)",
        "Nggak lama setelah itu, suara gemuruh yang jauh lebih ngeri terdengar dari arah laut. Orang-orang langsung lari menjauh dari pantai sambil teriak, air laut naik! Dari kejauhan kelihatan dinding air hitam pekat setinggi hampir tiga puluh meter melaju cepat menyapu kota. Tiga gelombang besar menghantam jam delapan empat puluh dua, delapan lima puluh tiga, sampai yang paling dahsyat jam sembilan lima belas pagi. Aku cuma bisa terus lari cari tempat tinggi. Pas air akhirnya surut, kota yang aku kenal nyaris rata sama tanah, tapi Masjid Raya Baiturrahman tetap berdiri utuh di tengah puing. Hampir dua ratus tiga puluh ribu jiwa melayang di empat belas negara, sekitar seratus tujuh puluh ribunya adalah saudara kami sendiri di Aceh.",
    ),
    (
        "world_aid_and_peace",
        "Uluran Tangan Dunia & Jalan Menuju Damai (2005)",
        "Hari-hari pertama setelah tsunami itu rasanya sunyi sekaligus berat banget. Kami cari keluarga yang hilang di pengungsian. Tapi untungnya, kami nggak dibiarin sendirian. Relawan dan bantuan kemanusiaan terus berdatangan dari seluruh Indonesia sampai berbagai negara di dunia. Di balik luka paling dalam itu, ada satu hal besar yang nggak pernah aku duga: tragedi ini justru membuka jalan damai buat konflik puluhan tahun di tanah kami. Perundingan dimulai sejak Januari dua ribu lima, sampai akhirnya MoU Helsinki antara Pemerintah Republik Indonesia dan GAM resmi ditandatangani pada lima belas Agustus dua ribu lima.",
    ),
    (
        "rise_and_remember",
        "Bangkit dari Puing & Merawat Ingatan (2006–Sekarang)",
        "Masuk tahun dua ribu enam, wajah Aceh pelan-pelan mulai bangkit lewat rehabilitasi dan rekonstruksi. Rumah baru dibangun, sekolah dan pasar hidup lagi. Meski udah bangkit, kami milih buat nggak pernah lupa sejarah. Kapal PLTD Apung yang terhempas jauh ke tengah kota dibiarin tetap di tempatnya sebagai saksi bisu. Tanggal dua puluh tiga Februari dua ribu sembilan, Museum Tsunami Aceh rancangan Ridwan Kamil juga berdiri sebagai pengingat dan ruang edukasi bencana. Kini, lebih dari dua dekade sejak pagi Minggu kelabu itu, setiap dua puluh enam Desember aku selalu berhenti sejenak buat mendoakan mereka yang udah nggak ada, sambil menjaga damai yang begitu berharga sampai hari ini.",
    ),
];

fn load_env_value(project_root: &Path, key_name: &str) -> Option<String> {
    if let Ok(v) = std::env::var(key_name) {
        if !v.trim().is_empty() {
            return Some(v.trim().to_string());
        }
    }
    for env_path in [
        project_root.join(".env"),
        project_root.join("../remotion-video-studio/.env"),
    ] {
        if env_path.is_file() {
            if let Ok(content) = fs::read_to_string(&env_path) {
                for line in content.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with('#') || !trimmed.contains('=') {
                        continue;
                    }
                    if let Some((k, v)) = trimmed.split_once('=') {
                        if k.trim() == key_name {
                            let cleaned = v.trim().trim_matches('"').trim_matches('\'').to_string();
                            if !cleaned.is_empty() {
                                return Some(cleaned);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn call_elevenlabs_tts(
    api_key: &str,
    public_dir: &Path,
    voice_id: &str,
    model_id: &str,
    text: &str,
) -> Result<Vec<u8>> {
    let url = format!(
        "https://api.elevenlabs.io/v1/text-to-speech/{voice_id}?output_format=mp3_44100_128"
    );
    let body = json!({
        "text": text,
        "model_id": model_id,
        "language_code": "id",
        "voice_settings": {
            "stability": 0.0,
            "similarity_boost": 0.75
        }
    });
    let tmp_req = public_dir.join("_aceh_eleven_req_tmp.json");
    fs::write(&tmp_req, serde_json::to_vec(&body)?)?;

    eprintln!("Calling ElevenLabs {model_id} (voice {voice_id}) for TsunamiAcehStory...");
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
        .context("Failed to spawn curl for ElevenLabs TTS")?;

    if let Some(mut stdin) = child.stdin.take() {
        writeln!(stdin, "header = \"xi-api-key: {api_key}\"")?;
    }
    let output = child.wait_with_output()?;
    let _ = fs::remove_file(&tmp_req);
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(anyhow!("ElevenLabs TTS HTTP error ({model_id}): {stderr} {stdout}"));
    }
    if output.stdout.len() < 4096 {
        return Err(anyhow!(
            "ElevenLabs returned unexpectedly small audio ({} bytes)",
            output.stdout.len()
        ));
    }
    Ok(output.stdout)
}

fn call_gemini_tts(
    api_key: &str,
    public_dir: &Path,
    model: &str,
    voice: &str,
    prompt: &str,
) -> Result<Vec<u8>> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
    );
    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": {
                        "voiceName": voice
                    }
                }
            }
        }
    });
    let payload_bytes = serde_json::to_vec(&body)?;
    let tmp_req = public_dir.join("_aceh_gemini_req_tmp.json");
    fs::write(&tmp_req, &payload_bytes)?;

    eprintln!("Calling {model} ({voice}) for TsunamiAcehStory...");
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
        writeln!(stdin, "header = \"x-goog-api-key: {api_key}\"")?;
    }
    let output = child.wait_with_output()?;
    let _ = fs::remove_file(&tmp_req);
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(anyhow!("Gemini TTS HTTP error ({model}): {stderr} {stdout}"));
    }

    let resp: serde_json::Value =
        serde_json::from_slice(&output.stdout).context("Failed to parse Gemini TTS JSON")?;

    let b64_audio = resp["candidates"][0]["content"]["parts"][0]["inlineData"]["data"]
        .as_str()
        .ok_or_else(|| anyhow!("No inlineData audio found in Gemini response"))?;
    let raw_pcm_bytes = base64::engine::general_purpose::STANDARD
        .decode(b64_audio)
        .context("Base64 decode failed for Gemini PCM")?;
    Ok(raw_pcm_bytes)
}

/// High-precision speech island detector tuned for Aoede (-32dB / RMS > 720) so soft natural breaths
/// never merge separate sentences into one island!
fn detect_aceh_speech_islands(samples: &[i16], sr: usize) -> Vec<(f64, f64)> {
    let win = (sr / 100).max(1);
    let step_sec = win as f64 / sr as f64;
    let mut active = Vec::with_capacity(samples.len() / win + 1);
    for chunk in samples.chunks(win) {
        let sum_sq: f64 = chunk.iter().map(|&s| (s as f64) * (s as f64)).sum();
        let rms = (sum_sq / chunk.len().max(1) as f64).sqrt();
        active.push(rms > 720.0);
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
    let mut merged: Vec<(f64, f64)> = Vec::new();
    for (s, e) in islands {
        if let Some(last) = merged.last_mut() {
            if s - last.1 < 0.20 {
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

/// Re-aligns `data/aceh-cues.json` + re-synthesizes `aceh-bgm.mp3` & `aceh-sfx.mp3` directly from
/// the existing verified `public/aceh-vo.mp3` without re-calling Gemini TTS.
pub fn realign_existing_aceh_audio(public_dir: &Path, cues_path: &Path) -> Result<StoryCues> {
    let ffmpeg = find_binary("ffmpeg")?;
    let vo_mp3 = public_dir.join("aceh-vo.mp3");
    if !vo_mp3.is_file() {
        return Err(anyhow!("Voiceover MP3 not found: {}", vo_mp3.display()));
    }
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
        .context("Failed to decode aceh-vo.mp3 via FFmpeg")?;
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
        .ok_or_else(|| anyhow!("Missing WAV data chunk when decoding aceh-vo.mp3"))?;
    let pcm_bytes = &raw[data_pos + 8..];
    let pcm_i16: Vec<i16> = pcm_bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();

    let duration_sec = pcm_i16.len() as f64 / sr as f64;
    let fps: u32 = 30;
    let duration_in_frames = (duration_sec * fps as f64).ceil() as u32;

    let islands = detect_aceh_speech_islands(&pcm_i16, sr);
    let (scenes, words) = build_aceh_aligned_cues(&islands, duration_sec, fps);
    synth_aceh_bgm_and_sfx(&ffmpeg, public_dir, duration_sec, &scenes)?;

    let cues = StoryCues {
        voice: format!("gemini:{PRIMARY_VOICE}"),
        fps,
        duration_sec: (duration_sec * 1000.0).round() / 1000.0,
        duration_in_frames,
        audio_file: "aceh-vo.mp3".to_string(),
        bgm_file: "aceh-bgm.mp3".to_string(),
        sfx_file: "aceh-sfx.mp3".to_string(),
        speech_islands_count: islands.len(),
        scenes,
        words,
    };
    cues.save(cues_path)?;
    Ok(cues)
}

/// Lossless speech-boundary trimmer that strips leading/trailing dead air AND any tiny end-of-stream click.
fn trim_clean_vo_edges(samples: &[i16], sr: usize) -> Vec<i16> {
    let win = (sr / 100).max(1); // 10ms RMS windows
    let mut rms_vals: Vec<f64> = Vec::with_capacity(samples.len() / win + 1);
    for chunk in samples.chunks(win) {
        let sum_sq: f64 = chunk.iter().map(|&s| (s as f64) * (s as f64)).sum();
        rms_vals.push((sum_sq / chunk.len().max(1) as f64).sqrt());
    }
    // Require at least 3 consecutive active 10ms windows (> 260 RMS) so isolated tail clicks are ignored!
    let mut first_win = 0usize;
    for i in 0..rms_vals.len().saturating_sub(2) {
        if rms_vals[i] > 260.0 && rms_vals[i + 1] > 260.0 && rms_vals[i + 2] > 260.0 {
            first_win = i;
            break;
        }
    }
    let mut last_win = rms_vals.len().saturating_sub(1);
    for i in (2..rms_vals.len()).rev() {
        if rms_vals[i] > 260.0 && rms_vals[i - 1] > 260.0 && rms_vals[i - 2] > 260.0 {
            last_win = i;
            break;
        }
    }
    let start = (first_win * win).saturating_sub(sr * 40 / 1000);
    let end = ((last_win + 1) * win + sr * 85 / 1000).min(samples.len());
    if end <= start {
        return samples.to_vec();
    }
    let mut out = samples[start..end].to_vec();
    let fade_in = (sr * 12 / 1000).min(out.len() / 4);
    let fade_out = (sr * 45 / 1000).min(out.len() / 4);
    for i in 0..fade_in {
        let g = i as f64 / fade_in as f64;
        out[i] = (out[i] as f64 * g).round() as i16;
    }
    for i in 0..fade_out {
        let g = i as f64 / fade_out as f64;
        let ri = out.len() - 1 - i;
        out[ri] = (out[ri] as f64 * g).round() as i16;
    }
    out
}

/// Generates natural first-person Indonesian survivor voiceover:
/// - Automatically uses ElevenLabs (`eleven_v3`, Eric) whenever `ELEVENLABS_API_KEY` is configured in `.env`
/// - Falls back to Gemini 2.5 Flash Preview TTS (`Sulafat`) with 3-part actor-direction Style Instructions
/// Aligns 1-word captions via DP speech-island matching and synthesizes Aceh multi-mood BGM + foley SFX.
pub fn generate_all_aceh_audio(
    project_root: &Path,
    public_dir: &Path,
    cues_path: &Path,
) -> Result<StoryCues> {
    fs::create_dir_all(public_dir)?;
    let ffmpeg = find_binary("ffmpeg")?;

    // Prefer ElevenLabs Eleven v3 when ELEVENLABS_API_KEY is present!
    if let Some(el_key) = load_env_value(project_root, "ELEVENLABS_API_KEY") {
        let voice_id = load_env_value(project_root, "ELEVENLABS_VOICE_ID")
            .unwrap_or_else(|| ELEVENLABS_DEFAULT_VOICE_ID.to_string());
        let model_id = load_env_value(project_root, "ELEVENLABS_MODEL_ID")
            .unwrap_or_else(|| ELEVENLABS_DEFAULT_MODEL.to_string());
        let tagged_script = ACEH_ELEVENLABS_TAGGED.join("\n\n");

        let mp3_bytes = call_elevenlabs_tts(&el_key, public_dir, &voice_id, &model_id, &tagged_script)?;
        let tmp_el_mp3 = public_dir.join("_aceh_el_raw_tmp.mp3");
        fs::write(&tmp_el_mp3, &mp3_bytes)?;

        // Decode to 24kHz mono PCM for lossless edge trimming + warm lead-in/outro breathing tail
        let dec = Command::new(&ffmpeg)
            .args([
                "-v",
                "error",
                "-i",
                tmp_el_mp3.to_str().unwrap_or(""),
                "-ac",
                "1",
                "-ar",
                "24000",
                "-f",
                "wav",
                "-",
            ])
            .output()
            .context("Failed to decode ElevenLabs MP3 via FFmpeg")?;
        let _ = fs::remove_file(&tmp_el_mp3);
        if !dec.status.success() {
            return Err(anyhow!(
                "FFmpeg decode failed on ElevenLabs MP3: {}",
                String::from_utf8_lossy(&dec.stderr)
            ));
        }
        let raw = &dec.stdout;
        let data_pos = raw
            .windows(4)
            .position(|w| w == b"data")
            .ok_or_else(|| anyhow!("Missing WAV data chunk when decoding ElevenLabs MP3"))?;
        let pcm_bytes = &raw[data_pos + 8..];
        let raw_pcm: Vec<i16> = pcm_bytes
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]))
            .collect();

        let trimmed = trim_clean_vo_edges(&raw_pcm, 24_000);
        let mut pcm_i16 = Vec::with_capacity(trimmed.len() + 24_000 * 2);
        pcm_i16.resize(24_000 * 35 / 100, 0_i16);
        pcm_i16.extend_from_slice(&trimmed);
        pcm_i16.resize(pcm_i16.len() + 24_000 * 135 / 100, 0_i16);

        let duration_sec = pcm_i16.len() as f64 / 24_000.0;
        let fps: u32 = 30;
        let duration_in_frames = (duration_sec * fps as f64).ceil() as u32;

        let tmp_vo_wav = public_dir.join("_aceh_vo_raw_tmp.wav");
        write_wav_i16(&tmp_vo_wav, 24_000, 1, &pcm_i16)?;

        let vo_mp3 = public_dir.join("aceh-vo.mp3");
        let status = Command::new(&ffmpeg)
            .args([
                "-y",
                "-v",
                "error",
                "-i",
                tmp_vo_wav.to_str().unwrap_or(""),
                "-af",
                "loudnorm=I=-15:TP=-1.5:LRA=10",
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
            return Err(anyhow!("FFmpeg loudnorm failed on ElevenLabs aceh-vo.mp3"));
        }

        let islands = detect_aceh_speech_islands(&pcm_i16, 24_000);
        let (scenes, words) = build_aceh_aligned_cues(&islands, duration_sec, fps);
        synth_aceh_bgm_and_sfx(&ffmpeg, public_dir, duration_sec, &scenes)?;

        let cues = StoryCues {
            voice: format!("elevenlabs:{model_id}:{voice_id}"),
            fps,
            duration_sec: (duration_sec * 1000.0).round() / 1000.0,
            duration_in_frames,
            audio_file: "aceh-vo.mp3".to_string(),
            bgm_file: "aceh-bgm.mp3".to_string(),
            sfx_file: "aceh-sfx.mp3".to_string(),
            speech_islands_count: islands.len(),
            scenes,
            words,
        };
        cues.save(cues_path)?;
        return Ok(cues);
    }

    let api_key = load_gemini_api_key(project_root)?;

    let plain_script: String = ACEH_STORY_SCENES
        .iter()
        .map(|(_, _, text)| *text)
        .collect::<Vec<_>>()
        .join("\n\n");

    // Exact 3-Part Actor-Direction Style Instructions per user's Google AI Studio tutorial:
    // 1) Siapa dia & ngomong ke siapa
    // 2) Tempo & karakter suara (jernih, natural, tidak serak, konsisten)
    // 3) Emosi per momen/kalimat
    let primary_prompt = format!(
        "Bacakan seperti orang biasa asal Indonesia yang mengalami langsung tragedi ini dan sedang cerita jujur dari hati ke teman dekatnya, bukan kayak pembaca berita, bukan kayak iklan, dan bukan suara AI yang kaku.\n\
Karakter suara dan tempo: suara jernih, bersih, tidak serak, mengalir santai dan wajar seperti obrolan manusia sungguhan, jeda napas pendek yang alami, dan warna suaranya tetap konsisten sama dari kalimat pertama sampai kalimat terakhir.\n\
Emosi per bagian:\n\
- Di awal cerita tentang pagi Minggu yang tenang di Banda Aceh, bicara santai, hangat, dan ringan.\n\
- Saat masuk momen gempa jam tujuh lewat lima puluh delapan, air laut surut, gemuruh laut, teriakan air laut naik, dan dinding air tiga puluh meter, terdengar kaget, tegang, dan tempo sedikit lebih cepat seperti teringat kepanikan saat itu.\n\
- Saat cerita Masjid Raya Baiturrahman tetap berdiri dan ratusan ribu korban jiwa, tempo sedikit melambat dengan rasa haru yang tulus tapi suara tetap jernih dan tidak berbisik.\n\
- Saat cerita relawan dunia, MoU Helsinki, Aceh bangkit, Kapal PLTD Apung, dan Museum Tsunami, nada kembali hangat, lega, dan penuh harapan, lalu ditutup tenang penuh syukur di kalimat terakhir.\n\n\
Naskah yang dibacakan:\n{plain_script}"
    );

    let fallback_prompt = format!(
        "[clear, crisp, natural everyday Indonesian storytelling, warm and authentic, steady consistent tone] {plain_script}"
    );

    let (raw_pcm_bytes, used_voice) =
        match call_gemini_tts(&api_key, public_dir, PRIMARY_MODEL, PRIMARY_VOICE, &primary_prompt) {
            Ok(bytes) => (bytes, format!("gemini:{PRIMARY_VOICE}")),
            Err(e) => {
                eprintln!(
                    "Primary TTS failed ({e}), falling back to {FALLBACK_MODEL} ({FALLBACK_VOICE})..."
                );
                let bytes = call_gemini_tts(
                    &api_key,
                    public_dir,
                    FALLBACK_MODEL,
                    FALLBACK_VOICE,
                    &fallback_prompt,
                )?;
                (bytes, format!("gemini:{FALLBACK_VOICE}"))
            }
        };

    // Gemini Native Audio returns 24kHz mono signed 16-bit LE PCM
    let mut pcm_i16: Vec<i16> = raw_pcm_bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .collect();

    // Lossless trim of dead air + tail-click removal + warm 350ms lead-in & 1.35s outro tail
    let trimmed = trim_clean_vo_edges(&pcm_i16, 24_000);
    let mut padded = Vec::with_capacity(trimmed.len() + 24_000 * 2);
    padded.resize(24_000 * 35 / 100, 0_i16);
    padded.extend_from_slice(&trimmed);
    padded.resize(padded.len() + 24_000 * 135 / 100, 0_i16);
    pcm_i16 = padded;

    let duration_sec = pcm_i16.len() as f64 / 24_000.0;
    let fps: u32 = 30;
    let duration_in_frames = (duration_sec * fps as f64).ceil() as u32;

    let tmp_vo_wav = public_dir.join("_aceh_vo_raw_tmp.wav");
    write_wav_i16(&tmp_vo_wav, 24_000, 1, &pcm_i16)?;

    // Lossless vocal chain: clean 44.1kHz stereo + broadcast loudnorm (NO tanh or aggressive EQ)
    let vo_mp3 = public_dir.join("aceh-vo.mp3");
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
        return Err(anyhow!("FFmpeg loudnorm failed on aceh-vo.mp3"));
    }

    let islands = detect_aceh_speech_islands(&pcm_i16, 24_000);
    let (scenes, words) = build_aceh_aligned_cues(&islands, duration_sec, fps);

    synth_aceh_bgm_and_sfx(&ffmpeg, public_dir, duration_sec, &scenes)?;

    let cues = StoryCues {
        voice: used_voice,
        fps,
        duration_sec: (duration_sec * 1000.0).round() / 1000.0,
        duration_in_frames,
        audio_file: "aceh-vo.mp3".to_string(),
        bgm_file: "aceh-bgm.mp3".to_string(),
        sfx_file: "aceh-sfx.mp3".to_string(),
        speech_islands_count: islands.len(),
        scenes,
        words,
    };
    cues.save(cues_path)?;
    Ok(cues)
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
    let extra = if clean.eq_ignore_ascii_case("pltd") {
        3.8
    } else if clean.eq_ignore_ascii_case("mou") {
        2.6
    } else if clean.eq_ignore_ascii_case("gam") {
        1.2
    } else {
        0.0
    };
    (vowels * 1.15 + clean.chars().count() as f64 * 0.32 + extra).max(1.35)
}

fn extract_aceh_clauses() -> Vec<ScriptClause> {
    let mut clauses = Vec::new();
    for (scene_idx, (_, _, text)) in ACEH_STORY_SCENES.iter().enumerate() {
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

fn build_aceh_aligned_cues(
    islands: &[(f64, f64)],
    duration_sec: f64,
    fps: u32,
) -> (Vec<SceneCue>, Vec<WordCue>) {
    let highlight_words: HashSet<&str> = [
        "desember", "banda", "aceh", "bergetar", "hebat", "gempa", "retak", "megathrust",
        "magnitudo", "sumatra", "surut", "jauh", "gemuruh", "air", "laut", "naik", "dinding",
        "hitam", "meter", "gelombang", "dahsyat", "berlari", "masjid", "raya", "baiturrahman",
        "berdiri", "ribu", "jiwa", "negara", "tsunami", "pengungsian", "relawan", "kemanusiaan",
        "dunia", "damai", "konflik", "mou", "helsinki", "gam", "agustus", "bangkit",
        "rekonstruksi", "kapal", "pltd", "apung", "saksi", "bisu", "museum", "ridwan", "kamil",
        "edukasi", "dekade", "kelabu", "mendoakan",
    ]
    .into_iter()
    .collect();

    let clauses = extract_aceh_clauses();
    let c_len = clauses.len();
    let m_len = islands.len();

    let total_weight: f64 = clauses.iter().map(|c| c.weight).sum::<f64>().max(1.0);
    let active_total: f64 = islands.iter().map(|(s, e)| e - s).sum::<f64>().max(1.0);
    let sec_per_weight = active_total / total_weight;

    let gap_after = |last_m: usize| -> f64 {
        if last_m + 1 < m_len {
            (islands[last_m + 1].0 - islands[last_m].1).max(0.0)
        } else {
            1.2
        }
    };

    let boundary_cost = |brk: ClauseBreak, gap: f64, is_final: bool| -> f64 {
        if is_final {
            return 0.0;
        }
        match brk {
            ClauseBreak::SceneEnd => {
                if gap >= 0.80 {
                    -1.2
                } else if gap >= 0.55 {
                    0.0
                } else {
                    4.2
                }
            }
            ClauseBreak::Sentence => {
                if gap >= 0.65 {
                    -0.7
                } else if gap >= 0.25 {
                    0.1
                } else {
                    2.4
                }
            }
            ClauseBreak::Comma => {
                if gap >= 0.85 {
                    2.6
                } else if gap >= 0.16 {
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
        let speech_start = islands.first().map(|(s, _)| *s).unwrap_or(0.35);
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

    for (idx, (id, title, _)) in ACEH_STORY_SCENES.iter().enumerate() {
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

fn synth_aceh_bgm_and_sfx(
    ffmpeg: &Path,
    public_dir: &Path,
    duration_sec: f64,
    scenes: &[SceneCue],
) -> Result<()> {
    let bgm_wav = public_dir.join("_aceh_bgm_tmp.wav");
    let bgm_samples = synth_aceh_bgm(duration_sec, scenes, 44_100);
    write_wav_i16(&bgm_wav, 44_100, 2, &bgm_samples)?;
    let bgm_mp3 = public_dir.join("aceh-bgm.mp3");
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
        return Err(anyhow!("FFmpeg failed encoding aceh-bgm.mp3"));
    }

    let sfx_wav = public_dir.join("_aceh_sfx_tmp.wav");
    let sfx_samples = synth_aceh_foley(duration_sec, scenes, 44_100);
    write_wav_i16(&sfx_wav, 44_100, 2, &sfx_samples)?;
    let sfx_mp3 = public_dir.join("aceh-sfx.mp3");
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
        return Err(anyhow!("FFmpeg failed encoding aceh-sfx.mp3"));
    }
    Ok(())
}

fn synth_aceh_bgm(duration_sec: f64, scenes: &[SceneCue], sr: usize) -> Vec<i16> {
    let n = (duration_sec * sr as f64).ceil() as usize;
    let mut out = vec![0.0_f64; n * 2];

    let chords: [[f64; 4]; 4] = [
        [146.83, 220.00, 261.63, 349.23],
        [116.54, 174.61, 207.65, 293.66],
        [174.61, 220.00, 261.63, 329.63],
        [146.83, 220.00, 293.66, 349.23],
    ];

    let s1 = scenes.get(1).map(|s| s.start_sec).unwrap_or(28.0);
    let s2 = scenes.get(2).map(|s| s.start_sec).unwrap_or(62.0);
    let s3 = scenes.get(3).map(|s| s.start_sec).unwrap_or(92.0);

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

        let step = if scene_idx == 1 { 0.62 } else { 0.80 };
        let beat_idx = ((t / step) as usize) % 4;
        let beat_t = t % step;
        let note_freq = chord[beat_idx] * 2.0;
        let piano_env = (1.0 - (-beat_t * 50.0).exp()) * (-beat_t * 2.9).exp();
        let piano = ((2.0 * PI * note_freq * t).sin()
            + 0.22 * (2.0 * PI * note_freq * 2.0 * t).sin())
            * 0.088
            * piano_env;

        let pad = (2.0 * PI * chord[0] * t).sin() * 0.115
            + (2.0 * PI * chord[1] * t).sin() * 0.065
            + (2.0 * PI * chord[2] * t).sin() * 0.042;

        let suspense = if (scene_idx == 0 && t > s1 * 0.24) || scene_idx == 1 {
            let pulse_env = (-(t % 0.85) * 7.2).exp();
            (2.0 * PI * 52.0 * t).sin() * 0.105 * pulse_env
        } else {
            0.0
        };

        let fade_in = (t / 1.4).min(1.0);
        let fade_out = ((duration_sec - t) / 2.4).clamp(0.0, 1.0);
        let val = (piano + pad + suspense) * fade_in * fade_out;
        let stereo_diff = (2.0 * PI * 0.22 * t).sin() * 0.045;
        out[i * 2] = val * (1.0 + stereo_diff);
        out[i * 2 + 1] = val * (1.0 - stereo_diff);
    }

    out.into_iter()
        .map(|v| (v.clamp(-0.95, 0.95) * 32767.0) as i16)
        .collect()
}

fn synth_aceh_foley(duration_sec: f64, scenes: &[SceneCue], sr: usize) -> Vec<i16> {
    let n = (duration_sec * sr as f64).ceil() as usize;
    let mut out = vec![0.0_f64; n * 2];

    let s1 = scenes.get(1).map(|s| s.start_sec).unwrap_or(28.0);
    let s2 = scenes.get(2).map(|s| s.start_sec).unwrap_or(62.0);
    let s3 = scenes.get(3).map(|s| s.start_sec).unwrap_or(92.0);

    let mut rng: u64 = 0xACE4_2004_1226;
    let mut next_noise = || -> f64 {
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let v = ((rng >> 33) as f64) / (u32::MAX as f64);
        v * 2.0 - 1.0
    };

    let mut lp_noise = 0.0_f64;
    let quake_start = s1 * 0.22;
    let quake_end = s1 * 0.72;
    let wave_end = s1 + (s2 - s1) * 0.56;
    let stamp_t = s2 + (s3 - s2) * 0.74;
    let chime_t = s3 + (duration_sec - s3) * 0.62;

    for i in 0..n {
        let t = i as f64 / sr as f64;
        let raw_n = next_noise();
        lp_noise = lp_noise * 0.92 + raw_n * 0.08;
        let mut s = 0.0_f64;

        if t >= quake_start && t < quake_end {
            let env = ((t - quake_start) / 1.0).min(1.0) * ((quake_end - t) / 1.4).min(1.0);
            let sub = (2.0 * PI * (32.0 + (t * 2.3).sin() * 9.0) * t).sin() * 0.34;
            let rumble = lp_noise * 0.42;
            s += (sub + rumble) * env;
        } else if t >= quake_end && t < s1 {
            let prog = (t - quake_end) / (s1 - quake_end).max(0.5);
            s += lp_noise * 0.14 * (1.0 - prog * 0.5);
        }

        if t >= s1 && t < wave_end {
            let dt = t - s1;
            let swell = (dt / 1.6).min(1.0) * ((wave_end - t) / 1.8).min(1.0);
            let wave_roar = lp_noise * 0.52 + raw_n * 0.08;
            let low_surge = (2.0 * PI * 42.0 * t).sin() * 0.22;
            s += (wave_roar + low_surge) * swell;
        } else if t >= wave_end && t < s2 {
            let wind = 0.45 + 0.55 * (2.0 * PI * 0.18 * t).sin();
            s += lp_noise * 0.08 * wind;
        }

        if t >= s2 && t < s2 + (s3 - s2) * 0.48 {
            let env = ((t - s2) / 1.2).min(1.0) * ((s2 + (s3 - s2) * 0.48 - t) / 1.2).min(1.0);
            let rotor = (0.5 + 0.5 * (2.0 * PI * 9.5 * t).sin()).powf(2.0);
            s += (lp_noise * 0.14 + (2.0 * PI * 68.0 * t).sin() * 0.06) * rotor * env;
        }
        if t >= stamp_t && t < stamp_t + 0.55 {
            let dt = t - stamp_t;
            let thud = (2.0 * PI * (95.0 - dt * 60.0).max(38.0) * dt).sin() * (-dt * 14.0).exp();
            s += thud * 0.35;
        }

        if t >= s3 {
            let wind = 0.5 + 0.5 * (2.0 * PI * 0.14 * t).sin();
            s += lp_noise * 0.06 * wind;
        }
        if t >= chime_t && t < chime_t + 4.0 {
            let dt = t - chime_t;
            let bell = ((2.0 * PI * 587.33 * dt).sin() + 0.35 * (2.0 * PI * 1174.66 * dt).sin())
                * (-dt * 1.15).exp()
                * 0.14;
            s += bell;
        }

        out[i * 2] = s;
        out[i * 2 + 1] = s;
    }

    out.into_iter()
        .map(|v| (v.clamp(-0.95, 0.95) * 32767.0) as i16)
        .collect()
}
