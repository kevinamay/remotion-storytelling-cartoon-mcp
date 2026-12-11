import React from "react";
import { interpolate, spring, useCurrentFrame, useVideoConfig } from "remotion";

const INK = "#1B1410";

// Directly inspired by the reference's subterranean CO2 well cross-section (frame_4.png)
export const Scene3GeologyCrossSection: React.FC = () => {
  const localFrame = useCurrentFrame(); // 0 .. 527 (global 1047 .. 1574)
  const { fps } = useVideoConfig();

  // Key spoken cues inside Scene 3 (localFrame = globalFrame - 1047):
  // 0..119 (global 1137..1166): "Di kedalaman hampir tiga ribu meter" -> 2.800 m depth marker pops!
  // 119..240: "tersimpan lapisan lumpur purba bertekanan ekstrem" -> chamber pulses with GAS pockets!
  // 249..393 (global 1296..1440): "Saat tekanan itu menemukan celah ke permukaan" -> pressure fissure shoots UP!
  // 393..527: "bumi seperti membuka katup raksasa yang tak lagi bisa ditutup" -> violent surface blowout!

  const depthPop = spring({
    frame: Math.max(0, localFrame - 75),
    fps,
    config: { damping: 12, stiffness: 190 },
  });

  const chamberPulse = 1 + Math.sin(localFrame * 0.28) * 0.045;
  const surgeProgress = interpolate(localFrame, [240, 395], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const blowoutProgress = interpolate(localFrame, [375, 470], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  // Camera shake builds as underground pressure breaks through
  const shakeAmp =
    localFrame < 245
      ? 0
      : interpolate(localFrame, [245, 380, 527], [2, 13, 9], {
          extrapolateLeft: "clamp",
          extrapolateRight: "clamp",
        });
  const shakeX = Math.sin(localFrame * 2.9) * shakeAmp;
  const shakeY = Math.cos(localFrame * 3.1) * shakeAmp * 0.7;

  // Upward flowing mud/gas bubbles inside the central shaft
  const shaftBubbles = [0, 1, 2, 3, 4, 5, 6];

  return (
    <div
      style={{
        width: "100%",
        height: "100%",
        position: "relative",
        overflow: "hidden",
        backgroundColor: "#261F1C",
      }}
    >
      <div
        style={{
          width: "100%",
          height: "100%",
          transform: `scale(1.04) translate(${shakeX}px, ${shakeY}px)`,
        }}
      >
        <svg viewBox="0 0 1080 1920" width="1080" height="1920" style={{ display: "block" }}>
          <defs>
            <linearGradient id="s3Sky" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#3B5B78" />
              <stop offset="100%" stopColor="#8DB2C7" />
            </linearGradient>
            <linearGradient id="s3Clay" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#9E744B" />
              <stop offset="100%" stopColor="#7C5636" />
            </linearGradient>
            <linearGradient id="s3Rock" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#656B73" />
              <stop offset="100%" stopColor="#464A52" />
            </linearGradient>
            <linearGradient id="s3DeepRock" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#38343B" />
              <stop offset="100%" stopColor="#211C21" />
            </linearGradient>
            <radialGradient id="s3Chamber" cx="50%" cy="48%" r="54%">
              <stop offset="0%" stopColor="#9A8571" />
              <stop offset="52%" stopColor="#5E4D42" />
              <stop offset="100%" stopColor="#352B25" />
            </radialGradient>
            <radialGradient id="s3PressureGlow" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stopColor="#FF9A2E" stopOpacity="0.6" />
              <stop offset="100%" stopColor="#FF521B" stopOpacity="0" />
            </radialGradient>
          </defs>

          {/* Top Sky Strip */}
          <rect x="0" y="0" width="1080" height="455" fill="url(#s3Sky)" />

          {/* Grass surface crust */}
          <rect x="0" y="425" width="1080" height="42" fill="#5D9E43" stroke={INK} strokeWidth="8" />

          {/* Miniature Drilling Rig / Derrick on Left-Center */}
          <g transform="translate(270, 215)">
            <path
              d="M 28 215 L 62 20 L 82 20 L 116 215 Z"
              fill="#D9533B"
              stroke={INK}
              strokeWidth="7"
              strokeLinejoin="round"
            />
            {/* Lattice crossbars */}
            <path
              d="M 52 70 L 92 70 M 44 120 L 100 120 M 36 170 L 108 170 M 52 70 L 100 120 M 92 70 L 44 120 M 44 120 L 108 170 M 100 120 L 36 170"
              stroke={INK}
              strokeWidth="6"
            />
            <rect x="14" y="195" width="116" height="22" rx="4" fill="#4A4E54" stroke={INK} strokeWidth="6" />
          </g>

          {/* Small village houses on right for surface scale */}
          <g transform="translate(765, 342)">
            <rect x="12" y="34" width="76" height="52" fill="#F2E4CA" stroke={INK} strokeWidth="6" />
            <path d="M 0 38 L 50 0 L 100 38 Z" fill="#D45735" stroke={INK} strokeWidth="6" strokeLinejoin="round" />
            <rect x="118" y="42" width="68" height="44" fill="#EFE0C2" stroke={INK} strokeWidth="6" />
            <path d="M 108 45 L 152 10 L 196 45 Z" fill="#C94B2B" stroke={INK} strokeWidth="6" strokeLinejoin="round" />
          </g>

          {/* Surface Eruption Plume when pressure reaches top */}
          {blowoutProgress > 0 && (
            <g transform="translate(540, 430)">
              <g
                opacity={blowoutProgress * 0.9}
                transform={`translate(0, ${-215 * blowoutProgress}) scale(${0.5 + blowoutProgress * 0.7})`}
              >
                <circle cx="-55" cy="12" r="68" fill="#EFECE7" stroke={INK} strokeWidth="7" />
                <circle cx="55" cy="0" r="72" fill="#F8F6F2" stroke={INK} strokeWidth="7" />
                <circle cx="0" cy="-58" r="64" fill="#FFFFFF" stroke={INK} strokeWidth="7" />
              </g>
              <path
                d={`M -62 5 Q -32 ${-145 * blowoutProgress} -50 ${-265 * blowoutProgress} Q 0 ${-320 * blowoutProgress} 52 ${-265 * blowoutProgress} Q 34 ${-145 * blowoutProgress} 62 5 Z`}
                fill="#5A4C43"
                stroke={INK}
                strokeWidth="9"
                strokeLinejoin="round"
              />
            </g>
          )}

          {/* === GEOLOGICAL STRATA CUTAWAY === */}
          {/* Stratum 1: Clay / Topsoil */}
          <path
            d="M -10 465 L 1090 465 L 1090 735 Q 760 765 540 735 Q 260 705 -10 740 Z"
            fill="url(#s3Clay)"
            stroke={INK}
            strokeWidth="9"
          />
          {/* Pebbles in clay */}
          <ellipse cx="170" cy="590" rx="22" ry="12" fill="#6B4A2D" stroke={INK} strokeWidth="5" />
          <ellipse cx="890" cy="615" rx="28" ry="14" fill="#6B4A2D" stroke={INK} strokeWidth="5" />
          <ellipse cx="770" cy="540" rx="16" ry="9" fill="#B58A5E" stroke={INK} strokeWidth="4" />

          {/* Stratum 2: Sedimentary Rock */}
          <path
            d="M -10 735 Q 260 705 540 735 Q 760 765 1090 735 L 1090 1075 Q 780 1040 540 1075 Q 240 1110 -10 1065 Z"
            fill="url(#s3Rock)"
            stroke={INK}
            strokeWidth="9"
          />
          {/* Cel-shaded rock fracture blocks */}
          <path
            d="M 60 855 L 350 825 M 715 865 L 1020 825 M 110 980 L 395 960 M 700 995 L 990 955"
            stroke="#32353B"
            strokeWidth="7"
            strokeLinecap="round"
          />

          {/* Stratum 3: Deep Bedrock */}
          <rect x="-10" y="1065" width="1100" height="870" fill="url(#s3DeepRock)" />
          <path
            d="M -10 1065 Q 240 1110 540 1075 Q 780 1040 1090 1075"
            fill="none"
            stroke={INK}
            strokeWidth="9"
          />

          {/* === DEEP PRESSURIZED ANCIENT MUD CHAMBER (around 2.800m) === */}
          <g transform={`translate(540, 1280) scale(${chamberPulse})`}>
            {/* High-pressure glow aura */}
            <ellipse cx="0" cy="0" rx="440" ry="195" fill="url(#s3PressureGlow)" />
            {/* Main pressurized mud reservoir */}
            <path
              d="M -395 -20 Q -320 -145 -80 -130 Q 190 -155 375 -45 Q 430 65 320 145 Q 40 190 -295 140 Q -435 85 -395 -20 Z"
              fill="url(#s3Chamber)"
              stroke={INK}
              strokeWidth="12"
              strokeLinejoin="round"
            />
            {/* Swirling inner pressure lines */}
            <path
              d="M -290 10 Q -120 -55 75 -15 Q 220 20 305 -10"
              fill="none"
              stroke="#B29D87"
              strokeWidth="9"
              strokeLinecap="round"
              opacity="0.7"
            />
            <path
              d="M -240 75 Q 0 115 245 65"
              fill="none"
              stroke="#8A7460"
              strokeWidth="8"
              strokeLinecap="round"
              opacity="0.7"
            />

            {/* Pressurized GAS pockets (inspired by reference's CO2 bubbles!) */}
            <g transform={`translate(-215, ${-15 + Math.sin(localFrame * 0.2) * 8})`}>
              <circle cx="0" cy="0" r="54" fill="#FBC50F" stroke={INK} strokeWidth="7" />
              <text
                x="0"
                y="12"
                textAnchor="middle"
                fill={INK}
                fontFamily="'Trebuchet MS', sans-serif"
                fontWeight="900"
                fontSize="34"
              >
                GAS
              </text>
            </g>
            <g transform={`translate(225, ${10 + Math.cos(localFrame * 0.22) * 8})`}>
              <circle cx="0" cy="0" r="50" fill="#FF7B29" stroke={INK} strokeWidth="7" />
              <text
                x="0"
                y="11"
                textAnchor="middle"
                fill="#FFFFFF"
                fontFamily="'Trebuchet MS', sans-serif"
                fontWeight="900"
                fontSize="28"
              >
                H₂O
              </text>
            </g>
          </g>

          {/* === CENTRAL DRILL SHAFT & PRESSURIZED MUD FISSURE === */}
          {/* Steel casing pipe (drilled from surface to rock) */}
          <rect
            x="512"
            y="435"
            width="56"
            height="715"
            fill="#2B2624"
            stroke={INK}
            strokeWidth="8"
          />
          {/* Steel pipe walls */}
          <line x1="512" y1="435" x2="512" y2="900" stroke="#9AA4AD" strokeWidth="7" />
          <line x1="568" y1="435" x2="568" y2="900" stroke="#9AA4AD" strokeWidth="7" />

          {/* Pressurized Mud & Gas surging UPWARD through the fissure */}
          {surgeProgress > 0 && (
            <g>
              {/* Jagged glowing pressure channel widening as it surges */}
              <path
                d={`M 495 1175 L 585 1175 L 575 ${1175 - 745 * surgeProgress} L 505 ${1175 - 745 * surgeProgress} Z`}
                fill="#756254"
                stroke={INK}
                strokeWidth="7"
              />
              {/* Orange-yellow pressure core glow */}
              <rect
                x="528"
                y={1175 - 745 * surgeProgress}
                width="24"
                height={745 * surgeProgress}
                fill="#FBC50F"
                opacity="0.72"
              />

              {/* Animated upward-shooting gas/mud bubbles inside shaft */}
              {shaftBubbles.map((i) => {
                const cycle = ((localFrame * 2.4 + i * 15) % 100) / 100;
                const y = 1150 - cycle * 710 * surgeProgress;
                const x = 540 + Math.sin(cycle * 14 + i) * 16;
                return (
                  <circle
                    key={i}
                    cx={x}
                    cy={y}
                    r={i % 2 === 0 ? 15 : 11}
                    fill={i % 2 === 0 ? "#FBC50F" : "#C9B6A2"}
                    stroke={INK}
                    strokeWidth="5"
                  />
                );
              })}

              {/* Side fracture cracks bursting into the sedimentary rock */}
              {surgeProgress > 0.35 && (
                <g stroke="#FBC50F" strokeWidth="6" strokeLinecap="round" fill="none">
                  <path d="M 510 920 L 425 890 L 385 910" />
                  <path d="M 570 845 L 660 815 L 695 835" />
                  <path d="M 510 680 L 440 650" />
                </g>
              )}
            </g>
          )}

          {/* === RIGHT-SIDE STRATA LABELS (Clean pill tags, well above captions) === */}
          <g transform="translate(650, 560)">
            <rect x="0" y="0" width="350" height="54" rx="14" fill="#1B1410" opacity="0.88" stroke="#E5C08D" strokeWidth="4" />
            <text x="175" y="37" textAnchor="middle" fill="#FCE8C7" fontFamily="'Trebuchet MS', sans-serif" fontWeight="900" fontSize="27">
              TANAH LEMPUNG
            </text>
          </g>
          <g transform="translate(650, 885)">
            <rect x="0" y="0" width="350" height="54" rx="14" fill="#1B1410" opacity="0.88" stroke="#A8B5C2" strokeWidth="4" />
            <text x="175" y="37" textAnchor="middle" fill="#E6EEF5" fontFamily="'Trebuchet MS', sans-serif" fontWeight="900" fontSize="27">
              BATUAN SEDIMEN
            </text>
          </g>

          {/* Left-Side Depth Measurement Ruler (450 -> 1250) */}
          <g opacity={depthPop}>
            <line x1="92" y1="465" x2="92" y2="1240" stroke="#FBC50F" strokeWidth="8" strokeDasharray="18 14" />
            <line x1="64" y1="465" x2="120" y2="465" stroke="#FBC50F" strokeWidth="8" />
            <line x1="64" y1="1240" x2="120" y2="1240" stroke="#FBC50F" strokeWidth="8" />
          </g>
        </svg>
      </div>

      {/* Top Tag: Subsurface Location */}
      <div
        style={{
          position: "absolute",
          top: 72,
          left: 0,
          right: 0,
          display: "flex",
          justifyContent: "center",
        }}
      >
        <div
          style={{
            backgroundColor: "#1B1410",
            color: "#FBC50F",
            border: "6px solid #FBC50F",
            borderRadius: 20,
            padding: "10px 30px",
            fontFamily: "'Trebuchet MS', sans-serif",
            fontWeight: 900,
            fontSize: 32,
            letterSpacing: 1.4,
            boxShadow: "0 10px 0 rgba(0,0,0,0.45)",
          }}
        >
          PENAMPANG BAWAH TANAH PORONG
        </div>
      </div>

      {/* Big Bold Yellow Depth Callout: 2.800 m */}
      {localFrame >= 75 && (
        <div
          style={{
            position: "absolute",
            top: 725,
            left: 122,
            transform: `scale(${depthPop})`,
            transformOrigin: "left center",
          }}
        >
          <div
            style={{
              fontFamily: "'Trebuchet MS', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: 82,
              lineHeight: 0.95,
              color: "#FBC50F",
              WebkitTextStroke: `14px ${INK}`,
              paintOrder: "stroke fill",
              textShadow: "0 10px 0 rgba(27,20,16,0.8)",
            }}
          >
            2.800 m
          </div>
          <div
            style={{
              display: "inline-block",
              marginTop: 6,
              backgroundColor: "#D93B2B",
              color: "#FFFFFF",
              border: `5px solid ${INK}`,
              borderRadius: 12,
              padding: "4px 16px",
              fontFamily: "'Trebuchet MS', sans-serif",
              fontWeight: 900,
              fontSize: 24,
            }}
          >
            KEDALAMAN
          </div>
        </div>
      )}
    </div>
  );
};
