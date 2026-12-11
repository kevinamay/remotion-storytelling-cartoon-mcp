# remotion-storytelling-cartoon-mcp (100% Rust Edition)

Engine video **9:16 Cel-Shaded Cartoon Storytelling**, generator **Voiceover Indonesia Natural (`Gemini 2.5 Flash Aoede`) + Multi-Mood BGM + Synced Foley SFX**, dan **Local MCP Server (7 tools + inline PNG vision)** — dibangun **100% dalam bahasa Rust** (`resvg` + `tiny-skia` + `rayon` + `ureq` + `FFmpeg`) tanpa Node.js, tanpa Python, dan tanpa headless Chromium!

---

## Kenapa 100% Rust?

- **Ciri Khas Aktor Kucing Mochi (`src/cats.rs`)**: Semua karakter/aktor menggunakan kucing mochi bulat menggemaskan yang menyesuaikan peran & gender secara akurat — **Kucing Cowo** (kucing mochi hitam khas bermata cincin emas + kumis putih, lengkap dengan caping & sarung petani, helm proyek pekerja bor, atau peci & syal senja), **Kucing Cewe** (kucing mochi krem-persik berbulu mata lentik, pipi merona, pita/selendang pastel & bakul desa), serta **Anak Kucing** di adegan penutup — lengkap dengan *squash-and-stretch*, kedipan mata natural, ekor goyang, dan ekspresi kaget/khawatir/haru!
- **Komposit Latar Ilustrasi 2D Hand-Painted + VFX Volumetrik (`assets/bg_*.png` + `tiny-skia`)**: Tidak menggunakan bangun datar kaku — 4 latar ilustrasi 2D bergaya *Studio Ghibli × Makoto Shinkai* (desa pagi Porong, kawah gunung lumpur 3/4, penampang geologi bawah tanah, dan senja tanggul) dikomposit paralel di Rust dengan matriks kamera (*Ken Burns zoom/pan/tilt/shake*) yang **mengunci latar, efek uap volumetrik lembut, riak lumpur, kunang-kunang, dan Aktor Kucing Mochi** dalam satu ruang dunia yang menyatu!
- **Render Paralel Multi-Core (`rayon`):** Rasterisasi SVG → RGBA dieksekusi paralel di semua core CPU dan langsung di-pipe ke FFmpeg — jauh lebih cepat dan hemat RAM dibanding browser headless.
- **Audio & Voiceover Engine Murni Rust (`src/audio.rs`):** Panggilan tunggal HTTPS ke **Gemini 2.5 Flash Native Audio (`Aoede`)** dengan prompt murni Bahasa Indonesia, pemotongan *dead-air* lossless, deteksi *speech-island* untuk sinkronisasi kata, serta sintesis BGM piano/suspense multi-mood dan foley SFX langsung di Rust.
- **Native Rust MCP Server (`cartoon-studio mcp`):** Server JSON-RPC 2.0 stdio berkecepatan tinggi dalam satu file `.exe` dengan 7 tool siap pakai (termasuk *inline base64 PNG vision* untuk visual QA).

---

## Struktur Proyek (100% Rust)

