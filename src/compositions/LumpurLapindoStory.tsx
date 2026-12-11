import React from "react";
import {
  AbsoluteFill,
  Sequence,
  interpolate,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";
import { Audio } from "@remotion/media";
import lapindoCues from "../data/lapindo-cues.json";
import { Scene1VillageMorning } from "./lapindo/Scene1VillageMorning";
import { Scene2MudCrater } from "./lapindo/Scene2MudCrater";
import { Scene3GeologyCrossSection } from "./lapindo/Scene3GeologyCrossSection";
import { Scene4SunkenVillage } from "./lapindo/Scene4SunkenVillage";

export type LumpurLapindoStoryProps = {
  bgmVolume?: number;
  sfxVolume?: number;
};

const INK = "#141016";

type WordCue = {
  word: string;
  sceneIndex: number;
  startSec: number;
  endSec: number;
  startFrame: number;
  endFrame: number;
  highlight: boolean;
};

const words = lapindoCues.words as WordCue[];
const scenes = lapindoCues.scenes;

export const LumpurLapindoStory: React.FC<LumpurLapindoStoryProps> = ({
  bgmVolume = 0.34,
  sfxVolume = 0.65,
}) => {
  const frame = useCurrentFrame();
  const { fps, durationInFrames } = useVideoConfig();

  const s0 = scenes[0]; // 0 .. 462
  const s1 = scenes[1]; // 462 .. 1047
  const s2 = scenes[2]; // 1047 .. 1574
  const s3 = scenes[3]; // 1574 .. 2389

  // Find active word for 1-word viral pop caption
  const activeWord = words.find((w) => frame >= w.startFrame && frame < w.endFrame);
  const wordAge = activeWord ? frame - activeWord.startFrame : 0;
  const wordScale = activeWord
    ? spring({
        frame: wordAge,
        fps,
        config: { damping: 13, stiffness: 320, mass: 0.65 },
      })
    : 0;

  // Smooth dip-to-dark flash at scene cuts (462, 1047, 1574) + intro/outro fades
  const cutBoundaries = [s1.startFrame, s2.startFrame, s3.startFrame];
  let cutDarkness = 0;
  for (const cut of cutBoundaries) {
    const dist = Math.abs(frame - cut);
    if (dist < 10) {
      cutDarkness = Math.max(
        cutDarkness,
        interpolate(dist, [0, 10], [0.85, 0], {
          extrapolateLeft: "clamp",
          extrapolateRight: "clamp",
        })
      );
    }
  }
  const introDark = interpolate(frame, [0, 14], [1, 0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const outroDark = interpolate(frame, [durationInFrames - 22, durationInFrames], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const overlayBlack = Math.min(1, Math.max(cutDarkness, introDark, outroDark));

  // Progress bar width
  const progressPct = (frame / durationInFrames) * 100;

  return (
    <AbsoluteFill style={{ backgroundColor: "#141016" }}>
      {/* === 3-LAYER SOUND DESIGN === */}
      {/* 1. Dramatic Indonesian Female Narrator (Gemini 2.5 Flash Aoede, lossless clean chain) */}
      <Audio src={staticFile(lapindoCues.audioFile)} volume={1.0} />

      {/* 2. Multi-Mood Cinematic Piano & Suspense BGM (swells slightly after final word) */}
      <Audio
        src={staticFile(lapindoCues.bgmFile)}
        volume={(f) => {
          const outroSwell = interpolate(f, [2310, 2350, durationInFrames], [bgmVolume, bgmVolume * 1.25, 0], {
            extrapolateLeft: "clamp",
            extrapolateRight: "clamp",
          });
          return f > 2310 ? outroSwell : bgmVolume;
        }}
      />

      {/* 3. Synced Foley SFX (earth tremor, steam hiss, bubbling mud, pressure riser) */}
      <Audio src={staticFile(lapindoCues.sfxFile)} volume={sfxVolume} />

      {/* === 4 CEL-SHADED ANIMATED STORYTELLING SCENES === */}
      <Sequence from={s0.startFrame} durationInFrames={s0.endFrame - s0.startFrame}>
        <Scene1VillageMorning />
      </Sequence>

      <Sequence from={s1.startFrame} durationInFrames={s1.endFrame - s1.startFrame}>
        <Scene2MudCrater />
      </Sequence>

      <Sequence from={s2.startFrame} durationInFrames={s2.endFrame - s2.startFrame}>
        <Scene3GeologyCrossSection />
      </Sequence>

      <Sequence from={s3.startFrame} durationInFrames={durationInFrames - s3.startFrame}>
        <Scene4SunkenVillage />
      </Sequence>

      {/* Subtle Cinematic Vignette */}
      <AbsoluteFill
        style={{
          pointerEvents: "none",
          background:
            "radial-gradient(ellipse at center, rgba(0,0,0,0) 56%, rgba(16,10,12,0.52) 100%)",
        }}
      />

      {/* === 1-WORD VIRAL POP CAPTIONS (D'Mation Style, Reels Safe Zone) === */}
      {activeWord && (
        <div
          style={{
            position: "absolute",
            left: 56,
            right: 56,
            bottom: 425,
            display: "flex",
            justifyContent: "center",
            alignItems: "center",
            pointerEvents: "none",
          }}
        >
          <div
            style={{
              transform: `scale(${0.76 + wordScale * 0.24}) translateY(${(1 - wordScale) * 14}px)`,
              fontFamily: "'Trebuchet MS', 'Segoe UI', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: activeWord.word.length > 10 ? 74 : 86,
              lineHeight: 1.05,
              letterSpacing: 1,
              textAlign: "center",
              color: activeWord.highlight ? "#FBC50F" : "#FFFFFF",
              WebkitTextStroke: `16px ${INK}`,
              paintOrder: "stroke fill",
              textShadow:
                "0 10px 0 rgba(20, 16, 22, 0.85), 0 18px 32px rgba(0, 0, 0, 0.55)",
            }}
          >
            {activeWord.word}
          </div>
        </div>
      )}

      {/* Minimal Top Storytelling Progress Line */}
      <div
        style={{
          position: "absolute",
          top: 0,
          left: 0,
          width: `${progressPct}%`,
          height: 8,
          backgroundColor: "#FBC50F",
          boxShadow: "0 2px 10px rgba(251,197,15,0.6)",
        }}
      />

      {/* Smooth Scene-Cut & Intro/Outro Fade Overlay */}
      {overlayBlack > 0 && (
        <AbsoluteFill
          style={{
            backgroundColor: "#141016",
            opacity: overlayBlack,
            pointerEvents: "none",
          }}
        />
      )}
    </AbsoluteFill>
  );
};
