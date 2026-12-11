use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 3: Detailed Subsurface Geological Diorama + Male Rig-Worker Mochi Cat (Hard Hat) + 2.800 m Blowout
pub fn render_svg(local_frame: f64, fps: f64) -> String {
    let depth_pop = spring((local_frame - 75.0).max(0.0), fps, 12.0, 190.0, 1.0);
    let chamber_pulse = 1.0 + (local_frame * 0.28).sin() * 0.048;
    let surge_progress = interpolate(local_frame, &[240.0, 395.0], &[0.0, 1.0]);
    let blowout_progress = interpolate(local_frame, &[375.0, 470.0], &[0.0, 1.0]);

    // Smooth vertical camera pan slightly downward into the deep chamber, then shake on surge!
    let cam_y = interpolate(local_frame, &[0.0, 180.0, 380.0, 527.0], &[28.0, -18.0, -8.0, 16.0]);
    let shake_amp = if local_frame < 245.0 {
        0.0
    } else {
        interpolate(local_frame, &[245.0, 380.0, 527.0], &[2.5, 13.5, 9.5])
    };
    let shake_x = (local_frame * 2.9).sin() * shake_amp;
    let shake_y = (local_frame * 3.1).cos() * shake_amp * 0.7;

    // Male Mochi Cat Rig Worker wearing yellow safety helmet on the surface beside the derrick!
    let worker_cat = render_cat(&CatSpec {
        x: 185.0,
        y: 396.0,
        scale: 0.66,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if local_frame > 240.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::HardHat,
        frame: local_frame,
        phase: 3.0,
        walking: false,
        rim_light: Some("#B8DEFF"),
    });

    // Blinking red warning beacon atop drilling derrick
    let beacon_op = 0.35 + 0.65 * ((local_frame * 0.32).sin().abs());

    let mut out = String::with_capacity(14_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s3SkyRich" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#1E3552"/>
      <stop offset="55%" stop-color="#4A7499"/>
      <stop offset="100%" stop-color="#9CC0D4"/>
    </linearGradient>
    <linearGradient id="s3Clay" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#A87C4F"/>
      <stop offset="55%" stop-color="#8A613D"/>
      <stop offset="100%" stop-color="#6E4B2E"/>
    </linearGradient>
    <linearGradient id="s3Rock" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#6B737E"/>
      <stop offset="55%" stop-color="#4F5560"/>
      <stop offset="100%" stop-color="#393D47"/>
    </linearGradient>
    <linearGradient id="s3DeepRock" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#322C36"/>
      <stop offset="50%" stop-color="#221C24"/>
      <stop offset="100%" stop-color="#151018"/>
    </linearGradient>
    <radialGradient id="s3Chamber" cx="50%" cy="48%" r="54%">
      <stop offset="0%" stop-color="#A88E77"/>
      <stop offset="48%" stop-color="#645145"/>
      <stop offset="85%" stop-color="#3A2E28"/>
      <stop offset="100%" stop-color="#231B18"/>
    </radialGradient>
    <radialGradient id="s3PressureGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FF9A2E" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="#FF521B" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#FF521B" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#151018"/>

  <g transform="translate(540,960) scale(1.06) translate({tx:.2},{ty:.2})">
    <!-- Atmospheric Surface Sky -->
    <rect x="-60" y="-80" width="1200" height="535" fill="url(#s3SkyRich)"/>
    <!-- Subtle distant haze hills -->
    <path d="M -60 430 Q 220 335 540 395 Q 840 335 1140 420 L 1140 465 L -60 465 Z" fill="#547D8A" opacity="0.55"/>

    <!-- Grass Surface Crust + Textured Tuft Lip -->
    <rect x="-60" y="425" width="1200" height="44" fill="#589E41" stroke="{INK}" stroke-width="7.5"/>
    <path d="M -60 432 Q 240 420 540 432 Q 840 442 1140 428" fill="none" stroke="#8BD660" stroke-width="6"/>

    <!-- Drilling Rig / Derrick (Banjar Panji-1) -->
    <g transform="translate(275,212)">
      <path d="M 28 215 L 62 20 L 82 20 L 116 215 Z" fill="#DE543A" stroke="{INK}" stroke-width="6.5" stroke-linejoin="round"/>
      <path d="M 52 70 L 92 70 M 44 120 L 100 120 M 36 170 L 108 170 M 52 70 L 100 120 M 92 70 L 44 120 M 44 120 L 108 170 M 100 120 L 36 170" stroke="{INK}" stroke-width="5.5"/>
      <rect x="14" y="195" width="116" height="22" rx="4" fill="#4A4E54" stroke="{INK}" stroke-width="6"/>
      <!-- Blinking red warning beacon -->
      <circle cx="72" cy="14" r="18" fill="#FF3B30" opacity="{b_glow:.2}"/>
      <circle cx="72" cy="14" r="8" fill="#FF645C" stroke="{INK}" stroke-width="3.5"/>
    </g>

    <!-- Male Mochi Cat Rig Worker (with Yellow Hard Hat!) -->
    {worker_cat}

    <!-- Village Houses on Surface Right -->
    <g transform="translate(765,342)">
      <rect x="12" y="34" width="76" height="52" fill="#F2E4CA" stroke="{INK}" stroke-width="5.5"/>
      <path d="M 0 38 L 50 0 L 100 38 Z" fill="#D45735" stroke="{INK}" stroke-width="5.5" stroke-linejoin="round"/>
      <rect x="118" y="42" width="68" height="44" fill="#EFE0C2" stroke="{INK}" stroke-width="5.5"/>
      <path d="M 108 45 L 152 10 L 196 45 Z" fill="#C94B2B" stroke="{INK}" stroke-width="5.5" stroke-linejoin="round"/>
    </g>
"##,
        tx = -540.0 + shake_x,
        ty = -960.0 + cam_y + shake_y,
        b_glow = beacon_op * 0.55,
    );

    // Surface Eruption Plume when blowout hits surface
    if blowout_progress > 0.0 {
        let _ = write!(
            out,
            r##"    <g transform="translate(540,430)">
      <g opacity="{bop:.3}" transform="translate(0,{bsy:.2}) scale({bss:.4})">
        <circle cx="-58" cy="14" r="70" fill="#E8E4DE" stroke="{INK}" stroke-width="6.5"/>
        <circle cx="58" cy="0" r="74" fill="#F5F2EC" stroke="{INK}" stroke-width="6.5"/>
        <circle cx="0" cy="-58" r="66" fill="#FFFFFF" stroke="{INK}" stroke-width="6.5"/>
      </g>
      <path d="M -64 5 Q -32 {j1:.2} -52 {j2:.2} Q 0 {j3:.2} 54 {j2:.2} Q 34 {j1:.2} 64 5 Z" fill="#5A4C43" stroke="{INK}" stroke-width="8.5" stroke-linejoin="round"/>
      <path d="M -18 -10 Q -8 {j1:.2} -14 {jh:.2}" fill="none" stroke="#9E8D7E" stroke-width="11" stroke-linecap="round"/>
    </g>
"##,
            bop = blowout_progress * 0.92,
            bsy = -215.0 * blowout_progress,
            bss = 0.5 + blowout_progress * 0.7,
            j1 = -145.0 * blowout_progress,
            j2 = -265.0 * blowout_progress,
            j3 = -320.0 * blowout_progress,
            jh = -230.0 * blowout_progress,
        );
    }

    let _ = write!(
        out,
        r##"    <!-- === DETAILED TEXTURED GEOLOGICAL STRATA === -->
    <!-- Stratum 1: Clay & Soil -->
    <path d="M -60 465 L 1140 465 L 1140 735 Q 760 768 540 735 Q 260 702 -60 742 Z" fill="url(#s3Clay)" stroke="{INK}" stroke-width="8.5"/>
    <!-- Organic clay banding & roots/pebbles -->
    <path d="M -40 545 Q 240 520 495 552 M 595 548 Q 840 525 1120 555" fill="none" stroke="#BA9063" stroke-width="6" opacity="0.45"/>
    <ellipse cx="170" cy="590" rx="24" ry="13" fill="#6B4A2D" stroke="{INK}" stroke-width="5"/>
    <ellipse cx="890" cy="615" rx="30" ry="15" fill="#6B4A2D" stroke="{INK}" stroke-width="5"/>
    <ellipse cx="770" cy="540" rx="17" ry="9" fill="#C49A6E" stroke="{INK}" stroke-width="4"/>
    <ellipse cx="290" cy="665" rx="18" ry="10" fill="#5C3E25" stroke="{INK}" stroke-width="4.5"/>

    <!-- Stratum 2: Sedimentary Shale Rock -->
    <path d="M -60 735 Q 260 702 540 735 Q 760 768 1140 735 L 1140 1075 Q 780 1038 540 1075 Q 240 1112 -60 1065 Z" fill="url(#s3Rock)" stroke="{INK}" stroke-width="8.5"/>
    <!-- Textured rock strata veins -->
    <path d="M 40 830 L 365 802 M 695 840 L 1045 798 M 90 960 L 405 935 M 690 980 L 1010 940" stroke="#2D3038" stroke-width="7" stroke-linecap="round"/>
    <path d="M 55 837 L 350 812 M 705 848 L 1020 808" stroke="#858E9C" stroke-width="4" stroke-linecap="round" opacity="0.45"/>

    <!-- Stratum 3: Deep Bedrock -->
    <rect x="-60" y="1065" width="1200" height="920" fill="url(#s3DeepRock)"/>
    <path d="M -60 1065 Q 240 1112 540 1075 Q 780 1038 1140 1075" fill="none" stroke="{INK}" stroke-width="8.5"/>

    <!-- Deep Pressurized Ancient Mud Chamber -->
    <g transform="translate(540,1280) scale({chamber_pulse:.4})">
      <ellipse cx="0" cy="0" rx="460" ry="205" fill="url(#s3PressureGlow)"/>
      <path d="M -395 -20 Q -320 -145 -80 -130 Q 190 -155 375 -45 Q 430 65 320 145 Q 40 190 -295 140 Q -435 85 -395 -20 Z" fill="url(#s3Chamber)" stroke="{INK}" stroke-width="11" stroke-linejoin="round"/>
      <path d="M -290 10 Q -120 -55 75 -15 Q 220 20 305 -10" fill="none" stroke="#C4AE96" stroke-width="8.5" stroke-linecap="round" opacity="0.72"/>
      <path d="M -240 75 Q 0 115 245 65" fill="none" stroke="#8E7864" stroke-width="8" stroke-linecap="round" opacity="0.72"/>

      <g transform="translate(-215,{gas_y:.2})">
        <circle cx="0" cy="0" r="54" fill="{YELLOW}" stroke="{INK}" stroke-width="7"/>
        <circle cx="-16" cy="-16" r="14" fill="#FFF7C2" opacity="0.55"/>
        <text x="0" y="12" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="34">GAS</text>
      </g>
      <g transform="translate(225,{h2o_y:.2})">
        <circle cx="0" cy="0" r="50" fill="#FF7B29" stroke="{INK}" stroke-width="7"/>
        <circle cx="-15" cy="-15" r="13" fill="#FFD1A8" opacity="0.5"/>
        <text x="0" y="11" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="28">H₂O</text>
      </g>
    </g>

    <!-- Central Drill Shaft -->
    <rect x="512" y="435" width="56" height="715" fill="#2B2624" stroke="{INK}" stroke-width="8"/>
    <line x1="512" y1="435" x2="512" y2="900" stroke="#A6B0BA" stroke-width="7"/>
    <line x1="568" y1="435" x2="568" y2="900" stroke="#A6B0BA" stroke-width="7"/>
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
      <path d="M 495 1175 L 585 1175 L 575 {top_y:.2} L 505 {top_y:.2} Z" fill="#786455" stroke="{INK}" stroke-width="7"/>
      <rect x="528" y="{top_y:.2}" width="24" height="{core_h:.2}" fill="{YELLOW}" opacity="0.76"/>
"##
        );
        for i in 0..7 {
            let cycle = ((local_frame * 2.4 + (i as f64) * 15.0) % 100.0) / 100.0;
            let y = 1150.0 - cycle * 710.0 * surge_progress;
            let x = 540.0 + (cycle * 14.0 + i as f64).sin() * 16.0;
            let r = if i % 2 == 0 { 15.0 } else { 11.0 };
            let fill = if i % 2 == 0 { YELLOW } else { "#D4C2AE" };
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
  <g transform="translate(540,98)">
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