```text
remotion-storytelling-cartoon-mcp/
├── Cargo.toml                                # Pure-Rust manifest (resvg, rayon, clap, serde, ureq)
├── src/
│   ├── main.rs                               # CLI entrypoint (`render-video`, `render-still`, `generate-audio`, `mcp`)
│   ├── anim.rs                               # Deterministic `interpolate` & damped harmonic `spring` physics
│   ├── cues.rs                               # Word-level & scene-level cue schema (`data/lapindo-cues.json`)
│   ├── compositor.rs                         # 1080×1920 compositor, 1-word pop captions, vignette, scene cuts
│   ├── renderer.rs                           # Rayon parallel SVG->RGBA rasterizer + 3-layer audio mixer -> FFmpeg MP4
│   ├── audio.rs                              # Gemini Aoede TTS client + WAV speech-island aligner + BGM/SFX synth
│   ├── ffmpeg_util.rs                        # Auto-discovery for `ffmpeg` / `ffprobe`
│   ├── mcp.rs                                # Native Rust MCP Server (JSON-RPC 2.0 over stdio, 7 tools)
│   └── scenes/
│       ├── mod.rs                            # Shared cel-shaded palette & typography constants
│       ├── scene1_village_morning.rs         # Act 1: Pagi Porong, Pak Tani, retakan sawah & semburan awal
│       ├── scene2_mud_crater.rs              # Act 2: Kawah top-down, gelembung, uap, 100°C & 100.000 m³
│       ├── scene3_geology_cross_section.rs   # Act 3: Penampang bawah tanah 2.800 m, GAS/H₂O & blowout
│       └── scene4_sunken_village.rs          # Act 4: Senja di balik tanggul, 16 DESA, ~20 TAHUN & closing
├── data/
│   └── lapindo-cues.json                     # Waveform-aligned 1-word pop caption & scene timestamps
├── public/                                   # Audio 3 lapisan siap render (VO, BGM, SFX)
├── skills/                                   # 9 Agent Skills (termasuk `remotion-storytelling-cartoon`)
├── scripts/
│   └── install-antigravity.ps1               # Build release & pasang Skills + Rust MCP Server ke Antigravity
└── .env.example                              # Template GEMINI_API_KEY
```

---

## Daftar 7 Tool Native Rust MCP Server (`cartoon-studio mcp`)

| Tool | Fungsi |
|---|---|
| `studio_info` | Cek folder proyek Rust, status `data/lapindo-cues.json`, file output di `out/`, dan path FFmpeg |
| `cargo_check` | Menjalankan `cargo check` untuk validasi kompilasi Rust sebelum render |
| `list_compositions` | Menampilkan detail komposisi (`LumpurLapindoStory`, resolusi, fps, durasi, 4 adegan) |
| `render_still` | Render 1 frame ke PNG secara native di Rust + mengembalikan gambar inline (**multimodal vision QA**) |
| `render_video` | Render penuh 1080×1920 30fps MP4 dengan `rayon` paralel + mixing audio 3 lapis |
| `ffmpeg` | Menjalankan perintah `ffmpeg` atau `ffprobe` langsung dari MCP |
| `generate_voiceover` | Membuat ulang narasi **Gemini 2.5 Flash `Aoede`** + BGM multi-mood + foley SFX + cue JSON di Rust |

---

## Quick Start (Windows / Linux / macOS)

1. **Clone & build binary release Rust:**
```powershell
git clone https://github.com/kevinamay/remotion-storytelling-cartoon-mcp.git
cd remotion-storytelling-cartoon-mcp
cargo build --release
```

2. **Render frame QA (instan, < 0,3 detik):**
```powershell
.\target\release\cartoon-studio.exe render-still --frame 435 --scale 0.5 --out out/qa_s1.png
```

3. **Render video final 1080×1920 MP4 (Lumpur Lapindo, 79,6 detik):**
```powershell
.\target\release\cartoon-studio.exe render-video --out out/lumpur-lapindo.mp4
```

4. **(Opsional) Generate ulang voiceover Gemini `Aoede` + BGM + SFX + cues:**
```powershell
Copy-Item .env.example .env
# Isi GEMINI_API_KEY kamu di .env (gitignored)
.\target\release\cartoon-studio.exe generate-audio
```

5. **Pasang 9 Skills & Native Rust MCP Server ke Antigravity:**
```powershell
powershell -ExecutionPolicy Bypass -File scripts/install-antigravity.ps1
```

### Konfigurasi Manual MCP (Antigravity / Claude Desktop / Cursor)
```json
{
  "mcpServers": {
    "cartoon-studio-rust": {
      "command": "C:\\path\\to\\remotion-storytelling-cartoon-mcp\\target\\release\\cartoon-studio.exe",
      "args": ["mcp"],
      "env": {
        "CARTOON_PROJECT_DIR": "C:\\path\\to\\remotion-storytelling-cartoon-mcp"
      }
    }
  }
}
```
