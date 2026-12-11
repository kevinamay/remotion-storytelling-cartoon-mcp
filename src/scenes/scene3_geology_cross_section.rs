use crate::anim::{interpolate, spring};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 3: Subsurface Geological Cutaway (2.800 m, GAS/H₂O chamber, pressurized blowout)
pub fn render_svg(local_frame: f64, fps: f64) -> String {
    let depth_pop = spring((local_frame - 75.0).max(0.0), fps, 12.0, 190.0, 1.0);
    let chamber_pulse = 1.0 + (local_frame * 0.28).sin() * 0.045;
    let surge_progress = interpolate(local_frame, &[240.0, 395.0], &[0.0, 1.0]);
    let blowout_progress = interpolate(local_frame, &[375.0, 470.0], &[0.0, 1.0]);

    let shake_amp = if local_frame < 245.0 {
        0.0
    } else {
        interpolate(local_frame, &[245.0, 380.0, 527.0], &[2.0, 13.0, 9.0])
    };
    let shake_x = (local_frame * 2.9).sin() * shake_amp;
    let shake_y = (local_frame * 3.1).cos() * shake_amp * 0.7;

    let mut out = String::with_capacity(11_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s3Sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#3B5B78"/>
      <stop offset="100%" stop-color="#8DB2C7"/>
    </linearGradient>
    <linearGradient id="s3Clay" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#9E744B"/>
      <stop offset="100%" stop-color="#7C5636"/>
    </linearGradient>
    <linearGradient id="s3Rock" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#656B73"/>
      <stop offset="100%" stop-color="#464A52"/>
    </linearGradient>
    <linearGradient id="s3DeepRock" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#38343B"/>
      <stop offset="100%" stop-color="#211C21"/>
    </linearGradient>
    <radialGradient id="s3Chamber" cx="50%" cy="48%" r="54%">
      <stop offset="0%" stop-color="#9A8571"/>
      <stop offset="52%" stop-color="#5E4D42"/>
      <stop offset="100%" stop-color="#352B25"/>
    </radialGradient>
    <radialGradient id="s3PressureGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FF9A2E" stop-opacity="0.6"/>
      <stop offset="100%" stop-color="#FF521B" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#261F1C"/>

  <g transform="translate(540,960) scale(1.04) translate({tx:.2},{ty:.2})">
    <rect x="0" y="0" width="1080" height="455" fill="url(#s3Sky)"/>
    <rect x="0" y="425" width="1080" height="42" fill="#5D9E43" stroke="{INK}" stroke-width="8"/>

    <!-- Miniature Drilling Derrick -->
    <g transform="translate(270,215)">
      <path d="M 28 215 L 62 20 L 82 20 L 116 215 Z" fill="#D9533B" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
      <path d="M 52 70 L 92 70 M 44 120 L 100 120 M 36 170 L 108 170 M 52 70 L 100 120 M 92 70 L 44 120 M 44 120 L 108 170 M 100 120 L 36 170" stroke="{INK}" stroke-width="6"/>
      <rect x="14" y="195" width="116" height="22" rx="4" fill="#4A4E54" stroke="{INK}" stroke-width="6"/>
    </g>

    <!-- Village Houses for Surface Scale -->
    <g transform="translate(765,342)">
      <rect x="12" y="34" width="76" height="52" fill="#F2E4CA" stroke="{INK}" stroke-width="6"/>
      <path d="M 0 38 L 50 0 L 100 38 Z" fill="#D45735" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
      <rect x="118" y="42" width="68" height="44" fill="#EFE0C2" stroke="{INK}" stroke-width="6"/>
      <path d="M 108 45 L 152 10 L 196 45 Z" fill="#C94B2B" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
    </g>
"##,
        tx = -540.0 + shake_x,
        ty = -960.0 + shake_y,
    );

    if blowout_progress > 0.0 {
        let _ = write!(
            out,
            r##"    <g transform="translate(540,430)">
      <g opacity="{bop:.3}" transform="translate(0,{bsy:.2}) scale({bss:.4})">
        <circle cx="-55" cy="12" r="68" fill="#EFECE7" stroke="{INK}" stroke-width="7"/>
        <circle cx="55" cy="0" r="72" fill="#F8F6F2" stroke="{INK}" stroke-width="7"/>
        <circle cx="0" cy="-58" r="64" fill="#FFFFFF" stroke="{INK}" stroke-width="7"/>
      </g>
      <path d="M -62 5 Q -32 {j1:.2} -50 {j2:.2} Q 0 {j3:.2} 52 {j2:.2} Q 34 {j1:.2} 62 5 Z" fill="#5A4C43" stroke="{INK}" stroke-width="9" stroke-linejoin="round"/>
    </g>
"##,
            bop = blowout_progress * 0.9,
            bsy = -215.0 * blowout_progress,
            bss = 0.5 + blowout_progress * 0.7,
            j1 = -145.0 * blowout_progress,
            j2 = -265.0 * blowout_progress,
            j3 = -320.0 * blowout_progress,
        );
    }

    let _ = write!(
        out,
        r##"    <!-- Geological Strata -->
    <path d="M -10 465 L 1090 465 L 1090 735 Q 760 765 540 735 Q 260 705 -10 740 Z" fill="url(#s3Clay)" stroke="{INK}" stroke-width="9"/>
    <ellipse cx="170" cy="590" rx="22" ry="12" fill="#6B4A2D" stroke="{INK}" stroke-width="5"/>
    <ellipse cx="890" cy="615" rx="28" ry="14" fill="#6B4A2D" stroke="{INK}" stroke-width="5"/>
    <ellipse cx="770" cy="540" rx="16" ry="9" fill="#B58A5E" stroke="{INK}" stroke-width="4"/>

    <path d="M -10 735 Q 260 705 540 735 Q 760 765 1090 735 L 1090 1075 Q 780 1040 540 1075 Q 240 1110 -10 1065 Z" fill="url(#s3Rock)" stroke="{INK}" stroke-width="9"/>
    <path d="M 60 855 L 350 825 M 715 865 L 1020 825 M 110 980 L 395 960 M 700 995 L 990 955" stroke="#32353B" stroke-width="7" stroke-linecap="round"/>

    <rect x="-10" y="1065" width="1100" height="870" fill="url(#s3DeepRock)"/>
    <path d="M -10 1065 Q 240 1110 540 1075 Q 780 1040 1090 1075" fill="none" stroke="{INK}" stroke-width="9"/>

    <!-- Deep Pressurized Ancient Mud Chamber -->
    <g transform="translate(540,1280) scale({chamber_pulse:.4})">
      <ellipse cx="0" cy="0" rx="440" ry="195" fill="url(#s3PressureGlow)"/>
      <path d="M -395 -20 Q -320 -145 -80 -130 Q 190 -155 375 -45 Q 430 65 320 145 Q 40 190 -295 140 Q -435 85 -395 -20 Z" fill="url(#s3Chamber)" stroke="{INK}" stroke-width="12" stroke-linejoin="round"/>
      <path d="M -290 10 Q -120 -55 75 -15 Q 220 20 305 -10" fill="none" stroke="#B29D87" stroke-width="9" stroke-linecap="round" opacity="0.7"/>
      <path d="M -240 75 Q 0 115 245 65" fill="none" stroke="#8A7460" stroke-width="8" stroke-linecap="round" opacity="0.7"/>

      <g transform="translate(-215,{gas_y:.2})">
        <circle cx="0" cy="0" r="54" fill="{YELLOW}" stroke="{INK}" stroke-width="7"/>
        <text x="0" y="12" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="34">GAS</text>
      </g>
      <g transform="translate(225,{h2o_y:.2})">
        <circle cx="0" cy="0" r="50" fill="#FF7B29" stroke="{INK}" stroke-width="7"/>
        <text x="0" y="11" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="28">H₂O</text>
      </g>
    </g>

    <!-- Central Drill Shaft -->
    <rect x="512" y="435" width="56" height="715" fill="#2B2624" stroke="{INK}" stroke-width="8"/>
    <line x1="512" y1="435" x2="512" y2="900" stroke="#9AA4AD" stroke-width="7"/>
    <line x1="568" y1="435" x2="568" y2="900" stroke="#9AA4AD" stroke-width="7"/>
"##,
        gas_y = -15.0 + (local_frame * 0.2).sin() * 8.0,
        h2o_y = 10.0 + (local_frame * 0.22).cos() * 8.0,
    );

    if surge_progress > 0.0 {
        let top_y = 1175.0 - 745.0 * surge_progress;
        let core_h = 745.0 * surge_progress;
        let _ = write!(
            out,
            r##"    <g>
      <path d="M 495 1175 L 585 1175 L 575 {top_y:.2} L 505 {top_y:.2} Z" fill="#756254" stroke="{INK}" stroke-width="7"/>
      <rect x="528" y="{top_y:.2}" width="24" height="{core_h:.2}" fill="{YELLOW}" opacity="0.72"/>
"##
        );
        for i in 0..7 {
            let cycle = ((local_frame * 2.4 + (i as f64) * 15.0) % 100.0) / 100.0;
            let y = 1150.0 - cycle * 710.0 * surge_progress;
            let x = 540.0 + (cycle * 14.0 + i as f64).sin() * 16.0;
            let r = if i % 2 == 0 { 15.0 } else { 11.0 };
            let fill = if i % 2 == 0 { YELLOW } else { "#C9B6A2" };
            let _ = write!(
                out,
                r##"      <circle cx="{x:.2}" cy="{y:.2}" r="{r:.1}" fill="{fill}" stroke="{INK}" stroke-width="5"/>
"##
            );
        }
        if surge_progress > 0.35 {
            let _ = write!(
                out,
                r##"      <g stroke="{YELLOW}" stroke-width="6" stroke-linecap="round" fill="none">
        <path d="M 510 920 L 425 890 L 385 910"/>
        <path d="M 570 845 L 660 815 L 695 835"/>
        <path d="M 510 680 L 440 650"/>
      </g>
"##
            );
        }
        out.push_str("    </g>\n");
    }

    let _ = write!(
        out,
        r##"    <!-- Right-side Strata Labels -->
    <g transform="translate(650,560)">
      <rect x="0" y="0" width="350" height="54" rx="14" fill="{INK}" opacity="0.88" stroke="#E5C08D" stroke-width="4"/>
      <text x="175" y="37" text-anchor="middle" fill="#FCE8C7" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">TANAH LEMPUNG</text>
    </g>
    <g transform="translate(650,885)">
      <rect x="0" y="0" width="350" height="54" rx="14" fill="{INK}" opacity="0.88" stroke="#A8B5C2" stroke-width="4"/>
      <text x="175" y="37" text-anchor="middle" fill="#E6EEF5" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">BATUAN SEDIMEN</text>
    </g>

    <!-- Left Depth Ruler -->
    <g opacity="{depth_pop:.3}">
      <line x1="92" y1="465" x2="92" y2="1240" stroke="{YELLOW}" stroke-width="8" stroke-dasharray="18 14"/>
      <line x1="64" y1="465" x2="120" y2="465" stroke="{YELLOW}" stroke-width="8"/>
      <line x1="64" y1="1240" x2="120" y2="1240" stroke="{YELLOW}" stroke-width="8"/>
    </g>
  </g>

  <!-- Top Header Badge -->
  <g transform="translate(540,104)">
    <rect x="-345" y="-22" width="690" height="66" rx="20" fill="#000000" opacity="0.45"/>
    <rect x="-345" y="-32" width="690" height="66" rx="20" fill="{INK}" stroke="{YELLOW}" stroke-width="6"/>
    <text x="0" y="12" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="31" letter-spacing="1.4">PENAMPANG BAWAH TANAH PORONG</text>
  </g>
"##
    );

    if local_frame >= 75.0 {
        let _ = write!(
            out,
            r##"  <!-- Big Bold Yellow Depth Callout: 2.800 m -->
  <g transform="translate(122,800) scale({depth_pop:.4})">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.8" font-family="{FONT_FAMILY}" font-weight="900" font-size="82" stroke="{INK}" stroke-width="14" stroke-linejoin="round">2.800 m</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="82" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">2.800 m</text>
    <rect x="0" y="16" width="194" height="44" rx="12" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="97" y="47" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24">KEDALAMAN</text>
  </g>
"##
        );
    }

    out.push_str("</g>");
    out
}
