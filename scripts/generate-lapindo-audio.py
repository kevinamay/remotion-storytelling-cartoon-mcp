#!/usr/bin/env python3
"""
Generate dramatic Indonesian female storytelling voiceover (Gemini Aoede, lossless clean chain),
waveform-aligned word cues (for crisp 1-word viral pop captions that respect real dramatic pauses),
multi-mood cinematic BGM, and synced foley SFX for the Lumpur Lapindo 9:16 story video.
"""

import array
import base64
import json
import math
import os
import random
import subprocess
import sys
import tempfile
import urllib.request
import wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SAMPLE_RATE = 44100
FPS = 30

# 4-Act Storytelling Script (Lumpur Lapindo, 29 Mei 2006)
SCENES = [
    {
        "id": "village_morning",
        "title": "29 Mei 2006 — Porong, Sidoarjo",
        "text": (
            "Dua puluh sembilan Mei dua ribu enam. "
            "Pagi di Porong, Sidoarjo, awalnya terasa biasa saja. "
            "Sampai tiba-tiba, sawah di pinggir kampung mulai retak, "
            "dan menyemburkan lumpur panas."
        ),
        "highlights": ["Mei", "Porong", "Sidoarjo", "retak", "lumpur", "panas"],
    },
    {
        "id": "mud_crater",
        "title": "Semburan Tak Berhenti",
        "text": (
            "Awalnya, warga mengira cuma semburan kecil. "
            "Sehari, tak berhenti. "
            "Sebulan, justru makin deras. "
            "Suhunya seratus derajat. "
            "Volumenya menembus seratus ribu meter kubik, setiap hari."
        ),
        "highlights": ["kecil", "berhenti", "deras", "seratus", "derajat", "ribu", "setiap", "hari"],
    },
    {
        "id": "geology_cross_section",
        "title": "Tekanan 2.800 Meter",
        "text": (
            "Di kedalaman hampir tiga ribu meter, tersimpan lapisan lumpur purba bertekanan ekstrem. "
            "Saat tekanan itu menemukan celah ke permukaan, "
            "bumi seperti membuka katup raksasa yang tak lagi bisa ditutup."
        ),
        "highlights": ["tiga", "ribu", "meter", "ekstrem", "celah", "raksasa", "ditutup"],
    },
    {
        "id": "sunken_village",
        "title": "Hampir 20 Tahun Mengalir",
        "text": (
            "Enam belas desa perlahan menghilang. "
            "Puluhan ribu warga harus meninggalkan rumah, yang kini tinggal atap di balik tanggul. "
            "Hingga hari ini, hampir dua puluh tahun berlalu, lumpur itu masih terus mengalir. "
            "Mengingatkan kita, betapa kecilnya manusia di hadapan tenaga bumi."
        ),
        "highlights": ["Enam", "belas", "desa", "menghilang", "rumah", "tanggul", "dua", "puluh", "tahun", "mengalir", "tenaga", "bumi"],
    },
]


def load_dotenv() -> None:
    env_p = ROOT / ".env"
    if not env_p.exists():
        return
    for line in env_p.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        k, v = line.split("=", 1)
        k, v = k.strip(), v.strip().strip('"').strip("'")
        if k and v and k not in os.environ:
            os.environ[k] = v


def find_bin(name: str) -> str:
    scope = ROOT / "node_modules" / "@remotion"
    exe = f"{name}.exe" if os.name == "nt" else name
    for d in sorted(scope.glob("compositor-*")):
        p = d / exe
        if p.exists():
            return str(p)
    return name


def read_mono_wav(path: Path) -> tuple[array.array, int]:
    with wave.open(str(path), "rb") as wf:
        sr = wf.getframerate()
        raw = wf.readframes(wf.getnframes())
    s = array.array("h")
    s.frombytes(raw)
    return s, sr


def write_wav(path: Path, samples: array.array, channels: int, sr: int = SAMPLE_RATE) -> None:
    with wave.open(str(path), "wb") as wf:
        wf.setnchannels(channels)
        wf.setsampwidth(2)
        wf.setframerate(sr)
        wf.writeframes(samples.tobytes())


