use crate::anim::{interpolate, spring};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 4: Emotional Dusk Sunset Over Sunken Village Behind Tanggul (local frames 0..815)
pub fn render_svg(local_frame: f64, fps: f64) -> String {
    let camera_scale = interpolate(local_frame, &[0.0, 815.0], &[1.14, 1.0]);
    let mud_rise = interpolate(local_frame, &[0.0, 260.0], &[0.0, 26.0]);

    let desa_pop = spring((local_frame - 18.0).max(0.0), fps, 13.0, 180.0, 1.0);
    let years_pop = spring((local_frame - 405.0).max(0.0), fps, 13.0, 180.0, 1.0);
    let closing_opacity = interpolate(local_frame, &[595.0, 650.0], &[0.0, 1.0]);

    let ripple_shift = (local_frame * 0.05).sin() * 14.0;
    let scarf_flutter = (local_frame * 0.14).sin() * 9.0;

    let horizon_steam: [(f64, f64, f64); 3] = [(540.0, 0.0, 1.0), (610.0, 45.0, 0.8), (485.0, 85.0, 0.9)];
    let motes: [(f64, f64, f64); 5] = [
        (160.0, 620.0, 0.6),
        (380.0, 490.0, 0.45),
        (760.0, 540.0, 0.55),
        (920.0, 690.0, 0.4),
        (620.0, 380.0, 0.5),
    ];

    let mut out = String::with_capacity(11_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s4DuskSky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#2A2440"/>
      <stop offset="35%" stop-color="#6E3B4E"/>
      <stop offset="70%" stop-color="#D66D49"/>
      <stop offset="100%" stop-color="#F5B867"/>
    </linearGradient>
    <radialGradient id="s4SunGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF0B8" stop-opacity="0.95"/>
      <stop offset="45%" stop-color="#FF9A4D" stop-opacity="0.5"/>
      <stop offset="100%" stop-color="#FF9A4D" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s4MudLake" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#857468"/>
      <stop offset="45%" stop-color="#5D5148"/>
      <stop offset="100%" stop-color="#3B332E"/>
    </linearGradient>
    <linearGradient id="s4Tanggul" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#634B3B"/>
      <stop offset="100%" stop-color="#2E221C"/>
    </linearGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#241920"/>

  <g transform="translate(540,921.6) scale({camera_scale:.4}) translate(-540,-921.6)">
    <rect x="0" y="0" width="1080" height="920" fill="url(#s4DuskSky)"/>

    <!-- Setting Sun on Horizon -->
    <circle cx="555" cy="835" r="275" fill="url(#s4SunGlow)"/>
    <circle cx="555" cy="845" r="112" fill="#FFE8A6" stroke="{INK}" stroke-width="6" opacity="0.92"/>

    <!-- Soft Dusk Clouds -->
    <path d="M 75 470 Q 175 430 285 455 Q 375 430 435 470 Z" fill="#A65558" opacity="0.55"/>
    <path d="M 650 405 Q 780 365 905 390 Q 995 375 1045 412 Z" fill="#8D4652" opacity="0.5"/>
"##
    );

    // Distant persistent steam wisps
    for (idx, (sx, delay, s)) in horizon_steam.iter().enumerate() {
        let cycle = ((local_frame + delay) % 150.0) / 150.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[855.0, 515.0]);
        let x = sx + (cycle * PI * 2.0 + idx as f64).sin() * 28.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.35, 0.9, 1.45]) * s;
        let op = interpolate(cycle, &[0.0, 0.25, 0.8, 1.0], &[0.0, 0.45, 0.3, 0.0]);
        let _ = write!(
            out,
            r##"    <g transform="translate({x:.2},{y:.2}) scale({sc:.4})" opacity="{op:.3}">
      <circle cx="-18" cy="10" r="36" fill="#F2D7BD"/>
      <circle cx="18" cy="2" r="42" fill="#FCE6CF"/>
      <circle cx="0" cy="-22" r="34" fill="#FFF2E0"/>
    </g>
"##
        );
    }

    let _ = write!(
        out,
        r##"    <!-- Vast Sea of Mud -->
    <rect x="-20" y="{mud_y:.2}" width="1120" height="1080" fill="url(#s4MudLake)" stroke="{INK}" stroke-width="8"/>
    <ellipse cx="555" cy="925" rx="230" ry="22" fill="#E39D68" opacity="0.34"/>
    <ellipse cx="555" cy="985" rx="165" ry="15" fill="#D98B59" opacity="0.24"/>

    <!-- Tilted Utility Poles + Wire -->
    <g stroke="{INK}" stroke-width="9" stroke-linecap="round">
      <line x1="185" y1="815" x2="152" y2="1045"/>
      <line x1="145" y1="848" x2="218" y2="858"/>
      <line x1="875" y1="830" x2="902" y2="1055"/>
      <line x1="842" y1="862" x2="915" y2="854"/>
    </g>
    <path d="M 185 852 Q 520 960 875 858" fill="none" stroke="{INK}" stroke-width="4" opacity="0.65"/>

    <!-- Submerged Mosque Dome -->
    <g transform="translate(365,{mosque_y:.2})">
      <path d="M -38 45 Q -38 -15 0 -38 Q 38 -15 38 45 Z" fill="#4E7368" stroke="{INK}" stroke-width="7"/>
      <line x1="0" y1="-38" x2="0" y2="-66" stroke="{INK}" stroke-width="6"/>
      <circle cx="0" cy="-70" r="8" fill="{YELLOW}" stroke="{INK}" stroke-width="4"/>
    </g>

    <!-- Half-submerged Terracotta Rooftops -->
    <g transform="translate(175,{r1_y:.2})">
      <path d="M 0 85 L 95 0 L 195 85 Z" fill="#B84B30" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M 95 0 L 195 85 L 145 85 L 95 28 Z" fill="#8C331E"/>
      <path d="M 0 85 L 95 0 L 195 85 Z" fill="none" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <ellipse cx="98" cy="86" rx="115" ry="18" fill="#584C44" stroke="{INK}" stroke-width="6"/>
    </g>

    <g transform="translate(665,{r2_y:.2}) rotate(6)">
      <path d="M 0 92 L 60 12 L 190 12 L 250 92 Z" fill="#C75436" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M 190 12 L 250 92 L 195 92 L 165 12 Z" fill="#91351E"/>
      <path d="M 0 92 L 60 12 L 190 12 L 250 92 Z" fill="none" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <ellipse cx="125" cy="94" rx="145" ry="20" fill="#52463F" stroke="{INK}" stroke-width="6"/>
    </g>

    <!-- Mud Ripple Lines -->
    <g stroke="#7A6C61" stroke-width="6" stroke-linecap="round" fill="none" opacity="0.65">
      <path d="M {w1:.2} 1215 Q 250 1198 410 1215"/>
      <path d="M {w2:.2} 1255 Q 760 1240 940 1255"/>
      <path d="M {w3:.2} 1045 Q 485 1032 625 1045"/>
    </g>

    <!-- Foreground Earthen Embankment (Tanggul Penahan) -->
    <path d="M -30 1355 Q 270 1280 540 1395 Q 810 1485 1110 1410 L 1110 1940 L -30 1940 Z" fill="url(#s4Tanggul)" stroke="{INK}" stroke-width="10"/>
    <path d="M -20 1362 Q 270 1288 540 1402 Q 810 1492 1100 1418" fill="none" stroke="#9C7A5B" stroke-width="12" stroke-linecap="round"/>
    <ellipse cx="95" cy="1440" rx="34" ry="18" fill="#4A3A30" stroke="{INK}" stroke-width="6"/>
    <ellipse cx="420" cy="1455" rx="28" ry="14" fill="#4A3A30" stroke="{INK}" stroke-width="6"/>
    <ellipse cx="890" cy="1510" rx="42" ry="20" fill="#3F3128" stroke="{INK}" stroke-width="6"/>

    <!-- Lone Villager on Tanggul -->
    <g transform="translate(220,1280)">
      <ellipse cx="0" cy="76" rx="44" ry="13" fill="#211712" opacity="0.6"/>
      <rect x="-20" y="25" width="16" height="48" rx="6" fill="#2A2422" stroke="{INK}" stroke-width="6"/>
      <rect x="4" y="25" width="16" height="48" rx="6" fill="#2A2422" stroke="{INK}" stroke-width="6"/>
      <path d="M -34 -42 Q 0 -54 34 -42 L 38 34 Q 0 42 -38 34 Z" fill="#3F4F5E" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
      <path d="M 22 -42 L 34 -40 L 36 28" fill="none" stroke="#F5B867" stroke-width="6" stroke-linecap="round"/>
      <path d="M 14 -40 Q 56 {sf1:.2} 84 {sf2:.2} Q 54 {sf3:.2} 12 -24 Z" fill="#C94E38" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
      <circle cx="0" cy="-72" r="28" fill="#3B2B22" stroke="{INK}" stroke-width="8"/>
      <path d="M -26 -82 Q 0 -92 26 -82 L 24 -102 Q 0 -108 -24 -102 Z" fill="#1E1A18" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
    </g>
"##,
        mud_y = 860.0 - mud_rise * 0.4,
        mosque_y = 875.0 + mud_rise * 0.35,
        r1_y = 1025.0 + mud_rise * 0.6,
        r2_y = 1060.0 + mud_rise * 0.7,
        w1 = 90.0 + ripple_shift,
        w2 = 580.0 - ripple_shift,
        w3 = 340.0 + ripple_shift * 0.7,
        sf1 = -46.0 + scarf_flutter,
        sf2 = -26.0 + scarf_flutter * 1.4,
        sf3 = -16.0 + scarf_flutter,
    );

    // Floating warm dusk dust motes
    for (idx, (mx, my, speed)) in motes.iter().enumerate() {
        let x = (mx + local_frame * speed) % 1080.0;
        let y = my + (local_frame * 0.05 + idx as f64).sin() * 18.0;
        let op = 0.45 + (local_frame * 0.08 + idx as f64).sin() * 0.25;
        let _ = write!(
            out,
            r##"    <circle cx="{x:.2}" cy="{y:.2}" r="5" fill="#FFE6A8" opacity="{op:.3}"/>
"##
        );
    }

    out.push_str("  </g>\n");

    // Stat Callout 1: 16 DESA
    if (18.0..400.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[360.0, 400.0], &[1.0, 0.0]);
        let _ = write!(
            out,
            r##"  <g transform="translate(58,295) scale({desa_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round">16 DESA</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">16 DESA</text>
    <rect x="0" y="20" width="352" height="52" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="176" y="56" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="29" letter-spacing="1.5">TERENDAM LUMPUR</text>
  </g>
"##
        );
    }

    // Stat Callout 2: ~20 TAHUN
    if (405.0..610.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[575.0, 610.0], &[1.0, 0.0]);
        let _ = write!(
            out,
            r##"  <g transform="translate(1022,305) scale({years_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="end" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="96" stroke="{INK}" stroke-width="15" stroke-linejoin="round">~20 TAHUN</text>
    <text x="0" y="0" text-anchor="end" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="96" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">~20 TAHUN</text>
    <rect x="-395" y="20" width="395" height="52" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="-198" y="55" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.4">MASIH TERUS MENGALIR</text>
  </g>
"##
        );
    }

    // Closing Documentary Title Card
    if local_frame >= 595.0 {
        let _ = write!(
            out,
            r##"  <g transform="translate(540,262)" opacity="{closing_opacity:.3}">
    <text x="0" y="8" text-anchor="middle" fill="{INK}" opacity="0.65" font-family="{FONT_FAMILY}" font-weight="900" font-size="54" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round">LUMPUR LAPINDO</text>
    <text x="0" y="0" text-anchor="middle" fill="#FFF8E8" font-family="{FONT_FAMILY}" font-weight="900" font-size="54" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round" paint-order="stroke fill">LUMPUR LAPINDO</text>
    <rect x="-335" y="24" width="670" height="54" rx="16" fill="{INK}" opacity="0.82" stroke="{YELLOW}" stroke-width="4"/>
    <text x="0" y="61" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="800" font-size="27" letter-spacing="2">PORONG, SIDOARJO • 2006 – SEKARANG</text>
  </g>
"##
        );
    }

    out.push_str("</g>");
    out
}
