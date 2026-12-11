use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 2: Dramatic High-Angle 3/4 Boiling Mud Volcano + Male & Female Mochi Cats Watching Behind Barricade
pub fn render_svg(local_frame: f64, fps: f64) -> String {
    let crater_growth = interpolate(
        local_frame,
        &[0.0, 140.0, 320.0, 560.0],
        &[0.74, 0.88, 1.04, 1.15],
    );
    let shake_amp = interpolate(
        local_frame,
        &[0.0, 220.0, 340.0, 585.0],
        &[1.8, 5.0, 9.5, 11.5],
    );
    let shake_x = (local_frame * 1.9).sin() * shake_amp;
    let shake_y = (local_frame * 2.5).cos() * shake_amp * 0.7;

    let pulse = 1.0 + (local_frame * 0.25).sin() * 0.055;
    let swirl_angle = local_frame * 1.45;
    let heat_glow = interpolate(local_frame, &[355.0, 420.0], &[0.15, 0.92]);

    let temp_pop = spring((local_frame - 385.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let vol_pop = spring((local_frame - 485.0).max(0.0), fps, 12.0, 200.0, 1.0);

    let bubbles: [(f64, f64, f64, f64); 5] = [
        (-74.0, -14.0, 0.0, 44.0),
        (78.0, 22.0, 19.0, 48.0),
        (6.0, -34.0, 37.0, 40.0),
        (-28.0, 40.0, 51.0, 36.0),
        (108.0, -24.0, 11.0, 32.0),
    ];

    let steam_puffs: [(f64, f64, f64); 5] = [
        (-135.0, 0.0, 88.0),
        (10.0, 18.0, 108.0),
        (145.0, 36.0, 84.0),
        (-55.0, 54.0, 94.0),
        (78.0, 72.0, 78.0),
    ];

    // Male & Female Mochi Cats standing behind foreground hazard barricade watching the boiling crater
    let cat_emotion = if local_frame > 360.0 {
        CatEmotion::Shocked
    } else {
        CatEmotion::Worried
    };
    let male_cat = render_cat(&CatSpec {
        x: 205.0,
        y: 1320.0,
        scale: 1.02,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: cat_emotion,
        accessory: CatAccessory::PeciAndScarf,
        frame: local_frame,
        phase: 5.0,
        walking: false,
        rim_light: Some("#FFAA5A"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 870.0,
        y: 1335.0,
        scale: 0.96,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: cat_emotion,
        accessory: CatAccessory::Selendang,
        frame: local_frame,
        phase: 23.0,
        walking: false,
        rim_light: Some("#FFBB6E"),
    });

    let mut out = String::with_capacity(14_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s2SkyStorm" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#28222B"/>
      <stop offset="48%" stop-color="#5B4442"/>
      <stop offset="100%" stop-color="#AD7855"/>
    </linearGradient>
    <linearGradient id="s2Valley" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#6B5E52"/>
      <stop offset="55%" stop-color="#4F443B"/>
      <stop offset="100%" stop-color="#2E2621"/>
    </linearGradient>
    <radialGradient id="s2MudPool" cx="50%" cy="46%" r="55%">
      <stop offset="0%" stop-color="#A69382"/>
      <stop offset="42%" stop-color="#685A50"/>
      <stop offset="84%" stop-color="#3E352F"/>
      <stop offset="100%" stop-color="#231D19"/>
    </radialGradient>
    <radialGradient id="s2HeatGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FF7A24" stop-opacity="0.62"/>
      <stop offset="65%" stop-color="#FF551A" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#FF551A" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#28222B"/>

  <g transform="translate(540,960) scale(1.05) translate({tx:.2},{ty:.2})">
    <!-- Tense Smoky Amber Sky -->
    <rect x="-60" y="-60" width="1200" height="680" fill="url(#s2SkyStorm)"/>

    <!-- Distant Silhouetted Village & Palms Along Horizon -->
    <path d="M -60 560 Q 240 495 540 535 Q 840 495 1140 555 L 1140 660 L -60 660 Z" fill="#3D312C" stroke="{INK}" stroke-width="6"/>
    <!-- Flooded Muddy Valley Floor -->
    <rect x="-60" y="565" width="1200" height="1420" fill="url(#s2Valley)"/>

    <!-- Expanding Concentric Flooded Mud Waves Across Valley -->
    <g fill="none" stroke="#7E6E61" stroke-width="7" opacity="0.45">
      <ellipse cx="540" cy="960" rx="520" ry="270"/>
      <ellipse cx="540" cy="960" rx="640" ry="340"/>
    </g>

    <!-- Half-submerged leaning wooden fence & distant rooftop edge -->
    <g transform="translate(70,630)" opacity="0.85">
      <path d="M 0 65 L 65 8 L 135 65 Z" fill="#8C3D28" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
      <ellipse cx="68" cy="68" rx="84" ry="14" fill="#4A3F37" stroke="{INK}" stroke-width="5"/>
    </g>
    <g transform="translate(865,645)" opacity="0.85">
      <path d="M 0 62 L 62 12 L 130 62 Z" fill="#9E462E" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
      <ellipse cx="65" cy="64" rx="82" ry="14" fill="#4A3F37" stroke="{INK}" stroke-width="5"/>
    </g>

    <!-- Towering Volumetric Hot Steam Billowing Behind & Above Crater -->
    <ellipse cx="540" cy="860" rx="460" ry="280" fill="url(#s2HeatGlow)" opacity="{heat_glow:.3}"/>
"##,
        tx = -540.0 + shake_x,
        ty = -960.0 + shake_y,
    );

    // Rising steam clouds
    for (idx, (sx, delay, size)) in steam_puffs.iter().enumerate() {
        let cycle = ((local_frame + delay) % 88.0) / 88.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[845.0, 210.0]);
        let x = 540.0 + sx + (cycle * PI * 2.0 + idx as f64).sin() * 44.0;
        let sc = interpolate(cycle, &[0.0, 0.3, 1.0], &[0.48, 1.1, 1.68]);
        let op = interpolate(cycle, &[0.0, 0.18, 0.72, 1.0], &[0.0, 0.76, 0.48, 0.0]);
        let _ = write!(
            out,
            r##"    <g transform="translate({x:.2},{y:.2}) scale({sc:.4})" opacity="{op:.3}">
      <circle cx="-28" cy="14" r="{r1:.1}" fill="#DFD7CE" stroke="{INK}" stroke-width="5.5"/>
      <circle cx="26" cy="4" r="{r2:.1}" fill="#F2EBE3" stroke="{INK}" stroke-width="5.5"/>
      <circle cx="0" cy="-26" r="{r3:.1}" fill="#FFF9F2" stroke="{INK}" stroke-width="5.5"/>
    </g>
"##,
            r1 = size * 0.55,
            r2 = size * 0.62,
            r3 = size * 0.52,
        );
    }

    // Main High-Angle 3/4 Raised Mud Volcano Cone + Boiling Crater
    let _ = write!(
        out,
        r##"    <g transform="translate(540,945) scale({crater_growth:.4})">
      <!-- Raised volcanic mud mound slopes -->
      <path d="M -420 120 Q -365 -60 -295 -125 Q 0 -220 295 -125 Q 365 -60 420 120 Q 0 275 -420 120 Z"
        fill="#6D5E52" stroke="{INK}" stroke-width="10" stroke-linejoin="round"/>
      <!-- Warm sunlit/heat-lit crater lip highlight -->
      <ellipse cx="0" cy="-28" rx="315" ry="188" fill="#4A3E36" stroke="{INK}" stroke-width="9"/>
      <ellipse cx="0" cy="-18" rx="284" ry="164" fill="url(#s2MudPool)" stroke="{INK}" stroke-width="8"/>
      <ellipse cx="0" cy="-18" rx="282" ry="162" fill="url(#s2HeatGlow)" opacity="{heat_glow:.3}"/>

      <!-- Churning concentric mud rings -->
      <g transform="translate(0,-18) scale({pulse:.4})">
        <ellipse cx="0" cy="0" rx="215" ry="118" fill="none" stroke="#9B8978" stroke-width="8" stroke-dasharray="95 52" transform="rotate({r1:.2})"/>
        <ellipse cx="0" cy="0" rx="145" ry="78" fill="none" stroke="#B6A391" stroke-width="8.5" stroke-dasharray="68 38" transform="rotate({r2:.2})"/>
        <!-- Surging boiling mud dome -->
        <ellipse cx="0" cy="-4" rx="{drx:.2}" ry="{dry:.2}" fill="#8F7E6F" stroke="{INK}" stroke-width="7.5"/>
        <ellipse cx="-18" cy="-14" rx="26" ry="12" fill="#C9B7A6" opacity="0.72"/>
      </g>
"##,
        r1 = swirl_angle * 0.35,
        r2 = -swirl_angle * 0.65,
        drx = 76.0 + (local_frame * 0.36).sin() * 14.0,
        dry = 46.0 + (local_frame * 0.36).cos() * 10.0,
    );

    // Bursting bubbles inside crater
    for (cx, cy, phase, max_r) in bubbles {
        let t = ((local_frame + phase) % 40.0) / 40.0;
        let r = if t < 0.75 {
            interpolate(t, &[0.0, 0.75], &[8.0, max_r])
        } else {
            interpolate(t, &[0.75, 1.0], &[max_r, max_r * 1.25])
        };
        let op = if t < 0.78 {
            1.0
        } else {
            interpolate(t, &[0.78, 1.0], &[1.0, 0.0])
        };
        let by = cy - 18.0;
        if t < 0.75 {
            let _ = write!(
                out,
                r##"      <g opacity="{op:.3}">
        <circle cx="{cx:.1}" cy="{by:.1}" r="{r:.2}" fill="#847364" stroke="{INK}" stroke-width="6.5"/>
        <circle cx="{hx:.2}" cy="{hy:.2}" r="{hr:.2}" fill="#D2C2B2"/>
      </g>
"##,
                hx = cx - r * 0.3,
                hy = by - r * 0.3,
                hr = r * 0.24,
            );
        } else {
            let _ = write!(
                out,
                r##"      <circle cx="{cx:.1}" cy="{by:.1}" r="{r:.2}" fill="none" stroke="#C7B6A5" stroke-width="5.5" stroke-dasharray="15 13" opacity="{op:.3}"/>
"##
            );
        }
    }

    out.push_str("    </g>\n");

    // Foreground Dry Earth Bank + Warning Barricade + Male & Female Mochi Cats Watching!
    let _ = write!(
        out,
        r##"    <!-- Foreground Earth Bank -->
    <path d="M -60 1335 Q 260 1265 540 1345 Q 820 1405 1140 1315 L 1140 1980 L -60 1980 Z"
      fill="#382C26" stroke="{INK}" stroke-width="9"/>
    <path d="M -60 1342 Q 260 1272 540 1352 Q 820 1412 1140 1322"
      fill="none" stroke="#7A5E4B" stroke-width="8" stroke-linecap="round"/>

    <!-- Yellow-Black Hazard Barricade in Foreground -->
    <g transform="translate(365,1282) rotate(3)">
      <rect x="0" y="0" width="350" height="32" rx="7" fill="{YELLOW}" stroke="{INK}" stroke-width="6.5"/>
      <path d="M 28 0 L 54 32 M 84 0 L 110 32 M 140 0 L 166 32 M 196 0 L 222 32 M 252 0 L 278 32 M 308 0 L 334 32" stroke="{INK}" stroke-width="11"/>
      <rect x="26" y="32" width="14" height="58" fill="#6E635A" stroke="{INK}" stroke-width="5.5"/>
      <rect x="310" y="32" width="14" height="58" fill="#6E635A" stroke="{INK}" stroke-width="5.5"/>
    </g>

    <!-- Male & Female Mochi Cats Watching in Disbelief -->
    {male_cat}
    {female_cat}
  </g>
"##
    );

    // Big Bold Yellow Callout 1: 100°C
    if local_frame >= 385.0 {
        let _ = write!(
            out,
            r##"  <g transform="translate(1026,280) rotate(-2) scale({temp_pop:.4})">
    <text x="0" y="10" text-anchor="end" fill="{INK}" opacity="0.75" font-family="{FONT_FAMILY}" font-weight="900" font-size="112" stroke="{INK}" stroke-width="16" stroke-linejoin="round">100°C</text>
    <text x="0" y="0" text-anchor="end" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="112" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">100°C</text>
    <rect x="-295" y="18" width="295" height="54" rx="16" fill="#D93B2B" stroke="{INK}" stroke-width="6"/>
    <text x="-148" y="55" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="30" letter-spacing="1">SUHU MENDIDIH</text>
  </g>
"##
        );
    }

    // Big Bold Yellow Callout 2: 100.000 m³
    if local_frame >= 485.0 {
        let _ = write!(
            out,
            r##"  <g transform="translate(54,465) rotate(2) scale({vol_pop:.4})">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.75" font-family="{FONT_FAMILY}" font-weight="900" font-size="88" stroke="{INK}" stroke-width="15" stroke-linejoin="round">100.000 m³</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="88" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">100.000 m³</text>
    <rect x="0" y="18" width="248" height="52" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="124" y="54" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="30" letter-spacing="1.2">SETIAP HARI</text>
  </g>
"##
        );
    }

    out.push_str("</g>");
    out
}
