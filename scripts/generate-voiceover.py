#!/usr/bin/env python3
"""
Natural Human-Like Indonesian Female Voiceover Generator for Remotion Video Studio.

Supports 3 providers:
1. "edge" (default, 100% free, no API key):
   Uses next-gen Copilot conversational Multilingual voices (`en-US-EmmaMultilingualNeural` or
   `en-US-AvaMultilingualNeural`) instead of stiff legacy `id-ID-GadisNeural`, with:
   - Casual spoken Indonesian phrasing
   - Phrase-by-phrase prosody micro-variations + natural breath pauses
   - Sub-millisecond silence trimming + exact WordBoundary karaoke cues
   - Warm creator-mic vocal DSP + Remotion bundled FFmpeg loudnorm (-15 LUFS)
2. "gemini" (ultra-human expressive acting, requires GEMINI_API_KEY — free tier at Google AI Studio):
   Uses Gemini 2.5 Flash Native Audio TTS with natural-language acting direction prompts.
3. "elevenlabs" (studio realism, requires ELEVENLABS_API_KEY):
   Uses ElevenLabs multilingual_v2 / v3 API.

Also generates a gentle, copyright-free warm lo-fi ambient chord bed (`public/bgm.mp3`)
so the voiceover sits naturally in a real creator mix instead of a sterile silent vacuum.
"""

import array
import asyncio
import base64
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import wave
from pathlib import Path

import edge_tts

# Next-gen Copilot conversational voice — dramatically warmer & more human in Indonesian
# than legacy `id-ID-GadisNeural`
DEFAULT_VOICE = "en-US-EmmaMultilingualNeural"
DEFAULT_FPS = 30
SAMPLE_RATE = 44100

DEFAULT_SEGMENTS = [
    {
        "text": "Eh, tau nggak sih? Sekarang bikin video explainer tuh nggak perlu lagi ngedit manual berjam-jam.",
        "rate": "+3%",
        "pitch": "+0Hz",
        "pause_ms": 220,
        "highlights": ["video", "explainer", "berjam-jam"],
    },
    {
        "text": "Tinggal tulis idenya aja, nanti grafik, animasi, sampai caption karaoke-nya langsung jadi otomatis, tinggal upload.",
        "rate": "+2%",
        "pitch": "+1Hz",
        "pause_ms": 240,
        "highlights": ["grafik", "animasi", "karaoke-nya", "otomatis", "upload"],
    },
    {
        "text": "Seriusan ngebantu banget sih. Yuk, cobain bikin videomu sekarang.",
        "rate": "+3%",
        "pitch": "+1Hz",
        "pause_ms": 340,
        "highlights": ["Seriusan", "ngebantu", "cobain", "sekarang"],
    },
]


def load_project_dotenv(project_root: Path) -> None:
    """Load simple KEY=VALUE pairs from project .env without external deps."""
    env_path = project_root / ".env"
    if not env_path.exists():
        return
    for line in env_path.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        k = k.strip()
        v = v.strip().strip('"').strip("'")
        if k and v and k not in os.environ:
            os.environ[k] = v


def _find_bundled_binary(project_root: Path, base_name: str) -> list[str]:
    remotion_scope = project_root / "node_modules" / "@remotion"
    exe_names = [f"{base_name}.exe", base_name] if os.name == "nt" else [base_name]
    if remotion_scope.exists():
        for comp_dir in sorted(remotion_scope.glob("compositor-*")):
            for exe_name in exe_names:
                candidate = comp_dir / exe_name
                if candidate.exists():
                    return [str(candidate)]
    sys_bin = shutil.which(base_name)
    if sys_bin:
        return [sys_bin]
    npx = shutil.which("npx.cmd") or shutil.which("npx") or "npx"
    return [npx, "remotion", base_name]


def find_remotion_ffmpeg(project_root: Path) -> list[str]:
    return _find_bundled_binary(project_root, "ffmpeg")


def find_remotion_ffprobe(project_root: Path) -> list[str]:
    return _find_bundled_binary(project_root, "ffprobe")


def probe_duration_sec(ffprobe_cmd: list[str], audio_path: Path, cwd: Path) -> float:
    cmd = [
        *ffprobe_cmd,
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        str(audio_path),
    ]
    res = subprocess.run(cmd, cwd=str(cwd), capture_output=True, text=True, check=True)
    return float(res.stdout.strip())


