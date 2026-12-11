---
name: remotion-storytelling-cartoon
description: Use when building dramatic 9:16 cel-shaded cartoon storytelling Reels/TikTok/Shorts (D'Mation Studio style) in Remotion — combining 4-act illustrated SVG scenes with thick black ink outlines, dynamic camera shake, big yellow impact stat callouts, 1-word viral pop captions, Gemini 2.5 Flash Aoede pure-Indonesian lossless narration, multi-mood cinematic BGM, and synced procedural foley SFX.
---

# Remotion Cel-Shaded Cartoon Storytelling Skill (9:16 Reels / Shorts)

Create gripping, high-retention 9:16 documentary / mystery / history / disaster cartoon videos (like *D'Mation Studio* / *Kisah di Desa* or *Lumpur Lapindo*) natively in React + TypeScript + Remotion.

## 1. Signature Visual Grammar (Cel-Shaded Cartoon Outline)
- **Canvas:** `1080×1920` (9:16 vertical), `30 fps`.
- **Thick Dark Ink Outlines:** Every foreground/midground SVG object uses `#1B1410` strokes (`6px–12px`, `strokeLinejoin="round"`, `strokeLinecap="round"`).
- **2-Tone Cel Shading:** Pair vibrant base fills with an explicit shadowed polygon or directional gradient — avoid flat untextured rectangles or noisy CSS blurs.
- **4-Act Visual Variety (Never repeat the same camera angle twice in a row):**
  1. **Act 1 — Establishing Ground-Level Scene:** Warm peaceful setting (village, houses, character with expressive eyes & comic `!` reaction) → sudden tremor/crack/inciting event + screen shake.
  2. **Act 2 — Top-Down Angled Action Shot:** Dramatic overhead angle (crater, well, whirlpool, road) with concentric ripples, animated bubbles/particles, rising steam, and big bold yellow stat callouts (`100°C`, `100.000 m³`).
  3. **Act 3 — Subsurface / Cutaway Cross-Section:** Educational diagram showing hidden layers/mechanics (soil strata, bedrock, pressurized `GAS`/`H₂O` chambers, depth ruler `2.800 m`, animated surging flow).
  4. **Act 4 — Emotional Dusk / Wide Finale:** Warm sunset/dusk silhouette shot with slow pull-back camera, lone observer looking over the aftermath, drifting motes, and a clean closing title card.
- **Big Yellow Impact Callouts:** `#FBC50F` text (`82–112px`, `fontWeight: 900`), thick `#1B1410` stroke (`WebkitTextStroke: '14px–16px #1B1410'`, `paintOrder: 'stroke fill'`), plus a compact dark or red pill sub-label — placed in the upper half (`top: 200–480px`) so they never collide with captions.

## 2. 1-Word Viral Pop Captions (Reels Safe Zone)
- **Position:** Centered horizontally at `bottom: 420–440px` (well above the TikTok/Reels bottom 360px UI bar and clear of upper-half stat callouts).
- **Typography:** Bold rounded sans-serif (`'Trebuchet MS', 'Segoe UI', 'Arial Black', sans-serif`), `74–86px`, `#FFFFFF` normal / `#FBC50F` highlight keywords, `WebkitTextStroke: '16px #141016'`, `paintOrder: 'stroke fill'`, hard cartoon drop shadow.
- **Animation:** Snappy Remotion `spring({ frame: wordAge, fps, config: { damping: 13, stiffness: 320, mass: 0.65 } })` scaling `0.76 -> 1.0`.

## 3. 3-Layer Dramatic Sound Design
1. **Narrator Voiceover (`volume={1.0}`):**
   - Use **Gemini 2.5 Flash Native Audio TTS (`gemini-2.5-flash-preview-tts`)** with voice **`Aoede`** (warm, gripping Indonesian female documentary narrator).
   - **CRITICAL QUALITY RULES:**
     - Always write the acting instruction in **pure Bahasa Indonesia** (never English Director's Notes).
     - **Single API call** for the entire script so tone, breath, and pacing stay 100% consistent.
     - **Lossless vocal chain only:** trim leading/trailing dead air in pure Python (`wave`/`array`), resample to `44.1kHz`, apply FFmpeg `loudnorm=I=-15:TP=-1.5:LRA=11` — NEVER apply `tanh` saturation or aggressive EQ to Gemini output.
   - Align word timestamps to real speech islands detected directly from the WAV RMS energy envelope (see `scripts/generate-lapindo-audio.py`), outputting `src/data/<story>-cues.json`.
2. **Multi-Mood Cinematic BGM (`volume={0.34}`, gentle outro swell):**
   - Synthesize or score distinct emotional beds synced to each act's exact frame boundaries (e.g., warm nostalgic piano → tense low suspense pulse → deep geological drone → poignant emotional chords).
3. **Synced Foley SFX (`volume={0.65}`):**
   - Place low-frequency booms, rumble tremors, steam hisses, bubbling pops, and pressure risers directly on scene transition timestamps and key visual hits.

## 4. Modular File Structure & QA Workflow
- Split each act into its own file under `src/compositions/<story>/Scene1..4.tsx` and compose them inside `src/compositions/<StoryName>.tsx` using `<Sequence>` + smooth 10-frame dip-to-dark cut overlays.
- Always use `type` (not `interface`) for Remotion v4 composition props.
- **Mandatory Visual QA before full MP4 render:**
  1. Run `npm run typecheck`.
  2. Render 1 still PNG per scene (`npx remotion still <CompId> out/qa_sN.png --frame=<F> --scale=0.5`) and inspect every image visually to verify zero badge/caption/artwork overlap.
  3. Render final MP4 (`npx remotion render <CompId> out/<slug>.mp4`) and verify duration + H.264/AAC streams with Remotion's bundled `ffprobe.exe`.
- Reference implementation in this repo: `LumpurLapindoStory` (`src/compositions/LumpurLapindoStory.tsx`, `src/compositions/lapindo/`, `scripts/generate-lapindo-audio.py`).
