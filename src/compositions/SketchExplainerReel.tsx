import React from "react";
import {
  AbsoluteFill,
  interpolate,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";
import { Audio } from "@remotion/media";
import voiceoverCues from "../data/voiceover-cues.json";

export type SketchExplainerProps = {
  title: string;
  subtitle: string;
  ctaText: string;
};

type WordCue = {
  word: string;
  segmentIndex: number;
  startSec: number;
  endSec: number;
  startFrame: number;
  endFrame: number;
  highlight: boolean;
};

type SegmentCue = {
  index: number;
  text: string;
  startSec: number;
  endSec: number;
  startFrame: number;
  endFrame: number;
};

const WORDS: WordCue[] = voiceoverCues.words;
const SEGMENTS: SegmentCue[] = voiceoverCues.segments;

const BAR_DATA = [
  { label: "Manual", value: 38, color: "#9ea3b0" },
  { label: "Template", value: 64, color: "#4f7cff" },
  { label: "AI + Code", value: 96, color: "#fbc50f" },
];

export const SketchExplainerReel: React.FC<SketchExplainerProps> = ({
  title,
  subtitle,
  ctaText,
}) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  // Gentle 2D graph paper parallax drift
  const gridShiftX = -(frame * 0.45) % 80;
  const gridShiftY = -(frame * 0.25) % 80;

  // 6fps hand-drawn micro-wobble (line boil feel)
  const boilStep = Math.floor(frame / 5);
  const microRot = Math.sin(boilStep * 1.7) * 0.35;
  const microShift = Math.cos(boilStep * 2.3) * 1.2;

  // Banner pop-in
  const bannerScale = spring({
    frame,
    fps,
    config: { damping: 12, stiffness: 180, mass: 0.8 },
  });

  // Whiteboard card drop-in
  const cardSpring = spring({
    frame: Math.max(0, frame - 18),
    fps,
    config: { damping: 14, stiffness: 150 },
  });
  const cardY = interpolate(cardSpring, [0, 1], [180, 0]);
  const cardOpacity = interpolate(cardSpring, [0, 0.4], [0, 1], {
    extrapolateRight: "clamp",
  });

  // Sync trend line draw with segment 1 ("semua grafik, animasi...")
  const seg1Start = SEGMENTS[1]?.startFrame ?? 200;
  const seg1End = SEGMENTS[1]?.endFrame ?? 420;
  const lineProgress = interpolate(frame, [seg1Start + 10, seg1Start + 120], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const pathLength = 680;

  // Sync CTA reveal with segment 2 ("Yuk, langsung cobain...")
  const seg2Start = SEGMENTS[2]?.startFrame ?? Math.max(seg1End, 450);
  const ctaSpring = spring({
    frame: Math.max(0, frame - (seg2Start - 8)),
    fps,
    config: { damping: 13, stiffness: 160 },
  });

  // Determine active voiceover segment for clean paged karaoke captions
  let activeSegIdx = 0;
  for (let i = 0; i < SEGMENTS.length; i++) {
    if (frame >= SEGMENTS[i].startFrame - 6) {
      activeSegIdx = i;
    }
  }
  const visibleWords = WORDS.filter((w) => w.segmentIndex === activeSegIdx);

  // Subtle voice waveform pulse indicator synced to active speech
  const isSpeaking = WORDS.some((w) => frame >= w.startFrame && frame <= w.endFrame + 3);
  const eqPulse = isSpeaking ? 0.65 + Math.abs(Math.sin(frame * 0.55)) * 0.35 : 0.2;

  return (
    <AbsoluteFill
      style={{
        backgroundColor: "#eee8dd",
        fontFamily: "'Segoe UI', system-ui, sans-serif",
        overflow: "hidden",
      }}
    >
      {/* Natural Indonesian Female Voiceover + Soft Cozy BGM */}
      <Audio src={staticFile(voiceoverCues.audioFile)} volume={1} />
      {voiceoverCues.bgmFile && (
        <Audio src={staticFile(voiceoverCues.bgmFile)} volume={0.22} />
      )}

      {/* Parallax 80px Graph Paper Grid */}
      <svg
        width="1240"
        height="2080"
        style={{
          position: "absolute",
          left: gridShiftX - 80,
          top: gridShiftY - 80,
          opacity: 0.45,
        }}
      >
        <defs>
          <pattern
            id="paperGrid"
            width="80"
            height="80"
            patternUnits="userSpaceOnUse"
          >
            <path
              d="M 80 0 L 0 0 0 80"
              fill="none"
              stroke="#c9bfb0"
              strokeWidth="2"
            />
          </pattern>
        </defs>
        <rect width="1240" height="2080" fill="url(#paperGrid)" />
      </svg>

      {/* Top Comic Pill Banner */}
      <div
        style={{
          position: "absolute",
          top: 155,
          left: 0,
          right: 0,
          display: "flex",
          flexDirection: "column",
          alignItems: "center",
          transform: `scale(${bannerScale}) rotate(${-1.8 + microRot}deg)`,
        }}
      >
        <div style={{ position: "relative" }}>
          <div
            style={{
              position: "absolute",
              inset: 0,
              transform: "translate(12px, 12px)",
              backgroundColor: "#16161a",
              borderRadius: 28,
            }}
          />
          <div
            style={{
              position: "relative",
              backgroundColor: "#fbc50f",
              border: "7px solid #16161a",
              borderRadius: 28,
              padding: "24px 54px",
              color: "#16161a",
              fontSize: 56,
              fontWeight: 900,
              letterSpacing: 1.5,
            }}
          >
            {title}
          </div>
        </div>
        <div
          style={{
            marginTop: 24,
            backgroundColor: "#16161a",
            color: "#faf6ee",
            padding: "10px 28px",
            borderRadius: 999,
            fontSize: 27,
            fontWeight: 700,
            display: "flex",
            alignItems: "center",
            gap: 12,
          }}
        >
          {/* Mini live voice indicator */}
          <span
            style={{
              display: "inline-flex",
              alignItems: "center",
              gap: 4,
              height: 20,
            }}
          >
            {[0.6, 1, 0.75].map((mult, idx) => (
              <span
                key={idx}
                style={{
                  width: 5,
                  height: Math.max(6, Math.round(20 * eqPulse * mult)),
                  backgroundColor: "#fbc50f",
                  borderRadius: 4,
                  display: "inline-block",
                }}
              />
            ))}
          </span>
          <span>{subtitle}</span>
        </div>
      </div>

      {/* Center Whiteboard Stage + Wooden Shelf */}
      <div
        style={{
          position: "absolute",
          top: 455,
          left: 84,
          right: 84,
          opacity: cardOpacity,
          transform: `translateY(${cardY + microShift}px)`,
        }}
      >
        <div
          style={{
            backgroundColor: "#faf6ee",
            border: "7px solid #16161a",
            borderRadius: 32,
            padding: "40px 44px 34px",
            boxShadow: "14px 14px 0px #16161a",
          }}
        >
          <div
            style={{
              display: "flex",
              justifyContent: "space-between",
              alignItems: "center",
              marginBottom: 34,
            }}
          >
            <div
              style={{
                fontSize: 34,
                fontWeight: 900,
                color: "#16161a",
              }}
            >
              Kecepatan Produksi Video
            </div>
            <div
              style={{
                backgroundColor: "#e6f4ea",
                border: "4px solid #16161a",
                borderRadius: 16,
                padding: "6px 18px",
                fontSize: 24,
                fontWeight: 800,
                color: "#137333",
              }}
            >
              3x Lebih Cepat
            </div>
          </div>

          {/* Animated Bar Chart */}
          <div
            style={{
              display: "flex",
              alignItems: "flex-end",
              justifyContent: "space-around",
              height: 315,
              borderBottom: "5px solid #16161a",
              paddingBottom: 14,
              marginBottom: 24,
            }}
          >
            {BAR_DATA.map((bar, i) => {
              const barSpring = spring({
                frame: Math.max(0, frame - (55 + i * 24)),
                fps,
                config: { damping: 12, stiffness: 120 },
              });
              const h = interpolate(barSpring, [0, 1], [0, bar.value * 2.15]);
              return (
                <div
                  key={bar.label}
                  style={{
                    display: "flex",
                    flexDirection: "column",
                    alignItems: "center",
                    width: 190,
                  }}
                >
                  <div
                    style={{
                      fontSize: 30,
                      fontWeight: 900,
                      color: "#16161a",
                      marginBottom: 8,
                      opacity: barSpring,
                    }}
                  >
                    {Math.round(bar.value * barSpring)}%
                  </div>
                  <div
                    style={{
                      width: 120,
                      height: h,
                      backgroundColor: bar.color,
                      border: "6px solid #16161a",
                      borderRadius: "18px 18px 6px 6px",
                    }}
                  />
                  <div
                    style={{
                      marginTop: 14,
                      fontSize: 26,
                      fontWeight: 800,
                      color: "#16161a",
                    }}
                  >
                    {bar.label}
                  </div>
                </div>
              );
            })}
          </div>

          {/* Trim-Paths Trend Curve */}
          <svg width="810" height="145" viewBox="0 0 810 145">
            <path
              d="M 40 120 C 180 115, 260 84, 390 74 C 520 64, 630 32, 760 20"
              fill="none"
              stroke="#e63946"
              strokeWidth="10"
              strokeLinecap="round"
              strokeDasharray={pathLength}
              strokeDashoffset={pathLength * (1 - lineProgress)}
            />
            {lineProgress > 0.92 && (
              <circle
                cx="760"
                cy="20"
                r="14"
                fill="#fbc50f"
                stroke="#16161a"
                strokeWidth="5"
              />
            )}
          </svg>
        </div>

        {/* Wooden Stage Shelf */}
        <div
          style={{
            marginTop: 14,
            height: 30,
            backgroundColor: "#c88a4b",
            border: "6px solid #16161a",
            borderRadius: 14,
            boxShadow: "8px 8px 0px #16161a",
          }}
        />
      </div>

      {/* Word-Synced Karaoke Caption Pill (Paged by Spoken Segment) */}
      <div
        style={{
          position: "absolute",
          bottom: 345,
          left: 68,
          right: 68,
          display: "flex",
          justifyContent: "center",
        }}
      >
        <div
          style={{
            backgroundColor: "#faf6ee",
            border: "6px solid #16161a",
            borderRadius: 28,
            padding: "24px 32px",
            boxShadow: "10px 10px 0px #16161a",
            display: "flex",
            flexWrap: "wrap",
            justifyContent: "center",
            gap: "10px 14px",
          }}
        >
          {visibleWords.map((cue, idx) => {
            const spoken = frame >= cue.startFrame;
            const active = frame >= cue.startFrame && frame <= cue.endFrame + 2;
            const popScale = active
              ? spring({
                  frame: Math.max(0, frame - cue.startFrame),
                  fps,
                  config: { damping: 10, stiffness: 260 },
                })
              : 1;
            return (
              <span
                key={`${cue.segmentIndex}-${idx}-${cue.word}`}
                style={{
                  fontSize: 40,
                  fontWeight: 900,
                  lineHeight: 1.22,
                  padding: cue.highlight && spoken ? "2px 14px" : "2px 4px",
                  borderRadius: 12,
                  backgroundColor:
                    cue.highlight && spoken ? "#fbc50f" : "transparent",
                  color: spoken ? "#16161a" : "#a9a49c",
                  transform: `scale(${active ? 0.94 + popScale * 0.12 : 1})`,
                  display: "inline-block",
                }}
              >
                {cue.word}
              </span>
            );
          })}
        </div>
      </div>

      {/* Bottom CTA Pill */}
      <div
        style={{
          position: "absolute",
          bottom: 195,
          left: 0,
          right: 0,
          display: "flex",
          justifyContent: "center",
          opacity: ctaSpring,
          transform: `translateY(${interpolate(ctaSpring, [0, 1], [40, 0])}px)`,
        }}
      >
        <div
          style={{
            backgroundColor: "#16161a",
            color: "#fbc50f",
            padding: "18px 42px",
            borderRadius: 999,
            fontSize: 34,
            fontWeight: 800,
            letterSpacing: 0.5,
          }}
        >
          {ctaText}
        </div>
      </div>
    </AbsoluteFill>
  );
};
