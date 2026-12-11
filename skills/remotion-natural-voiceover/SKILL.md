---
name: remotion-natural-voiceover
description: >-
  Use when adding an ultra-natural, human-sounding Indonesian (or English) female creator voiceover
  to a Remotion video without sounding like AI — using Gemini 2.5 Flash Native Audio TTS (`Aoede` /
  `Leda` / `Kore` / `Zephyr`) with single-call conversational acting prompts, automatic `.env` key
  loading, warm studio vocal mastering, soft lo-fi BGM, and karaoke caption synchronization
  (with `en-US-EmmaMultilingualNeural` as zero-key fallback).
---

# Natural Human-Like Voiceover for Remotion Videos (Gemini Native Audio TTS)

## Primary Engine (Recommended — Cleanest, Most Natural Indonesian Female Creator Voice)
- **Model:** `gemini-2.5-flash-preview-tts` (Google AI Studio — free tier available via `GEMINI_API_KEY`; note `gemini-2.5-pro-preview-tts` is stricter on free-tier RPM/429)
- **Recommended Female Voice:**
  - `Aoede` *(default — BEST verified Indonesian articulation & warmth!)* — clear, natural, warm Indonesian female conversational voice with zero artificial sheen
  - Avoid `Leda` for Indonesian (tends to sound thinner/over-acted in Bahasa Indonesia); `Kore` can occasionally slip on rapid Indonesian syllables — always verify by listening.
- **Zero-API-Key Fallback:** `provider: "edge"` using Microsoft's conversational Copilot voice `en-US-EmmaMultilingualNeural` (never use stiff legacy `id-ID-GadisNeural`).

## 5 Rules for Truly Human Voiceover (Hard-Won Quality Rules)
1. **Single-Call Full Script Generation:** Send the entire conversational script in **one single Gemini TTS call** so breath transitions, sentence cadence, and smiling energy flow naturally from start to finish (and uses only 1 API request).
2. **Always Prompt in PURE INDONESIAN (Never English Director Notes for Indonesian Scripts!):**
   English-language `# AUDIO PROFILE` / `## DIRECTOR NOTES` prompts bias Gemini toward a slightly foreign or over-acted Indonesian articulation. Instead, use a short, natural **pure Indonesian** conversational direction:
   > *"Ngobrol ringan dan natural seperti perempuan muda Jakarta yang sedang cerita santai sambil ngopi sama sahabatnya. Artikulasi bahasa Indonesia asli yang luwes, intonasi hangat tidak berlebihan, jeda napas tipis yang alami, sama sekali tidak kaku:"*
   *(Alternative intimate tone: "Ucapkan dengan suara perempuan Indonesia yang sangat alami, hangat, dan apa adanya, seperti sedang mengirim voice note santai ke teman dekat. Jangan terdengar seperti iklan atau presenter:")*
3. **Write Natural Spoken Indonesian (Never Ad Copy!):**
   - Use relaxed, everyday conversational sentences (*"Eh, tau nggak sih?"*, *"nggak perlu lagi"*, *"tinggal tulis idenya aja"*, *"Seriusan ngebantu banget sih. Yuk..."*).
   - Avoid stiff spoken abbreviations (write *"tinggal upload"* instead of robotic *"MP4"*).
4. **NO Destructive DSP / `tanh` on Gemini Native Audio!**
   - Gemini 2.5 Native Audio is already studio-clean. Applying heavy 1-pole EQ or `tanh` saturation degrades clarity and adds an artificial "processed AI" texture.
   - Use lossless silence trimming (`trim_clean_phrase`) + clean `44.1kHz` resample + broadcast `loudnorm=I=-15:TP=-1.5:LRA=9` ONLY, paired with the soft warm lo-fi chord bed (`public/bgm.mp3`, `volume={0.22}`).
5. **Keep API Keys Strictly Local in `.env`:**
   - Store `GEMINI_API_KEY=...` and `VOICEOVER_PROVIDER=gemini` inside project root `.env`.
   - Always verify `.env` and `.env.*` are in `.gitignore` — **never** commit or print API keys.

## Usage

### Setup `.env` (Once Per Machine)
Create `.env` in the project root (ignored by Git):
```env
GEMINI_API_KEY=your_google_ai_studio_key
VOICEOVER_PROVIDER=gemini
```

### Option A — Via Local `remotion` MCP Tool (`remotion_generate_voiceover`)
```json
{
  "provider": "auto",
  "voice": "Aoede",
  "generateBgm": true,
  "stylePrompt": "Baca naskah berikut seperti konten kreator perempuan muda Indonesia yang santai, ceria, dan akrab sama teman di Reels:",
  "segments": [
    {
      "text": "Eh, tau nggak sih? Sekarang bikin video explainer keren tuh, nggak perlu lagi ngedit manual berjam-jam.",
      "highlights": ["video", "explainer", "manual"]
    },
    {
      "text": "Tinggal tulis ide kamu aja, semua grafik, animasi, sampai caption karaoke-nya langsung jadi video siap upload!",
      "highlights": ["grafik", "animasi", "caption", "karaoke-nya", "siap", "upload"]
    },
    {
      "text": "Seru banget kan? Yuk, langsung cobain konsep videomu sekarang!",
      "highlights": ["Seru", "cobain", "sekarang"]
    }
  ]
}
```
*(In `"auto"` mode, the generator automatically uses **Gemini 2.5 Flash Native Audio TTS** whenever `GEMINI_API_KEY` is present in `.env` or environment variables, and falls back to `en-US-EmmaMultilingualNeural` otherwise.)*

### Option B — Via CLI Script
```powershell
npm run voiceover
# or custom JSON config:
.\.venv\Scripts\python.exe scripts\generate-voiceover.py path\to\script.json
```

### Embed in Remotion (`@remotion/media`)
```tsx
import { Audio } from "@remotion/media";
import { staticFile } from "remotion";
import voiceoverCues from "../data/voiceover-cues.json";

<Audio src={staticFile(voiceoverCues.audioFile)} volume={1} />
{voiceoverCues.bgmFile && (
  <Audio src={staticFile(voiceoverCues.bgmFile)} volume={0.22} />
)}
```
Set `<Composition durationInFrames={voiceoverCues.recommendedDurationInFrames} fps={voiceoverCues.fps} />` and drive paged word-level karaoke captions directly from `voiceoverCues.segments` and `voiceoverCues.words`.
