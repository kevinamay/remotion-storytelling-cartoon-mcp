import React from "react";
import { interpolate, spring, useCurrentFrame, useVideoConfig } from "remotion";

const INK = "#1B1410";

export const Scene1VillageMorning: React.FC = () => {
  const frame = useCurrentFrame(); // 0 .. 462
  const { fps } = useVideoConfig();

  // Timeline inside Scene 1:
  // 0..295: peaceful golden morning in Porong
  // 295..355: warning tremor starts
  // 355..412: rice field cracks wide open
  // 412..462: hot grey-brown mud + steam bursts upward!
  const crackProgress = interpolate(frame, [345, 395], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const eruptProgress = interpolate(frame, [405, 456], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  // Camera zoom + dramatic earthquake shake
  const baseZoom = interpolate(frame, [0, 320, 462], [1.0, 1.07, 1.19], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const shakeIntensity =
    frame < 300
      ? 0
      : interpolate(frame, [300, 360, 415, 462], [2, 11, 18, 12], {
          extrapolateLeft: "clamp",
          extrapolateRight: "clamp",
        });
  const shakeX = Math.sin(frame * 2.7) * shakeIntensity;
  const shakeY = Math.cos(frame * 3.4) * shakeIntensity * 0.7;

  // Sky mood shifts slightly from warm golden dawn to tense smoky amber on eruption
  const smokeOverlay = interpolate(frame, [385, 460], [0, 0.28], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  // Gentle breeze on clouds, palms, and villager
  const cloudDrift = frame * 0.45;
  const palmSway = Math.sin(frame * 0.055) * 4;
  const villagerStep = frame < 340 ? Math.sin(frame * 0.14) * 5 : 0;
  const villagerX = interpolate(frame, [0, 330], [170, 290], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const shockPop = spring({
    frame: Math.max(0, frame - 348),
    fps,
    config: { damping: 11, stiffness: 220 },
  });

  // Top date badge entrance
  const badgePop = spring({
    frame: Math.max(0, frame - 14),
    fps,
    config: { damping: 14, stiffness: 160 },
  });

  return (
    <div
      style={{
        width: "100%",
        height: "100%",
        position: "relative",
        overflow: "hidden",
        backgroundColor: "#F6BE6C",
      }}
    >
      {/* Animated camera container */}
      <div
        style={{
          width: "100%",
          height: "100%",
          transform: `scale(${baseZoom}) translate(${shakeX}px, ${shakeY}px)`,
          transformOrigin: "54% 62%",
        }}
      >
        <svg
          viewBox="0 0 1080 1920"
          width="1080"
          height="1920"
          style={{ display: "block" }}
        >
          <defs>
            <linearGradient id="s1Sky" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#5AA9E6" />
              <stop offset="48%" stopColor="#9ED5F2" />
              <stop offset="82%" stopColor="#FBE2A4" />
              <stop offset="100%" stopColor="#F7BA6B" />
            </linearGradient>
            <linearGradient id="s1Sun" x1="0" y1="0" x2="1" y2="1">
              <stop offset="0%" stopColor="#FFF7B2" />
              <stop offset="100%" stopColor="#FFBA42" />
            </linearGradient>
            <linearGradient id="s1HillBack" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#65A36E" />
              <stop offset="100%" stopColor="#42764F" />
            </linearGradient>
            <linearGradient id="s1Paddy" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#8BD14F" />
              <stop offset="55%" stopColor="#62AD38" />
              <stop offset="100%" stopColor="#3E7C29" />
            </linearGradient>
            <linearGradient id="s1MudJet" x1="0" y1="1" x2="0" y2="0">
              <stop offset="0%" stopColor="#3B312B" />
              <stop offset="55%" stopColor="#63554B" />
              <stop offset="100%" stopColor="#8E7F72" />
            </linearGradient>
          </defs>

          {/* Sky */}
          <rect x="0" y="0" width="1080" height="1180" fill="url(#s1Sky)" />

          {/* Warm Morning Sun + Rays */}
          <g transform="translate(865, 435)">
            <circle cx="0" cy="0" r="155" fill="#FFF2A8" opacity="0.26" />
            <circle
              cx="0"
              cy="0"
              r="96"
              fill="url(#s1Sun)"
              stroke={INK}
              strokeWidth="8"
            />
            <path
              d="M -45 -45 A 68 68 0 0 1 35 -55"
              fill="none"
              stroke="#FFFBE0"
              strokeWidth="9"
              strokeLinecap="round"
            />
          </g>

          {/* Fluffy Cel-Shaded Clouds */}
          <g transform={`translate(${(cloudDrift % 1350) - 180}, 235)`}>
            <path
              d="M 40 72 C 12 72 0 50 18 32 C 26 8 68 0 92 16 C 118 -4 168 6 178 36 C 206 38 214 72 184 72 Z"
              fill="#FFFDF6"
              stroke={INK}
              strokeWidth="7"
              strokeLinejoin="round"
            />
            <path
              d="M 28 63 Q 108 55 190 64"
              fill="none"
              stroke="#DFECF5"
              strokeWidth="10"
              strokeLinecap="round"
            />
          </g>

          <g transform={`translate(${((cloudDrift * 0.7 + 520) % 1350) - 180}, 435)`}>
            <path
              d="M 25 60 C 4 60 0 38 22 28 C 34 6 76 4 95 22 C 122 8 158 24 156 48 C 174 50 172 60 152 60 Z"
              fill="#FFFDF6"
              stroke={INK}
              strokeWidth="6"
              strokeLinejoin="round"
            />
          </g>

          {/* Distant Volcano Silhouette (Gunung Penanggungan / Arjuno vibe in East Java) */}
          <path
            d="M -30 960 L 230 695 Q 275 655 320 695 L 590 960 Z"
            fill="#7EA6B8"
            stroke={INK}
            strokeWidth="8"
            strokeLinejoin="round"
          />
          <path
            d="M 230 695 Q 275 655 320 695 L 365 740 L 295 765 L 250 740 L 195 755 Z"
            fill="#A4C4D4"
            opacity="0.55"
          />
          <path
            d="M 480 960 L 790 660 Q 845 615 900 665 L 1120 960 Z"
            fill="#6992A6"
            stroke={INK}
            strokeWidth="8"
            strokeLinejoin="round"
          />

          {/* Rolling Green Hills */}
          <path
            d="M -20 990 Q 260 830 560 940 Q 850 840 1100 965 L 1100 1160 L -20 1160 Z"
            fill="url(#s1HillBack)"
            stroke={INK}
            strokeWidth="8"
          />

          {/* Midground Village Cluster (Indonesian Terracotta Roof Houses) */}
          {/* House 1 (Left) */}
          <g transform="translate(88, 845)">
            <rect
              x="22"
              y="72"
              width="148"
              height="102"
              rx="6"
              fill="#F4E6CC"
              stroke={INK}
              strokeWidth="8"
            />
            {/* Cel shadow side */}
            <rect x="132" y="72" width="38" height="102" fill="#DBC6A4" />
            <rect
              x="22"
              y="72"
              width="148"
              height="102"
              rx="6"
              fill="none"
              stroke={INK}
              strokeWidth="8"
            />
            {/* Roof */}
            <path
              d="M 0 78 L 96 8 L 192 78 Z"
              fill="#D45735"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <path
              d="M 96 8 L 192 78 L 138 78 L 96 34 Z"
              fill="#A83C22"
            />
            <path
              d="M 0 78 L 96 8 L 192 78 Z"
              fill="none"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            {/* Door & Window */}
            <rect
              x="48"
              y="108"
              width="38"
              height="66"
              rx="4"
              fill="#7A4C2C"
              stroke={INK}
              strokeWidth="6"
            />
            <rect
              x="104"
              y="104"
              width="42"
              height="38"
              rx="4"
              fill="#77C4E6"
              stroke={INK}
              strokeWidth="6"
            />
          </g>

          {/* House 2 (Center-Right) */}
          <g transform="translate(650, 820)">
            <rect
              x="25"
              y="84"
              width="182"
              height="112"
              rx="6"
              fill="#F8EED8"
              stroke={INK}
              strokeWidth="8"
            />
            <rect x="160" y="84" width="47" height="112" fill="#DFCBB0" />
            <rect
              x="25"
              y="84"
              width="182"
              height="112"
              rx="6"
              fill="none"
              stroke={INK}
              strokeWidth="8"
            />
            {/* Joglo / Limasan style roof */}
            <path
              d="M 0 92 L 62 24 L 170 24 L 232 92 Z"
              fill="#DF643E"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <path
              d="M 170 24 L 232 92 L 175 92 L 148 24 Z"
              fill="#B24223"
            />
            <path
              d="M 0 92 L 62 24 L 170 24 L 232 92 Z"
              fill="none"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <rect
              x="56"
              y="118"
              width="42"
              height="78"
              rx="4"
              fill="#744627"
              stroke={INK}
              strokeWidth="6"
            />
            <rect
              x="116"
              y="114"
              width="46"
              height="40"
              rx="4"
              fill="#7CC8EA"
              stroke={INK}
              strokeWidth="6"
            />
          </g>

          {/* Swaying Coconut Palm Tree (Right) */}
          <g transform={`translate(935, 1020) rotate(${palmSway * 0.4})`}>
            <path
              d="M 0 0 Q -26 -140 -10 -275"
              fill="none"
              stroke={INK}
              strokeWidth="30"
              strokeLinecap="round"
            />
            <path
              d="M 0 0 Q -26 -140 -10 -275"
              fill="none"
              stroke="#9C6B43"
              strokeWidth="16"
              strokeLinecap="round"
            />
            <g transform={`translate(-10, -275) rotate(${palmSway})`}>
              <path
                d="M 0 0 Q -70 -35 -120 12 Q -55 -2 0 0 Z"
                fill="#44993B"
                stroke={INK}
                strokeWidth="7"
                strokeLinejoin="round"
              />
              <path
                d="M 0 0 Q -50 -78 -115 -60 Q -48 -42 0 0 Z"
                fill="#59B849"
                stroke={INK}
                strokeWidth="7"
                strokeLinejoin="round"
              />
              <path
                d="M 0 0 Q 65 -68 122 -30 Q 55 -26 0 0 Z"
                fill="#59B849"
                stroke={INK}
                strokeWidth="7"
                strokeLinejoin="round"
              />
              <path
                d="M 0 0 Q 75 -12 118 42 Q 52 10 0 0 Z"
                fill="#3C8734"
                stroke={INK}
                strokeWidth="7"
                strokeLinejoin="round"
              />
              <circle cx="-12" cy="14" r="14" fill="#6E4A25" stroke={INK} strokeWidth="6" />
              <circle cx="10" cy="18" r="13" fill="#825A2E" stroke={INK} strokeWidth="6" />
            </g>
          </g>

          {/* Lush Foreground Rice Paddy Field */}
          <path
            d="M -30 1015 Q 540 970 1110 1015 L 1110 1940 L -30 1940 Z"
            fill="url(#s1Paddy)"
            stroke={INK}
            strokeWidth="9"
          />

          {/* Paddy field bund lines (pematang sawah) */}
          <path
            d="M -20 1165 Q 540 1125 1100 1165"
            fill="none"
            stroke="#3B6E24"
            strokeWidth="14"
          />
          <path
            d="M -20 1160 Q 540 1120 1100 1160"
            fill="none"
            stroke="#A5DE65"
            strokeWidth="6"
          />
          <path
            d="M -20 1375 Q 520 1330 1100 1375"
            fill="none"
            stroke="#336220"
            strokeWidth="16"
          />
          <path
            d="M 390 1005 L 260 1930"
            fill="none"
            stroke="#336220"
            strokeWidth="12"
            opacity="0.7"
          />
          <path
            d="M 760 1005 L 910 1930"
            fill="none"
            stroke="#336220"
            strokeWidth="12"
            opacity="0.7"
          />

          {/* Cute Cel-Shaded Cartoon Villager (Pak Tani with Caping Hat) */}
          <g transform={`translate(${villagerX}, ${1235 + villagerStep})`}>
            {/* Ground shadow */}
            <ellipse cx="0" cy="108" rx="48" ry="15" fill="#234818" opacity="0.55" />
            {/* Legs */}
            <rect x="-24" y="56" width="18" height="48" rx="8" fill="#3B3530" stroke={INK} strokeWidth="7" />
            <rect x="6" y="56" width="18" height="48" rx="8" fill="#3B3530" stroke={INK} strokeWidth="7" />
            {/* Torso / Shirt */}
            <path
              d="M -36 -18 Q 0 -30 36 -18 L 42 64 Q 0 74 -42 64 Z"
              fill="#E5E1D4"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            {/* Sarong sash */}
            <path
              d="M -32 -12 L 28 52 L 10 64 L -38 8 Z"
              fill="#3A6E8C"
              stroke={INK}
              strokeWidth="6"
              strokeLinejoin="round"
            />
            {/* Head */}
            <circle cx="0" cy="-54" r="34" fill="#E9B282" stroke={INK} strokeWidth="8" />
            {/* Eyes (wide open in shock once tremor hits) */}
            <circle cx="11" cy="-58" r={frame > 345 ? 6.5 : 4.5} fill={INK} />
            <circle cx="24" cy="-58" r={frame > 345 ? 6.5 : 4.5} fill={INK} />
            {frame > 345 ? (
              <ellipse cx="18" cy="-40" rx="8" ry="10" fill="#7D241C" stroke={INK} strokeWidth="4" />
            ) : (
              <path d="M 10 -43 Q 18 -36 25 -43" fill="none" stroke={INK} strokeWidth="5" strokeLinecap="round" />
            )}
            {/* Traditional Caping Bamboo Hat */}
            <path
              d="M -64 -78 L 0 -132 L 64 -78 Q 0 -65 -64 -78 Z"
              fill="#E3BA68"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />
            <path d="M 0 -132 L 64 -78 Q 24 -72 0 -74 Z" fill="#C49644" />
            <path
              d="M -64 -78 L 0 -132 L 64 -78 Q 0 -65 -64 -78 Z"
              fill="none"
              stroke={INK}
              strokeWidth="8"
              strokeLinejoin="round"
            />

            {/* Comic Shock "!" Bubble */}
            {frame > 348 && (
              <g
                transform={`translate(42, -168) scale(${shockPop})`}
                style={{ transformOrigin: "0px 0px" }}
              >
                <circle cx="0" cy="0" r="34" fill="#FBC50F" stroke={INK} strokeWidth="8" />
                <rect x="-6" y="-20" width="12" height="24" rx="5" fill={INK} />
                <circle cx="0" cy="15" r="6" fill={INK} />
              </g>
            )}
          </g>

          {/* Ground Crack / Fissure Opening in Center-Right Paddy */}
          {crackProgress > 0 && (
            <g transform="translate(615, 1285)">
              {/* Dark fractured mud rim */}
              <ellipse
                cx="0"
                cy="12"
                rx={165 * crackProgress}
                ry={52 * crackProgress}
                fill="#4C3E34"
                stroke={INK}
                strokeWidth="9"
              />
              {/* Jagged crack lines spreading outward */}
              <path
                d={`M 0 0 L ${-180 * crackProgress} ${38 * crackProgress} L ${-245 * crackProgress} ${12 * crackProgress}`}
                fill="none"
                stroke={INK}
                strokeWidth="11"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
              <path
                d={`M 0 0 L ${165 * crackProgress} ${-26 * crackProgress} L ${235 * crackProgress} ${22 * crackProgress}`}
                fill="none"
                stroke={INK}
                strokeWidth="11"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
              <path
                d={`M -15 8 L ${-75 * crackProgress} ${118 * crackProgress}`}
                fill="none"
                stroke={INK}
                strokeWidth="9"
                strokeLinecap="round"
              />
              {/* Deep dark chasm core */}
              <ellipse
                cx="0"
                cy="12"
                rx={118 * crackProgress}
                ry={34 * crackProgress}
                fill="#1D1613"
              />
            </g>
          )}

          {/* Hot Mud & Steam Eruption Geyser (frames 405..462) */}
          {eruptProgress > 0 && (
            <g transform="translate(615, 1292)">
              {/* Rising hot steam clouds */}
              <g
                opacity={eruptProgress * 0.9}
                transform={`translate(0, ${-390 * eruptProgress}) scale(${0.55 + eruptProgress * 0.65})`}
              >
                <circle cx="-65" cy="10" r="85" fill="#ECEAE5" stroke={INK} strokeWidth="7" />
                <circle cx="55" cy="-18" r="95" fill="#F5F3EE" stroke={INK} strokeWidth="7" />
                <circle cx="0" cy="-78" r="78" fill="#FFFFFF" stroke={INK} strokeWidth="7" />
              </g>

              {/* Main mud column jet */}
              <path
                d={`M -88 0 Q -52 ${-220 * eruptProgress} -75 ${-410 * eruptProgress} Q 0 ${-490 * eruptProgress} 78 ${-405 * eruptProgress} Q 52 ${-215 * eruptProgress} 88 0 Z`}
                fill="url(#s1MudJet)"
                stroke={INK}
                strokeWidth="10"
                strokeLinejoin="round"
              />
              {/* Cel highlight on mud column */}
              <path
                d={`M -28 -20 Q -14 ${-195 * eruptProgress} -22 ${-365 * eruptProgress}`}
                fill="none"
                stroke="#9C8D7E"
                strokeWidth="16"
                strokeLinecap="round"
              />
              {/* Flying cel-shaded mud droplets */}
              <circle
                cx={-140 * eruptProgress}
                cy={-310 * eruptProgress}
                r="24"
                fill="#5A4C43"
                stroke={INK}
                strokeWidth="7"
              />
              <circle
                cx={155 * eruptProgress}
                cy={-285 * eruptProgress}
                r="28"
                fill="#5A4C43"
                stroke={INK}
                strokeWidth="7"
              />
              <circle
                cx={-45 * eruptProgress}
                cy={-520 * eruptProgress}
                r="20"
                fill="#6B5C52"
                stroke={INK}
                strokeWidth="7"
              />
              <circle
                cx={80 * eruptProgress}
                cy={-485 * eruptProgress}
                r="18"
                fill="#4D4038"
                stroke={INK}
                strokeWidth="7"
              />
            </g>
          )}

          {/* Subtle smoky tint as eruption hits */}
          <rect
            x="0"
            y="0"
            width="1080"
            height="1920"
            fill="#2B211B"
            opacity={smokeOverlay}
          />
        </svg>
      </div>

      {/* Top Date & Location Storytelling Badge */}
      <div
        style={{
          position: "absolute",
          top: 84,
          left: 0,
          right: 0,
          display: "flex",
          justifyContent: "center",
          transform: `scale(${badgePop})`,
        }}
      >
        <div
          style={{
            backgroundColor: "#FBC50F",
            color: INK,
            border: `7px solid ${INK}`,
            borderRadius: 24,
            padding: "14px 34px",
            fontFamily: "'Trebuchet MS', 'Segoe UI', sans-serif",
            fontWeight: 900,
            fontSize: 36,
            letterSpacing: 1.5,
            boxShadow: "0 10px 0 rgba(27,20,16,0.85)",
          }}
        >
          29 MEI 2006 • PORONG, SIDOARJO
        </div>
      </div>
    </div>
  );
};
