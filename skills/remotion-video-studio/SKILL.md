---
name: remotion-video-studio
description: >-
  Use when creating, editing, previewing, or rendering native React + TypeScript videos
  (9:16 Sketch Explainer Reels, 16:9 Kinetic Typography Studio, animated charts, karaoke captions,
  or custom MP4 videos) in the local Remotion Video Studio project or via the local `remotion` MCP server.
---

# Remotion Video Studio Workflow

## Project & Live Preview
- **Project directory:** Root of the cloned `skills-dan-mcp-Remotion` repository (configurable via `REMOTION_PROJECT_DIR`)
- **Entrypoint:** `src/index.ts` → `src/Root.tsx`
- **Starter Compositions:**
  - `SketchExplainerReel` (`1080x1920`, `30fps`, 9:16) — graph-paper parallax, comic pill banner, whiteboard stage + wooden shelf, animated bar & trend-line charts, and word-highlighted karaoke captions (`src/compositions/SketchExplainerReel.tsx`).
  - `KineticStudio16x9` (`1920x1080`, `30fps`, 16:9) — dark studio kinetic typography + feature cards (`src/compositions/KineticStudio16x9.tsx`).
- **Remotion Studio dev server:** `npm run dev` (or `npx remotion studio --port 3030 --no-open`) → preview at `http://localhost:3030`.

## Local `remotion` MCP Tools
When the `remotion` MCP server is active, prefer these tools:
1. `remotion_studio_info` — inspect project path, existing compositions in `src/Root.tsx`, and rendered files in `out/`.
2. `remotion_list_compositions` — query exact registered compositions (`id`, `width`, `height`, `fps`, `durationInFrames`, `defaultProps`).
3. `remotion_typecheck` — run `tsc --noEmit` to catch TypeScript errors before rendering.
4. `remotion_render_still` — render a PNG still frame at any `frame` and return **inline PNG `ImageContent`** for visual QA (catch text overlaps, clipping, or safe-zone issues before rendering the full MP4).
5. `remotion_render_video` — render any composition to `.mp4` / `.webm` / `.gif` in `out/` with optional JSON `props`.

## Remotion Authoring Rules
1. **Use `type` (not `interface`) for composition props** in TypeScript strict mode so components satisfy Remotion v4's `LooseComponentType<Record<string, unknown>>`.
2. **Never use CSS transitions/animations or `setTimeout`**: drive all motion deterministically from `useCurrentFrame()`, `useVideoConfig()`, `spring()`, and `interpolate()` with `extrapolateLeft/Right: "clamp"`.
3. **Reels 9:16 Safe Zones**: keep key visuals and karaoke captions clear of the top `140px`, bottom `320px` (TikTok/Reels/Shorts UI), and right `120px` action rail.
4. **Always run Visual QA before final MP4**: run `remotion_typecheck`, then inspect key timestamps with `remotion_render_still` (start, peak animation, and outro) or live preview in Remotion Studio before calling `remotion_render_video`.
5. Combine with the installed official skills (`remotion-best-practices`, `remotion-captions`, `remotion-elements`, `remotion-multimedia`, `remotion-render`, `remotion-studio`) for advanced audio, captions, transitions, and rendering flags.
