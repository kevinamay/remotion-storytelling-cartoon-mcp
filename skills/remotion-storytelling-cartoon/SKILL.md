---
name: remotion-storytelling-cartoon
description: Use when building dramatic 9:16 cel-shaded cartoon storytelling Reels/TikTok/Shorts (D'Mation Studio style) — combining 4-act illustrated SVG scenes with thick black ink outlines, dynamic camera shake, big yellow impact stat callouts, 1-word viral pop captions, Gemini 2.5 Flash Aoede pure-Indonesian lossless narration, multi-mood cinematic BGM, and synced procedural foley SFX — either in the 100% Rust engine (`cartoon-studio` with `resvg` + `rayon` + native Rust MCP) or Remotion.
---

# Cel-Shaded Cartoon Storytelling Skill (9:16 Reels / Shorts — Rust & Remotion)

Create gripping, high-retention 9:16 documentary / mystery / history / disaster cartoon videos (like *D'Mation Studio* / *Kisah di Desa* or *Lumpur Lapindo*) using our **100% Rust rendering engine (`cartoon-studio`)** or Remotion.

## 1. Signature Visual Grammar (Cel-Shaded Cartoon Outline)
- **Canvas:** `1080×1920` (9:16 vertical), `30 fps`.
- **Thick Dark Ink Outlines:** Every foreground/midground SVG object uses `#1B1410` strokes (`6px–12px`, `stroke-linejoin="round"`, `stroke-linecap="round"`).
- **2-Tone Cel Shading:** Pair vibrant base fills with an explicit shadowed polygon or directional gradient.
- **Layered Studio Compositing (NEVER use flat geometric shapes for landscapes!):**
  - Generate 4 cohesive, hand-painted 2D anime/storybook backgrounds (`1080×1920` PNG in `assets/bg_*.png`, strictly zero text & zero characters) matching a unified Studio Ghibli × Makoto Shinkai gouache art direction.
  - Composite each frame in `tiny-skia` + `resvg` using a **synchronized world camera matrix** (`CameraTransform`: Ken Burns zoom/pan/tilt + earthquake shake) applied identically to BOTH the painted PNG background and the animated World SVG layer (grounded Mochi Cat actors + soft feathered radial-gradient volumetric steam/ripples/fireflies with NO hard dark outlines on smoke/water), followed by an un-transformed screen-space HUD SVG layer (badges, kinetic yellow callouts, 1-word pop captions, vignette, and dip-to-dark transitions).
- **Signature Mochi Cat Actor Cast (`src/cats.rs` — NEVER use generic stick-people!):**
  - Replace all human actors with our distinctive chubby squishy **Mochi Cat** characters (round teardrop silhouette, pointy ears, huge expressive dark eyes with golden crescent rim highlights, tiny oval nose, 3 curved whiskers per cheek, animated tail sway, natural blinking, and squash-and-stretch walk/jump cycles).
  - **Accurate Gender & Role Matching:**
    - **Male Cat (`CatGender::Male`):** Sleek charcoal-black mochi cat with golden-rimmed eyes, white whiskers, and role-accurate masculine accessories (`CapingAndSarong` farmer, `HardHat` rig worker, `PeciAndScarf` dusk villager).
    - **Female Cat (`CatGender::Female`):** Warm cream-peach mochi cat with delicate curved eyelashes, rosy blush cheeks, pastel bow/selendang, and role-accurate accessories (`RibbonAndBasket` villager, `Selendang` dusk mom).
    - **Kitten (`CatGender::Kitten`):** Tiny adorable chubby mochi kitten for family/emotional scenes.
- **4-Act Visual Variety (Never repeat the same camera angle twice in a row):**
  1. **Act 1 — Establishing Ground-Level Scene (`scene1_village_morning.rs`):** Warm peaceful setting (village, houses, character with expressive eyes & comic `!` reaction) → sudden tremor/crack/inciting event + screen shake.
  2. **Act 2 — Top-Down Angled Action Shot (`scene2_mud_crater.rs`):** Dramatic overhead angle with concentric ripples, animated bursting bubbles, rising steam, and big bold yellow stat callouts (`100°C`, `100.000 m³`).
  3. **Act 3 — Subsurface / Cutaway Cross-Section (`scene3_geology_cross_section.rs`):** Educational diagram showing hidden layers/mechanics (soil strata, bedrock, pressurized `GAS`/`H₂O` chambers, depth ruler `2.800 m`, animated surging blowout).
  4. **Act 4 — Emotional Dusk / Wide Finale (`scene4_sunken_village.rs`):** Warm sunset/dusk silhouette shot with slow pull-back camera, lone observer on the embankment looking over the aftermath, drifting motes, `16 DESA` / `~20 TAHUN` callouts, and closing title card.
- **Big Yellow Impact Callouts:** `#FBC50F` text (`82–112px`, `font-weight="900"`), thick `#1B1410` stroke (`paint-order="stroke fill"`), plus a compact dark or red pill sub-label placed in the upper half so they never collide with captions.

## 2. 1-Word Viral Pop Captions (Reels Safe Zone)
- **Position:** Centered horizontally around `y = 1465` (`bottom ~425px`, safely above TikTok/Reels bottom UI).
- **Typography:** Bold rounded sans-serif (`Trebuchet MS, Segoe UI, Arial, sans-serif`), `74–86px`, `#FFFFFF` normal / `#FBC50F` highlight keywords, `stroke="#141016" stroke-width="16" paint-order="stroke fill"`, plus hard cartoon drop shadow.
- **Animation:** Deterministic damped harmonic `spring(age, fps, 13.0, 320.0, 0.65)` scaling `0.76 -> 1.0`.

## 3. 3-Layer Dramatic Sound Design (Pure Rust `src/audio.rs`)
1. **Narrator Voiceover (`volume=1.0`):**
   - **Gemini 2.5 Flash Native Audio TTS (`gemini-2.5-flash-preview-tts`)** with voice **`Aoede`** (warm, gripping Indonesian female documentary narrator).
   - **CRITICAL QUALITY RULES:**
     - Always write the acting instruction in **pure Bahasa Indonesia** (never English Director's Notes).
     - **Single API call** for the entire script so tone, breath, and pacing stay 100% consistent.
     - **Lossless vocal chain only:** trim leading/trailing dead air in pure Rust, resample to `44.1kHz`, apply FFmpeg `loudnorm=I=-15:TP=-1.5:LRA=11` — NEVER apply `tanh` saturation or aggressive EQ to Gemini output.
   - Align word timestamps to real speech islands detected directly from WAV RMS energy, saving `data/lapindo-cues.json`.
2. **Multi-Mood Cinematic BGM (`volume=0.34`, gentle outro swell):** Synthesized directly in Rust matched to each act's boundaries.
3. **Synced Foley SFX (`volume=0.65`):** Earth crack boom, steam hiss, bubbling pops, and subsurface pressure riser synced to scene transitions.

## 4. 100% Rust CLI & Native MCP Workflow (`cartoon-studio`)
- Build release binary: `cargo build --release`
- Mandatory QA stills before full render:
  `cartoon-studio render-still --frame 435 --scale 0.5 --out out/qa_s1.png`
- Full parallel multi-core MP4 render (`resvg` + `tiny-skia` + `rayon` -> `FFmpeg` H.264 + AAC 48kHz):
  `cartoon-studio render-video --out out/lumpur-lapindo.mp4`
- Native Rust MCP Server (7 tools + inline PNG vision):
  `cartoon-studio mcp`