def trim_clean(samples: array.array, sr: int, threshold: int = 200, pad_ms: int = 35) -> array.array:
    n = len(samples)
    if n == 0:
        return samples
    s0 = 0
    while s0 < n and abs(samples[s0]) < threshold:
        s0 += 1
    s1 = n - 1
    while s1 > s0 and abs(samples[s1]) < threshold:
        s1 -= 1
    pad = int(sr * pad_ms / 1000.0)
    a = max(0, s0 - pad)
    b = min(n, s1 + pad + 1)
    out = array.array("h", samples[a:b])
    fade = min(int(sr * 0.008), len(out) // 4)
    for i in range(fade):
        g = i / float(fade)
        out[i] = int(round(out[i] * g))
        out[len(out) - 1 - i] = int(round(out[len(out) - 1 - i] * g))
    return out


def synthesize_gemini_aoede(full_script: str, api_key: str, out_wav: Path) -> None:
    prompt = (
        "Bacakan kisah dokumenter pendek berikut dengan suara narator perempuan Indonesia yang hangat, "
        "tenang, ekspresif, dan penuh penghayatan—seperti pencerita kisah nyata atau dokumenter sains pendek yang memikat. "
        "Jangan terdengar seperti iklan, robot, atau pembaca berita yang kaku. "
        "Gunakan artikulasi bahasa Indonesia asli yang sangat halus dan jernih, jeda dramatis yang terasa alami di setiap titik dan koma, "
        "sedikit menegangkan di bagian semburan dan tekanan bumi, lalu melambat hangat dan menyentuh di bagian akhir:\n\n"
        + full_script
    )
    url = (
        "https://generativelanguage.googleapis.com/v1beta/models/"
        f"gemini-2.5-flash-preview-tts:generateContent?key={api_key}"
    )
    payload = {
        "contents": [{"parts": [{"text": prompt}]}],
        "generationConfig": {
            "responseModalities": ["AUDIO"],
            "speechConfig": {
                "voiceConfig": {
                    "prebuiltVoiceConfig": {"voiceName": "Aoede"}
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
    with urllib.request.urlopen(req, timeout=120) as resp:
        data = json.loads(resp.read().decode("utf-8"))
    pcm = base64.b64decode(data["candidates"][0]["content"]["parts"][0]["inlineData"]["data"])
    with wave.open(str(out_wav), "wb") as wf:
        wf.setnchannels(1)
        wf.setsampwidth(2)
        wf.setframerate(24000)
        wf.writeframes(pcm)


def detect_speech_islands(samples: array.array, sr: int, lead_sec: float) -> list[tuple[float, float]]:
    """Find active speech intervals separated by genuine pauses (>= 220ms) for accurate caption alignment."""
    win = int(sr * 0.02)  # 20ms frame
    rms_list = []
    for i in range(0, len(samples), win):
        chunk = samples[i : i + win]
        if not chunk:
            break
        acc = sum(x * x for x in chunk)
        rms = math.sqrt(acc / len(chunk))
        rms_list.append(rms)

    if not rms_list:
        return [(lead_sec, lead_sec + len(samples) / float(sr))]

    # Adaptive speech threshold
    sorted_rms = sorted(rms_list)
    p90 = sorted_rms[int(0.90 * (len(sorted_rms) - 1))]
    thresh = max(240.0, p90 * 0.08)

    active = [r > thresh for r in rms_list]
    # Close tiny gaps < 220ms (11 windows) so intra-word stops stay merged
    min_gap = 11
    i = 0
    while i < len(active):
        if not active[i]:
            j = i
            while j < len(active) and not active[j]:
                j += 1
            if i > 0 and j < len(active) and (j - i) < min_gap:
                for k in range(i, j):
                    active[k] = True
            i = j
        else:
            i += 1

    islands = []
    i = 0
    while i < len(active):
        if active[i]:
            j = i
            while j < len(active) and active[j]:
                j += 1
            t0 = lead_sec + i * 0.02
            t1 = lead_sec + j * 0.02
            if t1 - t0 >= 0.08:
                islands.append((t0, t1))
            i = j
        else:
            i += 1
    return islands or [(lead_sec, lead_sec + len(samples) / float(sr))]


def align_words_to_waveform(
    scenes: list[dict],
    islands: list[tuple[float, float]],
    fps: int,
) -> tuple[list[dict], list[dict]]:
    """
    Distribute words across actual detected spoken waveform islands (excluding silent dramatic pauses!),
    so 1-word captions NEVER slide ahead during pauses and stay tightly locked to speech.
    """
    word_items = []
    for s_idx, sc in enumerate(scenes):
        hl = {w.lower().strip(".,!?-") for w in sc["highlights"]}
        for tok in [t for t in sc["text"].split() if t.strip()]:
            clean = tok.strip(".,!?")
            # Syllable-like acoustic weight (Indonesian vowels correlate strongly with spoken duration)
            vowels = sum(1 for ch in clean.lower() if ch in "aiueo")
            weight = max(1.4, vowels * 1.15 + len(clean) * 0.35)
            if tok.endswith((".", "!", "?")):
                weight += 0.6
            elif tok.endswith(","):
                weight += 0.3
            word_items.append((s_idx, clean or tok, weight, clean.lower().strip(".,!?-") in hl))

    total_speech_time = sum(b - a for a, b in islands)
    total_weight = sum(w[2] for w in word_items)

    # Map cumulative speech time -> real wall-clock timestamp skipping pauses
    def speech_to_wall(st: float) -> float:
        rem = max(0.0, min(total_speech_time, st))
        for a, b in islands:
            span = b - a
            if rem <= span + 1e-6:
                return a + rem
            rem -= span
        return islands[-1][1]

    words_out = []
    scene_bounds: dict[int, list[float]] = {}
    cum_w = 0.0
    for s_idx, word, weight, is_hl in word_items:
        st0 = total_speech_time * (cum_w / total_weight)
        cum_w += weight
        st1 = total_speech_time * (cum_w / total_weight)
        t0 = speech_to_wall(st0)
        t1 = max(t0 + 0.08, speech_to_wall(st1))
        if s_idx not in scene_bounds:
            scene_bounds[s_idx] = [t0, t1]
        else:
            scene_bounds[s_idx][1] = t1
        f0 = int(round(t0 * fps))
        f1 = max(f0 + 2, int(round(t1 * fps)))
        words_out.append({
            "word": word,
            "sceneIndex": s_idx,
            "startSec": round(t0, 3),
            "endSec": round(t1, 3),
            "startFrame": f0,
            "endFrame": f1,
            "highlight": is_hl,
        })

    scenes_out = []
    for s_idx, sc in enumerate(scenes):
        a, b = scene_bounds[s_idx]
        # Seamless scene boundary transitions (scene starts right where previous ended)
        start_s = 0.0 if s_idx == 0 else (scene_bounds[s_idx - 1][1] + a) / 2.0
        end_s = (
            b + 1.2
            if s_idx == len(scenes) - 1
            else (b + scene_bounds[s_idx + 1][0]) / 2.0
        )
        scenes_out.append({
            "index": s_idx,
            "id": sc["id"],
            "title": sc["title"],
            "startSec": round(start_s, 3),
            "endSec": round(end_s, 3),
            "startFrame": int(round(start_s * fps)),
            "endFrame": int(round(end_s * fps)),
        })

    return scenes_out, words_out


def build_cinematic_bgm_and_sfx(
    ffmpeg_bin: str,
    total_dur: float,
    scenes_meta: list[dict],
    words_meta: list[dict],
    out_bgm: Path,
    out_sfx: Path,
) -> None:
    """
    Build two rich stereo tracks:
    1) Cinematic piano + subtle suspense drone score that shifts mood per scene
       (calm village -> tense eruption -> deep subsurface mystery -> poignant emotional piano ending).
    2) Synced foley SFX track (earth tremor boom, steam hiss, bubbling mud, pressure riser, emotional swell).
    """
    n_samples = int(math.ceil((total_dur + 0.8) * SAMPLE_RATE))
    bgm_l = [0.0] * n_samples
    bgm_r = [0.0] * n_samples

    s1_t = scenes_meta[1]["startSec"]
    s2_t = scenes_meta[2]["startSec"]
    s3_t = scenes_meta[3]["startSec"]

    # Minor/cinematic piano progression (D minor -> Bbmaj7 -> Gm7 -> Asus4/A)
    chords = [
        [146.83, 220.00, 261.63, 349.23],  # Dm7
        [116.54, 174.61, 220.00, 293.66],  # Bbmaj7
        [196.00, 233.08, 293.66, 349.23],  # Gm7
        [110.00, 164.81, 220.00, 261.63],  # Am/A
    ]
    # Sparse melancholic high piano melody notes
    melody = [587.33, 523.25, 440.00, 523.25, 659.25, 587.33, 523.25, 440.00]

    bar_sec = 4.0
    fade_in = int(1.0 * SAMPLE_RATE)
    fade_out = int(2.2 * SAMPLE_RATE)

    for i in range(n_samples):
        t = i / float(SAMPLE_RATE)
        bar_f = t / bar_sec
        c_idx = int(bar_f) % len(chords)
        loc = (bar_f - math.floor(bar_f)) * bar_sec

        # Mood envelope: calm (0..s1), tense pulse (s1..s3), warm poignant piano (s3..end)
        in_tense = 1.0 if (s1_t - 0.5 <= t <= s3_t) else 0.0
        in_ending = min(1.0, max(0.0, (t - (s3_t - 1.0)) / 2.0))

        # Piano pad chord
        env = min(1.0, loc / 0.12) * math.exp(-loc * (0.48 if in_ending > 0.5 else 0.62))
        cl, cr = 0.0, 0.0
        for ni, f in enumerate(chords[c_idx]):
            ph = 2.0 * math.pi * f * t
            tone = math.sin(ph) + 0.22 * math.sin(2.0 * ph) * math.exp(-loc * 1.4)
            pan = 0.30 + 0.40 * (ni / 3.0)
            cl += tone * (1.0 - pan)
            cr += tone * pan

        # Soft high piano drop every 2 seconds (stronger in calm intro & emotional ending)
        m_pos = t / 2.0
        m_idx = int(m_pos) % len(melody)
        m_loc = (m_pos - math.floor(m_pos)) * 2.0
        m_env = min(1.0, m_loc / 0.025) * math.exp(-m_loc * 1.8)
        m_freq = melody[m_idx]
        m_tone = (math.sin(2.0 * math.pi * m_freq * t) + 0.15 * math.sin(4.0 * math.pi * m_freq * t)) * m_env
        m_gain = 0.22 * (1.0 - 0.55 * in_tense + 0.35 * in_ending)

        # Low cinematic suspense drone & heartbeat pulse during Scenes 2 & 3
        drone = 0.0
        if in_tense > 0.0:
            pulse = 0.5 + 0.5 * math.sin(2.0 * math.pi * 1.15 * t)
            drone = (0.38 * math.sin(2.0 * math.pi * 73.42 * t) + 0.18 * math.sin(2.0 * math.pi * 110.0 * t)) * (0.55 + 0.45 * pulse)

        master = 0.13
        if i < fade_in:
            master *= i / float(fade_in)
        elif i > n_samples - fade_out:
            master *= max(0.0, (n_samples - i) / float(fade_out))

        bgm_l[i] = (cl * 0.28 + m_tone * m_gain * 0.6 + drone * 0.42) * master
        bgm_r[i] = (cr * 0.28 + m_tone * m_gain * 0.4 + drone * 0.42) * master

    # Build synced Foley SFX track
    sfx_l = [0.0] * n_samples
    sfx_r = [0.0] * n_samples
    rng = random.Random(20060529)

    def add_rumble(start_s: float, dur_s: float, amp: float, base_hz: float = 48.0) -> None:
        i0 = max(0, int(start_s * SAMPLE_RATE))
        i1 = min(n_samples, int((start_s + dur_s) * SAMPLE_RATE))
        lp = 0.0
        for idx in range(i0, i1):
            lt = (idx - i0) / float(SAMPLE_RATE)
            env = min(1.0, lt / 0.12) * math.exp(-lt / max(0.3, dur_s * 0.45))
            noise = rng.uniform(-1.0, 1.0)
            lp = lp * 0.94 + noise * 0.06
            sub = math.sin(2.0 * math.pi * (base_hz - 12.0 * (lt / dur_s)) * lt)
            val = (sub * 0.65 + lp * 1.8) * amp * env
            sfx_l[idx] += val
            sfx_r[idx] += val

    def add_steam_hiss(start_s: float, dur_s: float, amp: float) -> None:
        i0 = max(0, int(start_s * SAMPLE_RATE))
        i1 = min(n_samples, int((start_s + dur_s) * SAMPLE_RATE))
        prev = 0.0
        lp = 0.0
        for idx in range(i0, i1):
            lt = (idx - i0) / float(SAMPLE_RATE)
            env = math.sin(math.pi * min(1.0, lt / dur_s))
            n = rng.uniform(-1.0, 1.0)
            # Band-pass hiss
            hp = n - prev * 0.85
            prev = n
            lp = lp * 0.72 + hp * 0.28
            val = lp * amp * env
            sfx_l[idx] += val * 0.92
            sfx_r[idx] += val * 1.08

    def add_pop_tick(at_s: float, amp: float = 0.14, freq: float = 520.0) -> None:
        i0 = max(0, int(at_s * SAMPLE_RATE))
        i1 = min(n_samples, int((at_s + 0.09) * SAMPLE_RATE))
        for idx in range(i0, i1):
            lt = (idx - i0) / float(SAMPLE_RATE)
            env = math.exp(-lt * 45.0)
            val = math.sin(2.0 * math.pi * freq * (1.0 - lt * 4.0) * lt) * amp * env
            sfx_l[idx] += val
            sfx_r[idx] += val

    # Find keyword timestamps for accurate foley cues
    def find_word_sec(keyword: str, fallback: float) -> float:
        kw = keyword.lower()
        for w in words_meta:
            if w["word"].lower() == kw:
                return w["startSec"]
        return fallback

    crack_t = find_word_sec("retak", scenes_meta[0]["endSec"] - 2.0)
    steam_t = find_word_sec("menyemburkan", crack_t + 0.8)
    deg_t = find_word_sec("seratus", scenes_meta[1]["startSec"] + 4.5)
    deep_t = scenes_meta[2]["startSec"]
    valve_t = find_word_sec("raksasa", scenes_meta[2]["endSec"] - 2.2)
    end_t = scenes_meta[3]["startSec"]

    # 1. Earth crack boom + hot mud steam hiss in Scene 1
    add_rumble(crack_t - 0.05, 1.6, amp=0.30, base_hz=54.0)
    add_steam_hiss(steam_t, 2.2, amp=0.11)

    # 2. Bubbling rumble + impact ticks on dramatic stats in Scene 2
    add_rumble(scenes_meta[1]["startSec"], 3.2, amp=0.14, base_hz=42.0)
    add_pop_tick(deg_t, amp=0.16, freq=580.0)
    add_pop_tick(find_word_sec("ribu", deg_t + 2.0), amp=0.18, freq=640.0)

    # 3. Underground pressure rumble + eruption whoosh in Scene 3
    add_rumble(deep_t, 4.5, amp=0.18, base_hz=38.0)
    add_steam_hiss(valve_t - 0.3, 2.6, amp=0.12)
    add_rumble(valve_t, 2.0, amp=0.26, base_hz=50.0)

    # 4. Soft poignant transition boom at Scene 4
    add_rumble(end_t, 1.8, amp=0.16, base_hz=44.0)

    def encode_stereo(l_arr: list[float], r_arr: list[float], out_mp3: Path) -> None:
        pcm = array.array("h", [0] * (n_samples * 2))
        for i in range(n_samples):
            pcm[2 * i] = int(max(-32767, min(32767, round(l_arr[i] * 32767.0))))
            pcm[2 * i + 1] = int(max(-32767, min(32767, round(r_arr[i] * 32767.0))))
        with tempfile.TemporaryDirectory() as tmp:
            w = Path(tmp) / "trk.wav"
            write_wav(w, pcm, 2, SAMPLE_RATE)
            subprocess.run(
                [ffmpeg_bin, "-y", "-i", str(w), "-ar", str(SAMPLE_RATE), "-ac", "2", "-b:a", "160k", str(out_mp3)],
                cwd=str(ROOT), capture_output=True, check=True,
            )

    encode_stereo(bgm_l, bgm_r, out_bgm)
    encode_stereo(sfx_l, sfx_r, out_sfx)


def main() -> None:
    load_dotenv()
    api_key = os.environ.get("GEMINI_API_KEY") or os.environ.get("GOOGLE_API_KEY")
    if not api_key:
        raise RuntimeError("GEMINI_API_KEY not found in .env or environment")

    ffmpeg_bin = find_bin("ffmpeg")
    ffprobe_bin = find_bin("ffprobe")
    pub = ROOT / "public"
    data_dir = ROOT / "src" / "data"
    pub.mkdir(parents=True, exist_ok=True)
    data_dir.mkdir(parents=True, exist_ok=True)

    out_vo = pub / "lapindo-vo.mp3"
    out_bgm = pub / "lapindo-bgm.mp3"
    out_sfx = pub / "lapindo-sfx.mp3"
    out_cues = data_dir / "lapindo-cues.json"

    full_script = " ".join(s["text"] for s in SCENES)
    lead_sec = 0.45

    with tempfile.TemporaryDirectory(prefix="lapindo_vo_") as tmp:
        tmp_dir = Path(tmp)
        wav24 = tmp_dir / "raw24.wav"
        wav44 = tmp_dir / "raw44.wav"
        synthesize_gemini_aoede(full_script, api_key, wav24)
        subprocess.run(
            [ffmpeg_bin, "-y", "-i", str(wav24), "-ar", str(SAMPLE_RATE), "-ac", "1", str(wav44)],
            cwd=str(ROOT), capture_output=True, check=True,
        )
        raw_s, sr = read_mono_wav(wav44)
        clean_s = trim_clean(raw_s, sr)

        islands = detect_speech_islands(clean_s, sr, lead_sec)
        scenes_meta, words_meta = align_words_to_waveform(SCENES, islands, FPS)

        stitched = array.array("h", [0] * int(sr * lead_sec))
        stitched.extend(clean_s)
        stitched.extend([0] * int(sr * 1.4))  # Poignant outro breathing tail

        stitched_wav = tmp_dir / "stitched.wav"
        write_wav(stitched_wav, stitched, 1, sr)
        subprocess.run(
            [
                ffmpeg_bin, "-y", "-i", str(stitched_wav),
                "-af", "loudnorm=I=-15:TP=-1.5:LRA=9",
                "-ar", str(SAMPLE_RATE), "-ac", "2", "-b:a", "192k", str(out_vo),
            ],
            cwd=str(ROOT), capture_output=True, check=True,
        )

    dur = float(
        subprocess.run(
            [ffprobe_bin, "-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1", str(out_vo)],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
    )
    total_frames = int(round(dur * FPS))
    scenes_meta[-1]["endSec"] = round(dur, 3)
    scenes_meta[-1]["endFrame"] = total_frames

    build_cinematic_bgm_and_sfx(ffmpeg_bin, dur, scenes_meta, words_meta, out_bgm, out_sfx)

    payload = {
        "voice": "gemini:Aoede",
        "fps": FPS,
        "durationSec": round(dur, 3),
        "durationInFrames": total_frames,
        "audioFile": out_vo.name,
        "bgmFile": out_bgm.name,
        "sfxFile": out_sfx.name,
        "speechIslandsCount": len(islands),
        "scenes": scenes_meta,
        "words": words_meta,
    }
    out_cues.write_text(json.dumps(payload, indent=2, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({
        "ok": True,
        "voice": payload["voice"],
        "durationSec": payload["durationSec"],
        "durationInFrames": total_frames,
        "speechIslands": len(islands),
        "wordCount": len(words_meta),
        "scenes": [(s["id"], s["startSec"], s["endSec"]) for s in scenes_meta],
    }, indent=2))


if __name__ == "__main__":
    main()