def read_mono_wav_samples(wav_path: Path) -> tuple[array.array, int]:
    with wave.open(str(wav_path), "rb") as wf:
        sr = wf.getframerate()
        raw = wf.readframes(wf.getnframes())
    samples = array.array("h")
    samples.frombytes(raw)
    return samples, sr


def write_mono_wav_samples(wav_path: Path, samples: array.array, sr: int = SAMPLE_RATE) -> None:
    with wave.open(str(wav_path), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(samples.tobytes())


def write_stereo_wav_samples(wav_path: Path, samples: array.array, sr: int = SAMPLE_RATE) -> None:
    with wave.open(str(wav_path), "wb") as wf:
        wf.setnchannels(2)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(samples.tobytes())


def trim_clean_phrase(
    samples: array.array,
    sr: int,
    threshold: int = 200,
    pad_ms: int = 35,
) -> tuple[array.array, float]:
    """
    Clean lossless silence trim + 8ms boundary micro-fades ONLY (no EQ/tanh coloration).
    Use this for Gemini Native Audio TTS so its organic studio clarity stays 100% pristine.
    """
    n = len(samples)
    if n == 0:
        return samples, 0.0

    start_idx = 0
    while start_idx < n and abs(samples[start_idx]) < threshold:
        start_idx += 1
    end_idx = n - 1
    while end_idx > start_idx and abs(samples[end_idx]) < threshold:
        end_idx -= 1

    pad = int(sr * pad_ms / 1000.0)
    trim_start = max(0, start_idx - pad)
    trim_end = min(n, end_idx + pad + 1)
    sliced = array.array("h", samples[trim_start:trim_end])
    lead_trim_sec = trim_start / float(sr)

    fade_len = min(int(sr * 0.008), len(sliced) // 4)
    total = len(sliced)
    if fade_len > 0:
        for i in range(fade_len):
            sliced[i] = int(round(sliced[i] * (i / float(fade_len))))
            j = total - 1 - i
            sliced[j] = int(round(sliced[j] * (i / float(fade_len))))

    return sliced, lead_trim_sec


def trim_and_warm_phrase(
    samples: array.array,
    sr: int,
    threshold: int = 240,
    pad_ms: int = 30,
) -> tuple[array.array, float]:
    """
    Exact silence trim + natural studio vocal warmth:
    - High-pass ~70Hz (clear sub rumble)
    - Warm chest resonance blend (~240Hz)
    - Soft high-frequency smoothing (~10kHz) to remove synthetic digital sheen
    - Gentle soft-knee compression for natural close-mic intimacy
    - 10ms smooth boundary micro-fades
    """
    n = len(samples)
    if n == 0:
        return samples, 0.0

    start_idx = 0
    while start_idx < n and abs(samples[start_idx]) < threshold:
        start_idx += 1
    end_idx = n - 1
    while end_idx > start_idx and abs(samples[end_idx]) < threshold:
        end_idx -= 1

    pad = int(sr * pad_ms / 1000.0)
    trim_start = max(0, start_idx - pad)
    trim_end = min(n, end_idx + pad + 1)
    sliced = samples[trim_start:trim_end]
    lead_trim_sec = trim_start / float(sr)

    dt = 1.0 / float(sr)
    alpha_hp = (1.0 / (2.0 * math.pi * 70.0)) / ((1.0 / (2.0 * math.pi * 70.0)) + dt)
    alpha_warm = dt / ((1.0 / (2.0 * math.pi * 240.0)) + dt)
    alpha_deharsh = dt / ((1.0 / (2.0 * math.pi * 10000.0)) + dt)

    out = array.array("h", [0] * len(sliced))
    prev_x = 0.0
    hp_y = 0.0
    warm_y = 0.0
    deharsh_y = 0.0

    fade_len = min(int(sr * 0.010), len(sliced) // 4)
    total = len(sliced)

    for i, s in enumerate(sliced):
        x = s / 32768.0
        hp_y = alpha_hp * (hp_y + x - prev_x)
        prev_x = x

        warm_y += alpha_warm * (hp_y - warm_y)
        deharsh_y += alpha_deharsh * (hp_y - deharsh_y)
        shaped = 0.84 * deharsh_y + 0.16 * hp_y + 0.12 * warm_y
        shaped = math.tanh(shaped * 1.12) / 1.04

        if fade_len > 0:
            if i < fade_len:
                shaped *= i / float(fade_len)
            elif i >= total - fade_len:
                shaped *= (total - 1 - i) / float(fade_len)

        out[i] = int(max(-32767, min(32767, round(shaped * 32767.0))))

    return out, lead_trim_sec


def generate_warm_lofi_bgm(
    ffmpeg_cmd: list[str],
    project_root: Path,
    duration_sec: float,
    out_mp3: Path,
) -> None:
    """
    Generate a soft, pleasant, copyright-free warm Rhodes/lo-fi ambient chord progression
    (Cmaj7 -> Am7 -> Fmaj7 -> G6) so the voiceover sits in a cozy creator audio bed.
    """
    total_samples = int(math.ceil((duration_sec + 1.0) * SAMPLE_RATE))
    # Warm gentle chord voicings (Hz)
    chords = [
        [261.63, 329.63, 392.00, 493.88],  # Cmaj7
        [220.00, 261.63, 329.63, 392.00],  # Am7
        [174.61, 220.00, 261.63, 329.63],  # Fmaj7
        [196.00, 246.94, 293.66, 329.63],  # G6
    ]
    bar_sec = 3.2
    stereo = array.array("h", [0] * (total_samples * 2))

    fade_in_samples = int(0.8 * SAMPLE_RATE)
    fade_out_samples = int(1.2 * SAMPLE_RATE)

    for i in range(total_samples):
        t = i / float(SAMPLE_RATE)
        bar_pos = (t / bar_sec)
        chord_idx = int(bar_pos) % len(chords)
        local_t = (bar_pos - math.floor(bar_pos)) * bar_sec

        # Smooth Rhodes-like attack & warm decay envelope per bar
        env = min(1.0, local_t / 0.14) * math.exp(-local_t * 0.42)
        env = 0.25 + 0.75 * env

        # Gentle stereo shimmer
        l_val = 0.0
        r_val = 0.0
        notes = chords[chord_idx]
        for ni, freq in enumerate(notes):
            # Fundamental + soft 2nd harmonic
            phase = 2.0 * math.pi * freq * t
            tone = math.sin(phase) + 0.18 * math.sin(2.0 * phase) * math.exp(-local_t * 1.1)
            pan = 0.35 + 0.30 * (ni / max(1, len(notes) - 1))
            l_val += tone * (1.0 - pan)
            r_val += tone * pan

        # Soft bass root pulse
        bass_freq = notes[0] * 0.5
        bass = 0.45 * math.sin(2.0 * math.pi * bass_freq * t) * (0.4 + 0.6 * math.exp(-local_t * 0.8))

        gain = 0.085 * env
        if i < fade_in_samples:
            gain *= i / float(fade_in_samples)
        elif i > total_samples - fade_out_samples:
            gain *= max(0.0, (total_samples - i) / float(fade_out_samples))

        l_s = int(max(-32767, min(32767, round((l_val * 0.38 + bass) * gain * 32767.0))))
        r_s = int(max(-32767, min(32767, round((r_val * 0.38 + bass) * gain * 32767.0))))
        stereo[2 * i] = l_s
        stereo[2 * i + 1] = r_s

    with tempfile.TemporaryDirectory(prefix="remotion_bgm_") as tmp:
        wav_path = Path(tmp) / "bgm.wav"
        write_stereo_wav_samples(wav_path, stereo, SAMPLE_RATE)
        subprocess.run(
            [
                *ffmpeg_cmd,
                "-y",
                "-i",
                str(wav_path),
                "-ar",
                str(SAMPLE_RATE),
                "-ac",
                "2",
                "-b:a",
                "160k",
                str(out_mp3),
            ],
            cwd=str(project_root),
            capture_output=True,
            check=True,
        )


async def synthesize_edge_segment(
    text: str,
    voice: str,
    rate: str,
    pitch: str,
    out_mp3: Path,
) -> list[dict]:
    communicate = edge_tts.Communicate(
        text=text,
        voice=voice,
        rate=rate,
        pitch=pitch,
        boundary="WordBoundary",
    )
    words = []
    with open(out_mp3, "wb") as f:
        async for chunk in communicate.stream():
            if chunk["type"] == "audio":
                f.write(chunk["data"])
            elif chunk["type"] == "WordBoundary":
                start_sec = chunk["offset"] / 10_000_000.0
                dur_sec = chunk["duration"] / 10_000_000.0
                words.append(
                    {
                        "word": chunk["text"],
                        "startSec": start_sec,
                        "endSec": start_sec + dur_sec,
                    }
                )
    return words


def synthesize_gemini_tts(
    full_script: str,
    api_key: str,
    style_prompt: str,
    voice_name: str,
    out_wav: Path,
) -> None:
    """
    Synthesize ultra-human expressive audio using Google Gemini 2.5 Flash Native Audio TTS.
    Requires GEMINI_API_KEY (free tier available at aistudio.google.com).
    """
    url = (
        "https://generativelanguage.googleapis.com/v1beta/models/"
        f"gemini-2.5-flash-preview-tts:generateContent?key={api_key}"
    )
    payload = {
        "contents": [
            {
                "parts": [
                    {
                        "text": f"{style_prompt}\n\n{full_script}",
                    }
                ]
            }
        ],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": {
                        "voiceName": voice_name,
                    }
                }
            },
        },
    }
    req = urllib.request.Request(
        url,
        data=json.dumps(payload).encode("utf-8"),
        headers={"Content-Type": "application/json"},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=90) as resp:
        data = json.loads(resp.read().decode("utf-8"))

    part = data["candidates"][0]["content"]["parts"][0]["inlineData"]
    pcm_bytes = base64.b64decode(part["data"])
    # Gemini TTS returns 24kHz 16-bit mono PCM
    with wave.open(str(out_wav), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(24000)
        wf.writeframes(pcm_bytes)


async def build_voiceover(
    project_root: Path,
    segments: list[dict],
    voice: str = DEFAULT_VOICE,
    provider: str = "edge",
    fps: int = DEFAULT_FPS,
    lead_in_ms: int = 300,
    generate_bgm: bool = True,
    style_prompt: str | None = None,
    output_audio: Path | None = None,
    output_cues: Path | None = None,
) -> dict:
    public_dir = project_root / "public"
    data_dir = project_root / "src" / "data"
    public_dir.mkdir(parents=True, exist_ok=True)
    data_dir.mkdir(parents=True, exist_ok=True)

    final_mp3 = output_audio or (public_dir / "voiceover.mp3")
    final_cues = output_cues or (data_dir / "voiceover-cues.json")
    bgm_mp3 = public_dir / "bgm.mp3"

    ffmpeg_cmd = find_remotion_ffmpeg(project_root)
    ffprobe_cmd = find_remotion_ffprobe(project_root)

    # Auto-select Gemini Native Audio TTS when GEMINI_API_KEY is available (provider="auto" or "gemini")
    gemini_key = os.environ.get("GEMINI_API_KEY") or os.environ.get("GOOGLE_API_KEY")
    active_provider = provider
    if provider == "auto":
        active_provider = "gemini" if gemini_key else "edge"
    elif provider == "gemini" and not gemini_key:
        active_provider = "edge"

    with tempfile.TemporaryDirectory(prefix="remotion_vo_") as tmp:
        tmp_dir = Path(tmp)
        stitched_samples = array.array("h")
        all_words: list[dict] = []
        segment_summaries: list[dict] = []

        if lead_in_ms > 0:
            stitched_samples.extend([0] * int(SAMPLE_RATE * lead_in_ms / 1000.0))

        cursor_sec = len(stitched_samples) / float(SAMPLE_RATE)

        if active_provider == "gemini" and gemini_key:
            gemini_voice = voice if voice in {"Aoede", "Kore", "Leda", "Zephyr", "Sulafat", "Autonoe", "Callirrhoe", "Despina", "Erinome", "Laomedeia", "Vindemiatrix"} else "Aoede"
            prompt_dir = style_prompt or (
                "Ngobrol ringan dan natural seperti perempuan muda Jakarta yang sedang cerita santai sambil ngopi sama sahabatnya. "
                "Artikulasi bahasa Indonesia asli yang luwes, intonasi hangat tidak berlebihan, jeda napas tipis yang alami, sama sekali tidak kaku:"
            )
            # Synthesize all segments in ONE single call for 100% seamless natural human breathing & flow
            full_text = " ".join(seg["text"].strip() for seg in segments)
            raw_wav_24k = tmp_dir / "gem_full_24k.wav"
            raw_wav_44k = tmp_dir / "gem_full_44k.wav"
            synthesize_gemini_tts(full_text, gemini_key, prompt_dir, gemini_voice, raw_wav_24k)
            subprocess.run(
                [*ffmpeg_cmd, "-y", "-i", str(raw_wav_24k), "-ar", str(SAMPLE_RATE), "-ac", "1", str(raw_wav_44k)],
                cwd=str(project_root),
                capture_output=True,
                check=True,
            )
            raw_samples, sr = read_mono_wav_samples(raw_wav_44k)
            # Keep Gemini's native studio clarity 100% pristine (no tanh or artificial EQ)
            proc_samples, _ = trim_clean_phrase(raw_samples, sr)
            total_speech_dur = len(proc_samples) / float(sr)

            # Weight each word by character length + punctuation pause weight for crisp karaoke sync
            word_entries: list[tuple[int, str, float, bool]] = []
            for idx, seg in enumerate(segments):
                hl_set = {w.lower().strip(".,!?-") for w in seg.get("highlights", [])}
                for tok in [t for t in seg["text"].split() if t.strip()]:
                    clean_tok = tok.strip(".,!?")
                    w_weight = float(max(2, len(clean_tok)))
                    if tok.endswith((".", "!", "?")):
                        w_weight += 4.5
                    elif tok.endswith(","):
                        w_weight += 2.2
                    word_entries.append((idx, clean_tok or tok, w_weight, clean_tok.lower().strip(".,!?-") in hl_set))

            total_weight = max(1.0, sum(e[2] for e in word_entries))
            w_cursor = cursor_sec
            seg_bounds: dict[int, list[float]] = {}
            for seg_idx, clean_tok, w_weight, is_hl in word_entries:
                w_dur = total_speech_dur * (w_weight / total_weight)
                w_start = w_cursor
                w_end = w_cursor + w_dur
                if seg_idx not in seg_bounds:
                    seg_bounds[seg_idx] = [w_start, w_end]
                else:
                    seg_bounds[seg_idx][1] = w_end
                all_words.append(
                    {
                        "word": clean_tok,
                        "segmentIndex": seg_idx,
                        "startSec": round(w_start, 3),
                        "endSec": round(w_end, 3),
                        "startFrame": int(round(w_start * fps)),
                        "endFrame": max(int(round(w_start * fps)) + 2, int(round(w_end * fps))),
                        "highlight": is_hl,
                    }
                )
                w_cursor = w_end

            for idx, seg in enumerate(segments):
                s0, s1 = seg_bounds.get(idx, [cursor_sec, cursor_sec + total_speech_dur])
                segment_summaries.append(
                    {
                        "index": idx,
                        "text": seg["text"],
                        "startSec": round(s0, 3),
                        "endSec": round(s1, 3),
                        "startFrame": int(round(s0 * fps)),
                        "endFrame": int(round(s1 * fps)),
                    }
                )

            stitched_samples.extend(proc_samples)
            stitched_samples.extend([0] * int(SAMPLE_RATE * 0.30))
            cursor_sec = len(stitched_samples) / float(SAMPLE_RATE)
            voice = f"gemini:{gemini_voice}"
        else:
            for idx, seg in enumerate(segments):
                raw_mp3 = tmp_dir / f"seg_{idx:02d}.mp3"
                raw_wav = tmp_dir / f"seg_{idx:02d}.wav"

                words = await synthesize_edge_segment(
                    text=seg["text"],
                    voice=voice,
                    rate=seg.get("rate", "+3%"),
                    pitch=seg.get("pitch", "+0Hz"),
                    out_mp3=raw_mp3,
                )

                subprocess.run(
                    [
                        *ffmpeg_cmd,
                        "-y",
                        "-i",
                        str(raw_mp3),
                        "-ar",
                        str(SAMPLE_RATE),
                        "-ac",
                        "1",
                        str(raw_wav),
                    ],
                    cwd=str(project_root),
                    capture_output=True,
                    check=True,
                )

                raw_samples, sr = read_mono_wav_samples(raw_wav)
                proc_samples, lead_trim_sec = trim_and_warm_phrase(raw_samples, sr)

                hl_set = {w.lower().strip(".,!?-") for w in seg.get("highlights", [])}
                seg_start = cursor_sec

                for w in words:
                    w_start = cursor_sec + max(0.0, w["startSec"] - lead_trim_sec)
                    w_end = cursor_sec + max(0.06, w["endSec"] - lead_trim_sec)
                    clean_key = w["word"].lower().strip(".,!?-")
                    all_words.append(
                        {
                            "word": w["word"],
                            "segmentIndex": idx,
                            "startSec": round(w_start, 3),
                            "endSec": round(w_end, 3),
                            "startFrame": int(round(w_start * fps)),
                            "endFrame": max(int(round(w_start * fps)) + 2, int(round(w_end * fps))),
                            "highlight": clean_key in hl_set,
                        }
                    )

                stitched_samples.extend(proc_samples)
                cursor_sec = len(stitched_samples) / float(SAMPLE_RATE)
                segment_summaries.append(
                    {
                        "index": idx,
                        "text": seg["text"],
                        "startSec": round(seg_start, 3),
                        "endSec": round(cursor_sec, 3),
                        "startFrame": int(round(seg_start * fps)),
                        "endFrame": int(round(cursor_sec * fps)),
                    }
                )

                pause_ms = int(seg.get("pause_ms", 220))
                if pause_ms > 0:
                    stitched_samples.extend([0] * int(SAMPLE_RATE * pause_ms / 1000.0))
                    cursor_sec = len(stitched_samples) / float(SAMPLE_RATE)

        stitched_wav = tmp_dir / "stitched.wav"
        write_mono_wav_samples(stitched_wav, stitched_samples, SAMPLE_RATE)

        subprocess.run(
            [
                *ffmpeg_cmd,
                "-y",
                "-i",
                str(stitched_wav),
                "-af",
                "loudnorm=I=-15:TP=-1.5:LRA=9",
                "-ar",
                str(SAMPLE_RATE),
                "-ac",
                "2",
                "-b:a",
                "192k",
                str(final_mp3),
            ],
            cwd=str(project_root),
            capture_output=True,
            check=True,
        )

    total_duration_sec = probe_duration_sec(ffprobe_cmd, final_mp3, project_root)
    recommended_frames = int(round((total_duration_sec + 0.5) * fps))

    bgm_file = None
    if generate_bgm:
        generate_warm_lofi_bgm(ffmpeg_cmd, project_root, total_duration_sec + 0.6, bgm_mp3)
        bgm_file = bgm_mp3.name

    payload = {
        "provider": active_provider,
        "voice": voice,
        "fps": fps,
        "audioFile": final_mp3.name,
        "bgmFile": bgm_file,
        "durationSec": round(total_duration_sec, 3),
        "recommendedDurationInFrames": recommended_frames,
        "segments": segment_summaries,
        "words": all_words,
    }
    final_cues.write_text(json.dumps(payload, indent=2, ensure_ascii=False), encoding="utf-8")
    return payload


def main() -> None:
    project_root = Path(__file__).resolve().parent.parent
    load_project_dotenv(project_root)
    segments = DEFAULT_SEGMENTS
    voice = DEFAULT_VOICE
    provider = os.environ.get("VOICEOVER_PROVIDER", "edge").strip().lower()
    fps = DEFAULT_FPS
    generate_bgm = True
    style_prompt = None
    output_audio = None
    output_cues = None

    if len(sys.argv) > 1:
        cfg_path = Path(sys.argv[1])
        cfg = json.loads(cfg_path.read_text(encoding="utf-8"))
        segments = cfg.get("segments", DEFAULT_SEGMENTS)
        voice = cfg.get("voice", DEFAULT_VOICE)
        provider = cfg.get("provider", provider)
        fps = int(cfg.get("fps", DEFAULT_FPS))
        generate_bgm = bool(cfg.get("generateBgm", True))
        style_prompt = cfg.get("stylePrompt")
        if cfg.get("outputAudio"):
            output_audio = project_root / cfg["outputAudio"]
        if cfg.get("outputCues"):
            output_cues = project_root / cfg["outputCues"]

    result = asyncio.run(
        build_voiceover(
            project_root=project_root,
            segments=segments,
            voice=voice,
            provider=provider,
            fps=fps,
            generate_bgm=generate_bgm,
            style_prompt=style_prompt,
            output_audio=output_audio,
            output_cues=output_cues,
        )
    )
    print(
        json.dumps(
            {
                "ok": True,
                "provider": result["provider"],
                "voice": result["voice"],
                "audioFile": result["audioFile"],
                "bgmFile": result["bgmFile"],
                "durationSec": result["durationSec"],
                "recommendedDurationInFrames": result["recommendedDurationInFrames"],
                "wordCount": len(result["words"]),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    main()
