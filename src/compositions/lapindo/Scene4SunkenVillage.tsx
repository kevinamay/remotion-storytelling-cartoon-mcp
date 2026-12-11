import React from "react";
import { interpolate, spring, useCurrentFrame, useVideoConfig } from "remotion";

const INK = "#1B1410";

export const Scene4SunkenVillage: React.FC = () => {
  const localFrame = useCurrentFrame(); // 0 .. 815 (global 1574 .. 2389)
  const { fps } = useVideoConfig();

  // Key spoken moments inside Scene 4 (localFrame = globalFrame - 1574):
  // 0..105: "Enam belas desa perlahan menghilang." -> 16 DESA callout pops!
  // 105..307: "Puluhan ribu warga harus meninggalkan rumah yang kini tinggal atap di balik tanggul."
  // 377..584 (global 1951..2158): "hampir dua puluh tahun berlalu, lumpur itu masih terus mengalir." -> ~20 TAHUN callout!
  // 584..815 (global 2158..2389): "Mengingatkan kita betapa kecilnya manusia di hadapan tenaga bumi." -> Poignant closing title!

  const cameraScale = interpolate(localFrame, [0, 815], [1.14, 1.0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const mudRise = interpolate(localFrame, [0, 260], [0, 26], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const desaPop = spring({
    frame: Math.max(0, localFrame - 18),
    fps,
    config: { damping: 13, stiffness: 180 },
  });
  const yearsPop = spring({
    frame: Math.max(0, localFrame - 405),
    fps,
    config: { damping: 13, stiffness: 180 },
  });
  const closingOpacity = interpolate(localFrame, [595, 650], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const rippleShift = Math.sin(localFrame * 0.05) * 14;
  const scarfFlutter = Math.sin(localFrame * 0.14) * 9;

  // Distant quiet steam wisps still rising from the horizon
  const horizonSteam = [
    { x: 540, delay: 0, s: 1.0 },
    { x: 610, delay: 45, s: 0.8 },
    { x: 485, delay: 85, s: 0.9 },
  ];

  // Floating warm dusk dust motes
  const motes = [
    { x: 160, y: 620, speed: 0.6 },
    { x: 380, y: 490, speed: 0.45 },
    { x: 760, y: 540, speed: 0.55 },
    { x: 920, y: 690, speed: 0.4 },
    { x: 620, y: 380, speed: 0.5 },
  ];

  return (
    <div
      style={{
        width: "100%",
        height: "100%",
        position: "relative",
        overflow: "hidden",
        backgroundColor: "#241920",
      }}
    >
      <div
        style={{
          width: "100%",
          height: "100%",
          transform: `scale(${cameraScale})`,
          transformOrigin: "50% 48%",
        }}
      >
        <svg viewBox="0 0 1080 1920" width="1080" height="1920" style={{ display: "block" }}>
          <defs>
            <linearGradient id="s4DuskSky" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#2A2440" />
              <stop offset="35%" stopColor="#6E3B4E" />
              <stop offset="70%" stopColor="#D66D49" />
              <stop offset="100%" stopColor="#F5B867" />
            </linearGradient>
            <radialGradient id="s4SunGlow" cx="50%" cy="50%" r="50%">
              <stop offset="0%" stopColor="#FFF0B8" stopOpacity="0.95" />
              <stop offset="45%" stopColor="#FF9A4D" stopOpacity="0.5" />
              <stop offset="100%" stopColor="#FF9A4D" stopOpacity="0" />
            </radialGradient>
            <linearGradient id="s4MudLake" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#857468" />
              <stop offset="45%" stopColor="#5D5148" />
              <stop offset="100%" stopColor="#3B332E" />
            </linearGradient>
            <linearGradient id="s4Tanggul" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#634B3B" />
              <stop offset="100%" stopColor="#2E221C" />
            </linearGradient>
          </defs>

          {/* Emotional Sunset Dusk Sky */}
          <rect x="0" y="0" width="1080" height="920" fill="url(#s4DuskSky)" />

          {/* Glowing Setting Sun on Horizon */}
          <circle cx="555" cy="835" r="275" fill="url(#s4SunGlow)" />
          <circle cx="555" cy="845" r="112" fill="#FFE8A6" stroke={INK} strokeWidth="6" opacity="0.92" />

          {/* Soft dusk clouds */}
          <path
            d="M 75 470 Q 175 430 285 455 Q 375 430 435 470 Z"
            fill="#A65558"
            opacity="0.55"
          />
          <path
            d="M 650 405 Q 780 365 905 390 Q 995 375 1045 412 Z"
            fill="#8D4652"
            opacity="0.5"
          />

          {/* Distant Persistent Steam Plumes (still flowing nearly 20 years later) */}
          {horizonSteam.map((st, idx) => {
            const cycle = ((localFrame + st.delay) % 150) / 150;
            const y = interpolate(cycle, [0, 1], [855, 515]);
            const x = st.x + Math.sin(cycle * Math.PI * 2 + idx) * 28;
            const sc = interpolate(cycle, [0, 0.35, 1], [0.35, 0.9, 1.45]) * st.s;
            const op = interpolate(cycle, [0, 0.25, 0.8, 1], [0, 0.45, 0.3, 0]);
            return (
              <g key={idx} transform={`translate(${x}, ${y}) scale(${sc})`} opacity={op}>
                <circle cx="-18" cy="10" r="36" fill="#F2D7BD" />
                <circle cx="18" cy="2" r="42" fill="#FCE6CF" />
                <circle cx="0" cy="-22" r="34" fill="#FFF2E0" />
              </g>
            );
          })}

          {/* Vast Sea of Grey-Brown Mud Stretching to the Horizon */}
          <rect
            x="-20"
            y={860 - mudRise * 0.4}
            width="1120"
            height="1080"
            fill="url(#s4MudLake)"
            stroke={INK}
            strokeWidth="8"
          />

          {/* Warm sunset reflection shimmer on the mud sea */}
          <ellipse cx="555" cy="925" rx="230" ry="22" fill="#E39D68" opacity="0.34" />
          <ellipse cx="555" cy="985" rx="165" ry="15" fill="#D98B59" opacity="0.24" />

          {/* === HALF-SUBMERGED VILLAGE SILHOUETTES & ROOFTOPS === */}
          {/* Tilted electric poles sticking out of the mud */}
          <g stroke={INK} strokeWidth="9" strokeLinecap="round">
            <line x1="185" y1="815" x2="152" y2="1045" />
            <line x1="145" y1="848" x2="218" y2="858" />
            <line x1="875" y1="830" x2="902" y2="1055" />
            <line x1="842" y1="862" x2="915" y2="854" />
          </g>
          {/* Sagging power wire */}
          <path
            d="M 185 852 Q 520 960 875 858"
            fill="none"
            stroke={INK}
            strokeWidth="4"
            opacity="0.65"
          />

          {/* Submerged Mosque Dome / Minaret tip in distance */}
          <g transform={`translate(365, ${875 + mudRise * 0.35})`}>
            <path
              d="M -38 45 Q -38 -15 0 -38 Q 38 -15 38 45 Z"
              fill="#4E7368"
              stroke={INK}
              strokeWidth="7"
            />
            <line x1="0" y1="-38" x2="0" y2="-66" stroke={INK} strokeWidth="6" />
            <circle cx="0" cy="-70" r="8" fill="#FBC50F" stroke={INK} strokeWidth="4" />
          </g>

          {/* Half-submerged Indonesian terracotta rooftops ("kini tinggal atap") */}
          {/* Roof 1 (Left-mid) */}
          <g transform={`translate(175, ${1025 + mudRise * 0.6})`}>
            <path
              d="M 0 85 L 95 0 L 195 85 Z"
              fill="#B84B30"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <path d="M 95 0 L 195 85 L 145 85 L 95 28 Z" fill="#8C331E" />
            <path
              d="M 0 85 L 95 0 L 195 85 Z"
              fill="none"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            {/* Mud lapping around the eaves */}
            <ellipse cx="98" cy="86" rx="115" ry="18" fill="#584C44" stroke={INK} strokeWidth="6" />
          </g>

          {/* Roof 2 (Right-mid, slightly tilted) */}
          <g transform={`translate(665, ${1060 + mudRise * 0.7}) rotate(6)`}>
            <path
              d="M 0 92 L 60 12 L 190 12 L 250 92 Z"
              fill="#C75436"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <path d="M 190 12 L 250 92 L 195 92 L 165 12 Z" fill="#91351E" />
            <path
              d="M 0 92 L 60 12 L 190 12 L 250 92 Z"
              fill="none"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <ellipse cx="125" cy="94" rx="145" ry="20" fill="#52463F" stroke={INK} strokeWidth="6" />
          </g>

          {/* Subtle mud wave ripple lines */}
          <g stroke="#7A6C61" strokeWidth="6" strokeLinecap="round" fill="none" opacity="0.65">
            <path d={`M ${90 + rippleShift} 1215 Q 250 1198 410 1215`} />
            <path d={`M ${580 - rippleShift} 1255 Q 760 1240 940 1255`} />
            <path d={`M ${340 + rippleShift * 0.7} 1045 Q 485 1032 625 1045`} />
          </g>

          {/* === FOREGROUND EARTHEN EMBANKMENT (TANGGUL PENAHAN) === */}
          <path
            d="M -30 1355 Q 270 1280 540 1395 Q 810 1485 1110 1410 L 1110 1940 L -30 1940 Z"
            fill="url(#s4Tanggul)"
            stroke={INK}
            strokeWidth="10"
          />
          {/* Top sunlit highlight ridge of tanggul */}
          <path
            d="M -20 1362 Q 270 1288 540 1402 Q 810 1492 1100 1418"
            fill="none"
            stroke="#9C7A5B"
            strokeWidth="12"
            strokeLinecap="round"
          />
          {/* Small embankment rocks */}
          <ellipse cx="95" cy="1440" rx="34" ry="18" fill="#4A3A30" stroke={INK} strokeWidth="6" />
          <ellipse cx="420" cy="1455" rx="28" ry="14" fill="#4A3A30" stroke={INK} strokeWidth="6" />
          <ellipse cx="890" cy="1510" rx="42" ry="20" fill="#3F3128" stroke={INK} strokeWidth="6" />

          {/* Lone Cel-Shaded Villager Standing on the Tanggul Gazing at the Sunken Village */}
          <g transform="translate(220, 1280)">
            {/* Shadow on embankment */}
            <ellipse cx="0" cy="76" rx="44" ry="13" fill="#211712" opacity="0.6" />
            {/* Legs */}
            <rect x="-20" y="25" width="16" height="48" rx="6" fill="#2A2422" stroke={INK} strokeWidth="6" />
            <rect x="4" y="25" width="16" height="48" rx="6" fill="#2A2422" stroke={INK} strokeWidth="6" />
            {/* Back of jacket/shirt (warm rim-lit silhouette) */}
            <path
              d="M -34 -42 Q 0 -54 34 -42 L 38 34 Q 0 42 -38 34 Z"
              fill="#3F4F5E"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            {/* Sunset rim-light along right shoulder */}
            <path
              d="M 22 -42 L 34 -40 L 36 28"
              fill="none"
              stroke="#F5B867"
              strokeWidth="6"
              strokeLinecap="round"
            />
            {/* Gently fluttering neck scarf in dusk wind */}
            <path
              d={`M 14 -40 Q 56 ${-46 + scarfFlutter} 84 ${-26 + scarfFlutter * 1.4} Q 54 ${-16 + scarfFlutter} 12 -24 Z`}
              fill="#C94E38"
              stroke={INK}
              strokeWidth="6"
              strokeLinejoin="round"
            />
            {/* Head (back view) */}
            <circle cx="0" cy="-72" r="28" fill="#3B2B22" stroke={INK} strokeWidth="8" />
            {/* Traditional black peci / cap */}
            <path
              d="M -26 -82 Q 0 -92 26 -82 L 24 -102 Q 0 -108 -24 -102 Z"
              fill="#1E1A18"
              stroke={INK}
              strokeWidth="6"
              strokeLinejoin="round"
            />
          </g>

          {/* Drifting warm dusk motes */}
          {motes.map((m, idx) => {
            const x = (m.x + localFrame * m.speed) % 1080;
            const y = m.y + Math.sin(localFrame * 0.05 + idx) * 18;
            return (
              <circle
                key={idx}
                cx={x}
                cy={y}
                r="5"
                fill="#FFE6A8"
                opacity={0.45 + Math.sin(localFrame * 0.08 + idx) * 0.25}
              />
            );
          })}
        </svg>
      </div>

      {/* Stat Callout 1: 16 DESA (appears at start of Scene 4, fades smoothly before closing card) */}
      {localFrame >= 18 && localFrame < 400 && (
        <div
          style={{
            position: "absolute",
            top: 200,
            left: 58,
            transform: `scale(${desaPop})`,
            transformOrigin: "left center",
            opacity: interpolate(localFrame, [360, 400], [1, 0], {
              extrapolateLeft: "clamp",
              extrapolateRight: "clamp",
            }),
          }}
        >
          <div
            style={{
              fontFamily: "'Trebuchet MS', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: 108,
              lineHeight: 0.94,
              color: "#FBC50F",
              WebkitTextStroke: `16px ${INK}`,
              paintOrder: "stroke fill",
              textShadow: "0 12px 0 rgba(27,20,16,0.78)",
            }}
          >
            16 DESA
          </div>
          <div
            style={{
              display: "inline-block",
              marginTop: 8,
              backgroundColor: "#1B1410",
              color: "#FFFFFF",
              border: "5px solid #FBC50F",
              borderRadius: 14,
              padding: "6px 22px",
              fontFamily: "'Trebuchet MS', sans-serif",
              fontWeight: 900,
              fontSize: 30,
              letterSpacing: 1.5,
            }}
          >
            TERENDAM LUMPUR
          </div>
        </div>
      )}

      {/* Stat Callout 2: ~20 TAHUN (appears when narrator says "hampir dua puluh tahun berlalu") */}
      {localFrame >= 405 && localFrame < 610 && (
        <div
          style={{
            position: "absolute",
            top: 215,
            right: 58,
            textAlign: "right",
            transform: `scale(${yearsPop})`,
            transformOrigin: "right center",
            opacity: interpolate(localFrame, [575, 610], [1, 0], {
              extrapolateLeft: "clamp",
              extrapolateRight: "clamp",
            }),
          }}
        >
          <div
            style={{
              fontFamily: "'Trebuchet MS', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: 96,
              lineHeight: 0.95,
              color: "#FBC50F",
              WebkitTextStroke: `15px ${INK}`,
              paintOrder: "stroke fill",
              textShadow: "0 12px 0 rgba(27,20,16,0.78)",
            }}
          >
            ~20 TAHUN
          </div>
          <div
            style={{
              display: "inline-block",
              marginTop: 8,
              backgroundColor: "#D93B2B",
              color: "#FFFFFF",
              border: `5px solid ${INK}`,
              borderRadius: 14,
              padding: "6px 22px",
              fontFamily: "'Trebuchet MS', sans-serif",
              fontWeight: 900,
              fontSize: 28,
              letterSpacing: 1.4,
            }}
          >
            MASIH TERUS MENGALIR
          </div>
        </div>
      )}

      {/* Poignant Closing Documentary Title Card (upper center, clean safe space) */}
      {localFrame >= 595 && (
        <div
          style={{
            position: "absolute",
            top: 210,
            left: 72,
            right: 72,
            textAlign: "center",
            opacity: closingOpacity,
          }}
        >
          <div
            style={{
              fontFamily: "'Trebuchet MS', 'Arial Black', sans-serif",
              fontWeight: 900,
              fontSize: 54,
              color: "#FFF8E8",
              letterSpacing: 2,
              WebkitTextStroke: `10px ${INK}`,
              paintOrder: "stroke fill",
              textShadow: "0 8px 18px rgba(0,0,0,0.65)",
            }}
          >
            LUMPUR LAPINDO
          </div>
          <div
            style={{
              marginTop: 10,
              display: "inline-block",
              backgroundColor: "rgba(27,20,16,0.82)",
              color: "#FBC50F",
              border: "4px solid #FBC50F",
              borderRadius: 16,
              padding: "8px 26px",
              fontFamily: "'Trebuchet MS', sans-serif",
              fontWeight: 800,
              fontSize: 28,
              letterSpacing: 2,
            }}
          >
            PORONG, SIDOARJO • 2006 – SEKARANG
          </div>
        </div>
      )}
    </div>
  );
};
