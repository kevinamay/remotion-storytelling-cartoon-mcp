import React from "react";
import { interpolate, spring, useCurrentFrame, useVideoConfig } from "remotion";

const INK = "#1B1410";

// Inspired by the reference's top-down angled well shot (frame_0.png)
export const Scene2MudCrater: React.FC = () => {
  const localFrame = useCurrentFrame(); // 0 .. 585 (global 462 .. 1047)
  const { fps } = useVideoConfig();

  // Key spoken moments inside Scene 2 (localFrame = globalFrame - 462):
  // 0..120: "Awalnya warga mengira cuma semburan kecil"
  // 120..223: "Sehari, tak berhenti"
  // 223..337: "Sebulan, justru makin deras"
  // 394..424 (global 856): "Suhunya seratus derajat" -> 100°C callout pops!
  // 493..585 (global 955): "Volumenya menembus seratus ribu meter kubik setiap hari" -> 100.000 m³/hari pops!

  const craterGrowth = interpolate(localFrame, [0, 140, 320, 560], [0.58, 0.78, 1.02, 1.18], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const shakeAmp = interpolate(localFrame, [0, 220, 340, 585], [1.5, 4.5, 9, 11], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const shakeX = Math.sin(localFrame * 1.9) * shakeAmp;
  const shakeY = Math.cos(localFrame * 2.5) * shakeAmp * 0.7;

  const swirlAngle = localFrame * 1.4;
  const pulse = 1 + Math.sin(localFrame * 0.24) * 0.05;

  // Stat callout springs
  const tempPop = spring({
    frame: Math.max(0, localFrame - 385),
    fps,
    config: { damping: 12, stiffness: 200 },
  });
  const volPop = spring({
    frame: Math.max(0, localFrame - 485),
    fps,
    config: { damping: 12, stiffness: 200 },
  });

  // Animated bursting bubbles
  const bubbles = [
    { cx: -68, cy: -16, phase: 0, maxR: 46 },
    { cx: 74, cy: 24, phase: 19, maxR: 52 },
    { cx: 8, cy: -42, phase: 37, maxR: 42 },
    { cx: -22, cy: 48, phase: 51, maxR: 38 },
    { cx: 95, cy: -34, phase: 11, maxR: 34 },
  ];

  // Rising steam plumes
  const steamPuffs = [
    { x: -120, delay: 0, size: 84 },
    { x: 15, delay: 22, size: 102 },
    { x: 135, delay: 44, size: 78 },
    { x: -45, delay: 66, size: 92 },
  ];

  return (
    <div
      style={{
        width: "100%",
        height: "100%",
        position: "relative",
        overflow: "hidden",
        backgroundColor: "#635A4F",
      }}
    >
      <div
        style={{
          width: "100%",
          height: "100%",
          transform: `scale(1.06) translate(${shakeX}px, ${shakeY}px)`,
        }}
      >
        <svg viewBox="0 0 1080 1920" width="1080" height="1920" style={{ display: "block" }}>
          <defs>
            <radialGradient id="s2Ground" cx="50%" cy="49%" r="68%">
              <stop offset="0%" stopColor="#4A4038" />
              <stop offset="52%" stopColor="#6D6153" />
              <stop offset="100%" stopColor="#4B483D" />
            </radialGradient>
            <radialGradient id="s2MudPool" cx="50%" cy="46%" r="55%">
              <stop offset="0%" stopColor="#9C8B7D" />
              <stop offset="45%" stopColor="#65584E" />
              <stop offset="85%" stopColor="#3D342E" />
              <stop offset="100%" stopColor="#26201C" />
            </radialGradient>
            <radialGradient id="s2HeatGlow" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stopColor="#FF7A2F" stopOpacity="0.42" />
              <stop offset="100%" stopColor="#FF7A2F" stopOpacity="0" />
            </radialGradient>
          </defs>

          {/* Cracked muddy earth ground (top-down angled) */}
          <rect x="0" y="0" width="1080" height="1920" fill="url(#s2Ground)" />

          {/* Remaining flooded green rice patches at corners for scale */}
          <path
            d="M -20 -20 L 340 -20 Q 250 220 120 340 L -20 420 Z"
            fill="#567C3E"
            stroke={INK}
            strokeWidth="8"
          />
          <path
            d="M 1100 1380 L 1100 1940 L 680 1940 Q 810 1650 960 1520 Z"
            fill="#4E7037"
            stroke={INK}
            strokeWidth="8"
          />

          {/* Mud overflow puddles spreading across the ground */}
          <path
            d="M 110 640 Q 280 510 540 535 Q 845 505 970 725 Q 1035 1015 880 1230 Q 650 1390 365 1350 Q 95 1270 75 960 Z"
            fill="#564A41"
            stroke={INK}
            strokeWidth="9"
            transform={`translate(540, 940) scale(${craterGrowth * 0.95}) translate(-540, -940)`}
          />

          {/* Ground stress cracks radiating from crater */}
          <g stroke={INK} strokeWidth="9" strokeLinecap="round" fill="none">
            <path d="M 190 790 L 65 735 L 15 770" />
            <path d="M 885 755 L 995 690 L 1055 725" />
            <path d="M 225 1170 L 125 1290 L 70 1315" />
            <path d="M 840 1215 L 945 1335" />
          </g>

          {/* Scale props: tiny cel-shaded warning barrier & tilted trees at upper left */}
          <g transform="translate(115, 360)">
            <rect x="0" y="18" width="135" height="28" rx="6" fill="#FBC50F" stroke={INK} strokeWidth="7" />
            <path d="M 20 18 L 42 46 M 62 18 L 84 46 M 104 18 L 126 46" stroke={INK} strokeWidth="9" />
            <rect x="16" y="46" width="12" height="42" fill="#7D7268" stroke={INK} strokeWidth="6" />
            <rect x="106" y="46" width="12" height="42" fill="#7D7268" stroke={INK} strokeWidth="6" />
          </g>

          {/* Main Cel-Shaded Mud Crater (Center) */}
          <g transform={`translate(540, 930) scale(${craterGrowth})`}>
            {/* Outer raised mud rim */}
            <ellipse
              cx="0"
              cy="18"
              rx="355"
              ry="268"
              fill="#7A6C5F"
              stroke={INK}
              strokeWidth="12"
            />
            {/* Rim cel-shade highlight & inner lip */}
            <ellipse
              cx="0"
              cy="6"
              rx="320"
              ry="235"
              fill="#463B34"
              stroke={INK}
              strokeWidth="10"
            />
            {/* Boiling mud pool */}
            <ellipse
              cx="0"
              cy="16"
              rx="288"
              ry="205"
              fill="url(#s2MudPool)"
              stroke={INK}
              strokeWidth="9"
            />

            {/* Heat glow intensifying around 100°C callout */}
            {localFrame > 360 && (
              <ellipse
                cx="0"
                cy="16"
                rx="290"
                ry="205"
                fill="url(#s2HeatGlow)"
                opacity={interpolate(localFrame, [360, 420], [0, 1], { extrapolateRight: "clamp" })}
              />
            )}

            {/* Concentric swirling boiling mud ripples */}
            <g transform={`scale(${pulse})`}>
              <ellipse
                cx="0"
                cy="16"
                rx="222"
                ry="148"
                fill="none"
                stroke="#8E7E70"
                strokeWidth="8"
                strokeDasharray="95 55"
                transform={`rotate(${swirlAngle * 0.4})`}
              />
              <ellipse
                cx="0"
                cy="16"
                rx="150"
                ry="98"
                fill="none"
                stroke="#A89888"
                strokeWidth="9"
                strokeDasharray="70 40"
                transform={`rotate(${-swirlAngle * 0.7})`}
              />
              {/* Central surging mud dome */}
              <ellipse
                cx="0"
                cy="12"
                rx={74 + Math.sin(localFrame * 0.35) * 14}
                ry={50 + Math.cos(localFrame * 0.35) * 10}
                fill="#8C7C6E"
                stroke={INK}
                strokeWidth="8"
              />
              <ellipse
                cx="-18"
                cy="0"
                rx="24"
                ry="13"
                fill="#B8A999"
                opacity="0.7"
              />
            </g>

            {/* Bursting Mud Bubbles */}
            {bubbles.map((b, idx) => {
              const t = ((localFrame + b.phase) % 42) / 42;
              const r = t < 0.75 ? interpolate(t, [0, 0.75], [8, b.maxR]) : interpolate(t, [0.75, 1], [b.maxR, b.maxR * 1.25]);
              const op = t < 0.78 ? 1 : interpolate(t, [0.78, 1], [1, 0]);
              return (
                <g key={idx} opacity={op}>
                  {t < 0.75 ? (
                    <>
                      <circle
                        cx={b.cx}
                        cy={b.cy}
                        r={r}
                        fill="#7D6D60"
                        stroke={INK}
                        strokeWidth="7"
                      />
                      <circle
                        cx={b.cx - r * 0.3}
                        cy={b.cy - r * 0.3}
                        r={r * 0.24}
                        fill="#C4B5A5"
                      />
                    </>
                  ) : (
                    <circle
                      cx={b.cx}
                      cy={b.cy}
                      r={r}
                      fill="none"
                      stroke="#B8A99A"
                      strokeWidth="6"
                      strokeDasharray="16 14"
                    />
                  )}
                </g>
              );
            })}
          </g>

          {/* Continuously Rising Hot White-Grey Steam Plumes */}
          {steamPuffs.map((s, idx) => {
            const cycle = ((localFrame + s.delay) % 90) / 90;
            const y = interpolate(cycle, [0, 1], [860, 290]);
            const x = 540 + s.x + Math.sin(cycle * Math.PI * 2 + idx) * 42;
            const scale = interpolate(cycle, [0, 0.3, 1], [0.45, 1.05, 1.6]);
            const opacity = interpolate(cycle, [0, 0.2, 0.75, 1], [0, 0.72, 0.52, 0]);
            return (
              <g
                key={idx}
                transform={`translate(${x}, ${y}) scale(${scale})`}
                opacity={opacity}
              >
                <circle cx="-26" cy="12" r={s.size * 0.55} fill="#EAE8E4" stroke={INK} strokeWidth="6" />
                <circle cx="24" cy="4" r={s.size * 0.62} fill="#F7F5F2" stroke={INK} strokeWidth="6" />
                <circle cx="0" cy="-24" r={s.size * 0.52} fill="#FFFFFF" stroke={INK} strokeWidth="6" />
              </g>
            );
          })}
        </svg>
      </div>

      {/* Big Bold Yellow Outlined Callouts (matching reference 4m / 5m style) */}
      {localFrame >= 385 && (
        <div
          style={{
            position: "absolute",
            top: 235,
            right: 54,
            transform: `scale(${tempPop}) rotate(-2deg)`,
            transformOrigin: "right center",
            textAlign: "right",
          }}
        >
          <div
            style={{
              fontFamily: "'Trebuchet MS', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: 112,
              lineHeight: 0.95,
              color: "#FBC50F",
              WebkitTextStroke: `16px ${INK}`,
              paintOrder: "stroke fill",
              textShadow: "0 12px 0 rgba(27,20,16,0.75)",
            }}
          >
            100°C
          </div>
          <div
            style={{
              display: "inline-block",
              marginTop: 6,
              backgroundColor: "#D93B2B",
              color: "#FFFFFF",
              border: `6px solid ${INK}`,
              borderRadius: 16,
              padding: "6px 20px",
              fontFamily: "'Trebuchet MS', sans-serif",
              fontWeight: 900,
              fontSize: 30,
              letterSpacing: 1,
            }}
          >
            SUHU MENDIDIH
          </div>
        </div>
      )}

      {localFrame >= 485 && (
        <div
          style={{
            position: "absolute",
            top: 445,
            left: 54,
            transform: `scale(${volPop}) rotate(2deg)`,
            transformOrigin: "left center",
          }}
        >
          <div
            style={{
              fontFamily: "'Trebuchet MS', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: 88,
              lineHeight: 0.98,
              color: "#FBC50F",
              WebkitTextStroke: `15px ${INK}`,
              paintOrder: "stroke fill",
              textShadow: "0 12px 0 rgba(27,20,16,0.75)",
            }}
          >
            100.000 m³
          </div>
          <div
            style={{
              display: "inline-block",
              marginTop: 6,
              backgroundColor: "#1B1410",
              color: "#FBC50F",
              border: `5px solid #FBC50F`,
              borderRadius: 14,
              padding: "6px 20px",
              fontFamily: "'Trebuchet MS', sans-serif",
              fontWeight: 900,
              fontSize: 30,
              letterSpacing: 1.2,
            }}
          >
            SETIAP HARI
          </div>
        </div>
      )}
    </div>
  );
};
