# remotion-storytelling-cartoon-mcp

Paket lengkap **Remotion Storytelling Cartoon Skills (9 Agent Skills)**, **Local Remotion MCP Server (7 tools + inline PNG vision + natural voiceover)**, dan **9:16 Cel-Shaded Cartoon Video Studio** (React + TypeScript → `.mp4`) untuk membuat video storytelling kartun bergaya *D'Mation Studio* (seperti kisah *Lumpur Lapindo*), *Sketch Explainer* 9:16, dan *Kinetic Typography* 16:9 secara 100% gratis untuk penggunaan personal/indie.

---

## Fitur Utama

- **4-Act Cel-Shaded Cartoon Storytelling (`LumpurLapindoStory`)**: Adegan SVG kartun dengan outline hitam tebal (`#1B1410`), *camera shake*, tampilan *top-down* kawah lumpur, penampang geologi bawah tanah (`2.800 m`, `GAS`, `H₂O`), *big yellow impact callouts*, dan **1-word viral pop captions** di *safe zone* Reels/TikTok/Shorts.
- **Voiceover Perempuan Indonesia Ultra-Natural**: Menggunakan **Gemini 2.5 Flash Native Audio TTS (`Aoede`)** dengan prompt murni Bahasa Indonesia + rantai audio *lossless* bersih (beserta fallback gratis `en-US-EmmaMultilingualNeural`), lengkap dengan deteksi *speech-island* dari waveform untuk sinkronisasi kata.
- **3-Layer Sound Design**: Narasi + BGM piano/suspense multi-mood + foley SFX tersinkron.
- **9 Agent Skills Siap Pasang** untuk Antigravity / Claude / Cursor, termasuk `remotion-storytelling-cartoon` dan `remotion-natural-voiceover`.
- **7-Tool Local MCP Server (`remotion`)** dengan *multimodal inline PNG vision QA* dan generator voiceover otomatis.

---

## Struktur Repository

```text
remotion-storytelling-cartoon-mcp/
├── mcp-server/
│   └── index.mjs                         # Local MCP Server (stdio, 7 tools + inline PNG vision + voiceover)
├── skills/                               # 9 Agent Skills siap pasang
│   ├── remotion-storytelling-cartoon/    # 9:16 cel-shaded 4-act cartoon storytelling + BGM/SFX + pop captions
│   ├── remotion-natural-voiceover/       # Human-like Indonesian female voiceover (Gemini Aoede) + word sync
│   ├── remotion-video-studio/            # Workflow playbook + Reels 9:16 safe zones + visual QA
│   ├── remotion-best-practices/          # Official Remotion best practices
│   ├── remotion-captions/                # Transcribing & animating captions
│   ├── remotion-elements/                # Reusable Remotion Elements components
│   ├── remotion-multimedia/              # Mediabunny & audio/video workflows
│   ├── remotion-render/                  # MP4/WebM/GIF/still & OTIO rendering guide
│   └── remotion-studio/                  # Previewing in Remotion Studio
├── src/
│   ├── index.ts                          # Remotion entrypoint
│   ├── Root.tsx                          # Registered compositions
│   ├── data/                             # Word-level cue JSONs (lapindo-cues.json, voiceover-cues.json)
│   └── compositions/
│       ├── LumpurLapindoStory.tsx        # 9:16 (1080x1920) Cel-Shaded Cartoon Documentary (4 scenes + 3-layer audio)
│       ├── lapindo/                      # 4 modular cel-shaded animated SVG scenes
│       ├── SketchExplainerReel.tsx       # 9:16 (1080x1920) Sketch Explainer + Karaoke Captions
│       └── KineticStudio16x9.tsx         # 16:9 (1920x1080) Kinetic Typography Studio
├── scripts/
│   ├── generate-lapindo-audio.py         # Gemini Aoede dramatic narration + multi-mood BGM + foley SFX + cues
│   ├── generate-voiceover.py             # Reusable Indonesian natural voiceover generator
│   └── install-antigravity.ps1           # Installer 1-klik ke ~/.gemini/config/
├── public/                               # Pre-generated sample audio (VO, BGM, SFX)
├── .env.example                          # Template variabel environment (GEMINI_API_KEY)
├── remotion.config.ts
├── package.json
└── tsconfig.json
```

---

## Daftar 7 Tool MCP Server (`remotion`)

| Tool | Fungsi |
|---|---|
| `remotion_studio_info` | Cek folder proyek, daftar komposisi, file output di `out/`, dan status server Remotion Studio |
| `remotion_typecheck` | Menjalankan `tsc --noEmit` untuk validasi kode TypeScript sebelum render |
| `remotion_list_compositions` | Menampilkan semua komposisi terdaftar (`id`, resolusi, `fps`, durasi frame) |
| `remotion_render_still` | Render 1 frame ke PNG + mengembalikan gambar inline (**multimodal vision QA**) |
| `remotion_render_video` | Render komposisi langsung ke `.mp4` / `.webm` / `.gif` (Chromium + FFmpeg bawaan Remotion) |
| `remotion_ffmpeg` | Menjalankan `ffmpeg` / `ffprobe` bawaan Remotion tanpa instalasi FFmpeg terpisah |
| `remotion_generate_voiceover` | Membuat voiceover perempuan natural (**Gemini 2.5 Flash `Aoede`** / fallback `EmmaMultilingualNeural`) + BGM + timestamp JSON |

---

## Quick Start (Windows / Antigravity)

1. **Clone repository & install dependensi:**
```powershell
git clone https://github.com/kevinamay/remotion-storytelling-cartoon-mcp.git
cd remotion-storytelling-cartoon-mcp
npm install
```

2. **(Opsional) Siapkan `.env` untuk generate voiceover Gemini 2.5 Flash `Aoede` baru:**
```powershell
Copy-Item .env.example .env
# Isi GEMINI_API_KEY kamu di dalam file .env (file .env sudah masuk .gitignore)
python -m venv .venv
.\.venv\Scripts\pip install -r requirements.txt
```

3. **Pasang semua 9 Skills & daftarkan MCP Server `remotion` ke Antigravity:**
```powershell
npm run install:antigravity
```

4. **Preview live di Remotion Studio:**
```powershell
npm run dev
```

5. **Render langsung ke `.mp4`:**
```powershell
npm run render:lapindo # 9:16 LumpurLapindoStory  -> out/lumpur-lapindo.mp4
npm run render:reel    # 9:16 SketchExplainerReel -> out/sketch-reel.mp4
npm run render:studio  # 16:9 KineticStudio16x9   -> out/kinetic-studio.mp4
```

### Konfigurasi Manual MCP (Claude Desktop / Cursor / Klien MCP Lain)
```json
{
  "mcpServers": {
    "remotion": {
      "command": "node",
      "args": ["C:\\path\\to\\remotion-storytelling-cartoon-mcp\\mcp-server\\index.mjs"],
      "env": {
        "REMOTION_PROJECT_DIR": "C:\\path\\to\\remotion-storytelling-cartoon-mcp"
      }
    }
  }
}
```
