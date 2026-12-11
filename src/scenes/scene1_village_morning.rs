use crate::anim::{interpolate, spring};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 1: 29 Mei 2006 — Porong, Sidoarjo (frames 0..462)
pub fn render_svg(frame: f64, fps: f64) -> String {
    let crack_progress = interpolate(frame, &[345.0, 395.0], &[0.0, 1.0]);
    let erupt_progress = interpolate(frame, &[405.0, 456.0], &[0.0, 1.0]);

    let base_zoom = interpolate(frame, &[0.0, 320.0, 462.0], &[1.0, 1.07, 1.19]);
    let shake_intensity = if frame < 300.0 {
        0.0
    } else {
        interpolate(frame, &[300.0, 360.0, 415.0, 462.0], &[2.0, 11.0, 18.0, 12.0])
    };
    let shake_x = (frame * 2.7).sin() * shake_intensity;
    let shake_y = (frame * 3.4).cos() * shake_intensity * 0.7;

    let smoke_overlay = interpolate(frame, &[385.0, 460.0], &[0.0, 0.28]);

    let cloud_drift = frame * 0.45;
    let cloud1_x = (cloud_drift % 1350.0) - 180.0;
    let cloud2_x = ((cloud_drift * 0.7 + 520.0) % 1350.0) - 180.0;
    let palm_sway = (frame * 0.055).sin() * 4.0;
    let villager_step = if frame < 340.0 {
        (frame * 0.14).sin() * 5.0
    } else {
        0.0
    };
    let villager_x = interpolate(frame, &[0.0, 330.0], &[170.0, 290.0]);
    let shock_pop = spring((frame - 348.0).max(0.0), fps, 11.0, 220.0, 1.0);
    let badge_pop = spring((frame - 14.0).max(0.0), fps, 14.0, 160.0, 1.0);

    // Camera transform around (54% of 1080 = 583.2, 62% of 1920 = 1190.4)
    let cx = 583.2;
    let cy = 1190.4;

    let mut out = String::with_capacity(10_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s1Sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#5AA9E6"/>
      <stop offset="48%" stop-color="#9ED5F2"/>
      <stop offset="82%" stop-color="#FBE2A4"/>
      <stop offset="100%" stop-color="#F7BA6B"/>
    </linearGradient>
    <linearGradient id="s1Sun" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FFF7B2"/>
      <stop offset="100%" stop-color="#FFBA42"/>
    </linearGradient>
    <linearGradient id="s1HillBack" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#65A36E"/>
      <stop offset="100%" stop-color="#42764F"/>
    </linearGradient>
    <linearGradient id="s1Paddy" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#8BD14F"/>
      <stop offset="55%" stop-color="#62AD38"/>
      <stop offset="100%" stop-color="#3E7C29"/>
    </linearGradient>
    <linearGradient id="s1MudJet" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="#3B312B"/>
      <stop offset="55%" stop-color="#63554B"/>
      <stop offset="100%" stop-color="#8E7F72"/>
    </linearGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#F6BE6C"/>

  <g transform="translate({cx:.2},{cy:.2}) scale({base_zoom:.4}) translate({tx:.2},{ty:.2})">
    <rect x="0" y="0" width="1080" height="1180" fill="url(#s1Sky)"/>

    <!-- Warm Morning Sun -->
    <g transform="translate(865,435)">
      <circle cx="0" cy="0" r="155" fill="#FFF2A8" opacity="0.26"/>
      <circle cx="0" cy="0" r="96" fill="url(#s1Sun)" stroke="{INK}" stroke-width="8"/>
      <path d="M -45 -45 A 68 68 0 0 1 35 -55" fill="none" stroke="#FFFBE0" stroke-width="9" stroke-linecap="round"/>
    </g>

    <!-- Fluffy Cel-Shaded Clouds -->
    <g transform="translate({cloud1_x:.2},235)">
      <path d="M 40 72 C 12 72 0 50 18 32 C 26 8 68 0 92 16 C 118 -4 168 6 178 36 C 206 38 214 72 184 72 Z" fill="#FFFDF6" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
      <path d="M 28 63 Q 108 55 190 64" fill="none" stroke="#DFECF5" stroke-width="10" stroke-linecap="round"/>
    </g>
    <g transform="translate({cloud2_x:.2},435)">
      <path d="M 25 60 C 4 60 0 38 22 28 C 34 6 76 4 95 22 C 122 8 158 24 156 48 C 174 50 172 60 152 60 Z" fill="#FFFDF6" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
    </g>

    <!-- Distant Volcanoes -->
    <path d="M -30 960 L 230 695 Q 275 655 320 695 L 590 960 Z" fill="#7EA6B8" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
    <path d="M 230 695 Q 275 655 320 695 L 365 740 L 295 765 L 250 740 L 195 755 Z" fill="#A4C4D4" opacity="0.55"/>
    <path d="M 480 960 L 790 660 Q 845 615 900 665 L 1120 960 Z" fill="#6992A6" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>

    <!-- Rolling Green Hills -->
    <path d="M -20 990 Q 260 830 560 940 Q 850 840 1100 965 L 1100 1160 L -20 1160 Z" fill="url(#s1HillBack)" stroke="{INK}" stroke-width="8"/>

    <!-- House 1 (Left) -->
    <g transform="translate(88,845)">
      <rect x="22" y="72" width="148" height="102" rx="6" fill="#F4E6CC" stroke="{INK}" stroke-width="8"/>
      <rect x="132" y="72" width="38" height="102" fill="#DBC6A4"/>
      <rect x="22" y="72" width="148" height="102" rx="6" fill="none" stroke="{INK}" stroke-width="8"/>
      <path d="M 0 78 L 96 8 L 192 78 Z" fill="#D45735" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M 96 8 L 192 78 L 138 78 L 96 34 Z" fill="#A83C22"/>
      <path d="M 0 78 L 96 8 L 192 78 Z" fill="none" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <rect x="48" y="108" width="38" height="66" rx="4" fill="#7A4C2C" stroke="{INK}" stroke-width="6"/>
      <rect x="104" y="104" width="42" height="38" rx="4" fill="#77C4E6" stroke="{INK}" stroke-width="6"/>
    </g>

    <!-- House 2 (Center-Right) -->
    <g transform="translate(650,820)">
      <rect x="25" y="84" width="182" height="112" rx="6" fill="#F8EED8" stroke="{INK}" stroke-width="8"/>
      <rect x="160" y="84" width="47" height="112" fill="#DFCBB0"/>
      <rect x="25" y="84" width="182" height="112" rx="6" fill="none" stroke="{INK}" stroke-width="8"/>
      <path d="M 0 92 L 62 24 L 170 24 L 232 92 Z" fill="#DF643E" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M 170 24 L 232 92 L 175 92 L 148 24 Z" fill="#B24223"/>
      <path d="M 0 92 L 62 24 L 170 24 L 232 92 Z" fill="none" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <rect x="56" y="118" width="42" height="78" rx="4" fill="#744627" stroke="{INK}" stroke-width="6"/>
      <rect x="116" y="114" width="46" height="40" rx="4" fill="#7CC8EA" stroke="{INK}" stroke-width="6"/>
    </g>

    <!-- Swaying Coconut Palm -->
    <g transform="translate(935,1020) rotate({palm_trunk:.2})">
      <path d="M 0 0 Q -26 -140 -10 -275" fill="none" stroke="{INK}" stroke-width="30" stroke-linecap="round"/>
      <path d="M 0 0 Q -26 -140 -10 -275" fill="none" stroke="#9C6B43" stroke-width="16" stroke-linecap="round"/>
      <g transform="translate(-10,-275) rotate({palm_sway:.2})">
        <path d="M 0 0 Q -70 -35 -120 12 Q -55 -2 0 0 Z" fill="#44993B" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
        <path d="M 0 0 Q -50 -78 -115 -60 Q -48 -42 0 0 Z" fill="#59B849" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
        <path d="M 0 0 Q 65 -68 122 -30 Q 55 -26 0 0 Z" fill="#59B849" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
        <path d="M 0 0 Q 75 -12 118 42 Q 52 10 0 0 Z" fill="#3C8734" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
        <circle cx="-12" cy="14" r="14" fill="#6E4A25" stroke="{INK}" stroke-width="6"/>
        <circle cx="10" cy="18" r="13" fill="#825A2E" stroke="{INK}" stroke-width="6"/>
      </g>
    </g>

    <!-- Foreground Rice Paddy -->
    <path d="M -30 1015 Q 540 970 1110 1015 L 1110 1940 L -30 1940 Z" fill="url(#s1Paddy)" stroke="{INK}" stroke-width="9"/>
    <path d="M -20 1165 Q 540 1125 1100 1165" fill="none" stroke="#3B6E24" stroke-width="14"/>
    <path d="M -20 1160 Q 540 1120 1100 1160" fill="none" stroke="#A5DE65" stroke-width="6"/>
    <path d="M -20 1375 Q 520 1330 1100 1375" fill="none" stroke="#336220" stroke-width="16"/>
    <path d="M 390 1005 L 260 1930" fill="none" stroke="#336220" stroke-width="12" opacity="0.7"/>
    <path d="M 760 1005 L 910 1930" fill="none" stroke="#336220" stroke-width="12" opacity="0.7"/>

    <!-- Villager (Pak Tani with Caping) -->
    <g transform="translate({villager_x:.2},{vy:.2})">
      <ellipse cx="0" cy="108" rx="48" ry="15" fill="#234818" opacity="0.55"/>
      <rect x="-24" y="56" width="18" height="48" rx="8" fill="#3B3530" stroke="{INK}" stroke-width="7"/>
      <rect x="6" y="56" width="18" height="48" rx="8" fill="#3B3530" stroke="{INK}" stroke-width="7"/>
      <path d="M -36 -18 Q 0 -30 36 -18 L 42 64 Q 0 74 -42 64 Z" fill="#E5E1D4" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M -32 -12 L 28 52 L 10 64 L -38 8 Z" fill="#3A6E8C" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
      <circle cx="0" cy="-54" r="34" fill="#E9B282" stroke="{INK}" stroke-width="8"/>
      <circle cx="11" cy="-58" r="{eye_r:.1}" fill="{INK}"/>
      <circle cx="24" cy="-58" r="{eye_r:.1}" fill="{INK}"/>
      {mouth}
      <path d="M -64 -78 L 0 -132 L 64 -78 Q 0 -65 -64 -78 Z" fill="#E3BA68" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M 0 -132 L 64 -78 Q 24 -72 0 -74 Z" fill="#C49644"/>
      <path d="M -64 -78 L 0 -132 L 64 -78 Q 0 -65 -64 -78 Z" fill="none" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
"##,
        tx = -cx + shake_x,
        ty = -cy + shake_y,
        palm_trunk = palm_sway * 0.4,
        vy = 1235.0 + villager_step,
        eye_r = if frame > 345.0 { 6.5 } else { 4.5 },
        mouth = if frame > 345.0 {
            format!(r##"<ellipse cx="18" cy="-40" rx="8" ry="10" fill="#7D241C" stroke="{INK}" stroke-width="4"/>"##)
        } else {
            format!(r##"<path d="M 10 -43 Q 18 -36 25 -43" fill="none" stroke="{INK}" stroke-width="5" stroke-linecap="round"/>"##)
        }
    );

    if frame > 348.0 {
        let _ = write!(
            out,
            r##"      <g transform="translate(42,-168) scale({shock_pop:.4})">
        <circle cx="0" cy="0" r="34" fill="{YELLOW}" stroke="{INK}" stroke-width="8"/>
        <rect x="-6" y="-20" width="12" height="24" rx="5" fill="{INK}"/>
        <circle cx="0" cy="15" r="6" fill="{INK}"/>
      </g>"##
        );
    }
    out.push_str("\n    </g>\n");

    // Ground Crack / Fissure
    if crack_progress > 0.0 {
        let _ = write!(
            out,
            r##"    <g transform="translate(615,1285)">
      <ellipse cx="0" cy="12" rx="{rx1:.2}" ry="{ry1:.2}" fill="#4C3E34" stroke="{INK}" stroke-width="9"/>
      <path d="M 0 0 L {c1x:.2} {c1y:.2} L {c2x:.2} {c2y:.2}" fill="none" stroke="{INK}" stroke-width="11" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M 0 0 L {c3x:.2} {c3y:.2} L {c4x:.2} {c4y:.2}" fill="none" stroke="{INK}" stroke-width="11" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M -15 8 L {c5x:.2} {c5y:.2}" fill="none" stroke="{INK}" stroke-width="9" stroke-linecap="round"/>
      <ellipse cx="0" cy="12" rx="{rx2:.2}" ry="{ry2:.2}" fill="#1D1613"/>
    </g>
"##,
            rx1 = 165.0 * crack_progress,
            ry1 = 52.0 * crack_progress,
            c1x = -180.0 * crack_progress,
            c1y = 38.0 * crack_progress,
            c2x = -245.0 * crack_progress,
            c2y = 12.0 * crack_progress,
            c3x = 165.0 * crack_progress,
            c3y = -26.0 * crack_progress,
            c4x = 235.0 * crack_progress,
            c4y = 22.0 * crack_progress,
            c5x = -75.0 * crack_progress,
            c5y = 118.0 * crack_progress,
            rx2 = 118.0 * crack_progress,
            ry2 = 34.0 * crack_progress,
        );
    }

    // Hot Mud & Steam Eruption Geyser
    if erupt_progress > 0.0 {
        let _ = write!(
            out,
            r##"    <g transform="translate(615,1292)">
      <g opacity="{sop:.3}" transform="translate(0,{sy:.2}) scale({ss:.4})">
        <circle cx="-65" cy="10" r="85" fill="#ECEAE5" stroke="{INK}" stroke-width="7"/>
        <circle cx="55" cy="-18" r="95" fill="#F5F3EE" stroke="{INK}" stroke-width="7"/>
        <circle cx="0" cy="-78" r="78" fill="#FFFFFF" stroke="{INK}" stroke-width="7"/>
      </g>
      <path d="M -88 0 Q -52 {m1:.2} -75 {m2:.2} Q 0 {m3:.2} 78 {m4:.2} Q 52 {m5:.2} 88 0 Z" fill="url(#s1MudJet)" stroke="{INK}" stroke-width="10" stroke-linejoin="round"/>
      <path d="M -28 -20 Q -14 {h1:.2} -22 {h2:.2}" fill="none" stroke="#9C8D7E" stroke-width="16" stroke-linecap="round"/>
      <circle cx="{d1x:.2}" cy="{d1y:.2}" r="24" fill="#5A4C43" stroke="{INK}" stroke-width="7"/>
      <circle cx="{d2x:.2}" cy="{d2y:.2}" r="28" fill="#5A4C43" stroke="{INK}" stroke-width="7"/>
      <circle cx="{d3x:.2}" cy="{d3y:.2}" r="20" fill="#6B5C52" stroke="{INK}" stroke-width="7"/>
      <circle cx="{d4x:.2}" cy="{d4y:.2}" r="18" fill="#4D4038" stroke="{INK}" stroke-width="7"/>
    </g>
"##,
            sop = erupt_progress * 0.9,
            sy = -390.0 * erupt_progress,
            ss = 0.55 + erupt_progress * 0.65,
            m1 = -220.0 * erupt_progress,
            m2 = -410.0 * erupt_progress,
            m3 = -490.0 * erupt_progress,
            m4 = -405.0 * erupt_progress,
            m5 = -215.0 * erupt_progress,
            h1 = -195.0 * erupt_progress,
            h2 = -365.0 * erupt_progress,
            d1x = -140.0 * erupt_progress,
            d1y = -310.0 * erupt_progress,
            d2x = 155.0 * erupt_progress,
            d2y = -285.0 * erupt_progress,
            d3x = -45.0 * erupt_progress,
            d3y = -520.0 * erupt_progress,
            d4x = 80.0 * erupt_progress,
            d4y = -485.0 * erupt_progress,
        );
    }

    let _ = write!(
        out,
        r##"    <rect x="0" y="0" width="1080" height="1920" fill="#2B211B" opacity="{smoke_overlay:.3}"/>
  </g>

  <!-- Top Date & Location Badge -->
  <g transform="translate(540,124) scale({badge_pop:.4})">
    <rect x="-360" y="-32" width="720" height="78" rx="24" fill="{INK}" opacity="0.85" transform="translate(0,10)"/>
    <rect x="-360" y="-42" width="720" height="78" rx="24" fill="{YELLOW}" stroke="{INK}" stroke-width="7"/>
    <text x="0" y="10" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="35" letter-spacing="1.5">29 MEI 2006 • PORONG, SIDOARJO</text>
  </g>
</g>"##
    );

    out
}
