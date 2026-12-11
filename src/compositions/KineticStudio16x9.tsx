import React from "react";
import {
  AbsoluteFill,
  interpolate,
  spring,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";

export type KineticStudioProps = {
  eyebrow: string;
  headline: string;
  tagline: string;
};

const FEATURES = [
  { num: "01", title: "100% Gratis", desc: "React + TypeScript native" },
  { num: "02", title: "Preview Instan", desc: "Live timeline di browser" },
  { num: "03", title: "Render MP4", desc: "FFmpeg bawaan otomatis" },
];

export const KineticStudio16x9: React.FC<KineticStudioProps> = ({
  eyebrow,
  headline,
  tagline,
}) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const intro = spring({
    frame,
    fps,
    config: { damping: 16, stiffness: 120 },
  });

  const headlineY = interpolate(intro, [0, 1], [70, 0]);
  const glowScale = 1 + Math.sin(frame / 25) * 0.08;

  return (
    <AbsoluteFill
      style={{
        background: "radial-gradient(circle at 20% 20%, #1d2b53 0%, #0b0f1a 65%)",
        fontFamily: "'Segoe UI', system-ui, sans-serif",
        color: "#f8fafc",
        padding: "110px 130px",
        justifyContent: "space-between",
      }}
    >
      {/* Ambient Accent Orb */}
      <div
        style={{
          position: "absolute",
          right: -140,
          top: -120,
          width: 680,
          height: 680,
          borderRadius: "50%",
          background:
            "radial-gradient(circle, rgba(79,124,255,0.34) 0%, rgba(79,124,255,0) 70%)",
          transform: `scale(${glowScale})`,
        }}
      />

      {/* Header Block */}
      <div style={{ position: "relative", zIndex: 2 }}>
        <div
          style={{
            display: "inline-block",
            padding: "10px 24px",
            borderRadius: 999,
            border: "1px solid rgba(251,197,15,0.45)",
            backgroundColor: "rgba(251,197,15,0.12)",
            color: "#fbc50f",
            fontSize: 24,
            fontWeight: 700,
            letterSpacing: 3,
            opacity: intro,
          }}
        >
          {eyebrow}
        </div>

        <div
          style={{
            marginTop: 34,
            fontSize: 108,
            fontWeight: 900,
            lineHeight: 1.05,
            letterSpacing: -2,
            transform: `translateY(${headlineY}px)`,
            opacity: intro,
          }}
        >
          {headline}
        </div>

        <div
          style={{
            marginTop: 26,
            fontSize: 38,
            color: "#94a3b8",
            maxWidth: 1180,
            opacity: interpolate(frame, [16, 38], [0, 1], {
              extrapolateLeft: "clamp",
              extrapolateRight: "clamp",
            }),
          }}
        >
          {tagline}
        </div>
      </div>

      {/* Feature Cards Row */}
      <div
        style={{
          position: "relative",
          zIndex: 2,
          display: "flex",
          gap: 36,
        }}
      >
        {FEATURES.map((item, idx) => {
          const cardProg = spring({
            frame: Math.max(0, frame - (38 + idx * 14)),
            fps,
            config: { damping: 14, stiffness: 140 },
          });
          return (
            <div
              key={item.num}
              style={{
                flex: 1,
                backgroundColor: "rgba(255,255,255,0.05)",
                border: "1px solid rgba(255,255,255,0.14)",
                borderRadius: 28,
                padding: "36px 40px",
                opacity: cardProg,
                transform: `translateY(${interpolate(cardProg, [0, 1], [60, 0])}px)`,
              }}
            >
              <div
                style={{
                  fontSize: 28,
                  fontWeight: 800,
                  color: "#fbc50f",
                  marginBottom: 14,
                }}
              >
                {item.num}
              </div>
              <div
                style={{
                  fontSize: 42,
                  fontWeight: 800,
                  marginBottom: 10,
                }}
              >
                {item.title}
              </div>
              <div
                style={{
                  fontSize: 28,
                  color: "#cbd5e1",
                }}
              >
                {item.desc}
              </div>
            </div>
          );
        })}
      </div>
    </AbsoluteFill>
  );
};
