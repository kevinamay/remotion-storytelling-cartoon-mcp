use crate::anim::{interpolate, spring};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 2: Top-Down Angled Boiling Mud Crater + 100°C & 100.000 m³ Callouts (local frames 0..585)
pub fn render_svg(local_frame: f64, fps: f64) -> String {
    let crater_growth = interpolate(
        local_frame,
        &[0.0, 140.0, 320.0, 560.0],
        &[0.58, 0.78, 1.02, 1.18],
    );
    let shake_amp = interpolate(
        local_frame,
        &[0.0, 220.0, 340.0, 585.0],
        &[1.5, 4.5, 9.0, 11.0],
    );
    let shake_x = (local_frame * 1.9).sin() * shake_amp;
    let shake_y = (local_frame * 2.5).cos() * shake_amp * 0.7;

    let swirl_angle = local_frame * 1.4;
    let pulse = 1.0 + (local_frame * 0.24).sin() * 0.05;

    let temp_pop = spring((local_frame - 385.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let vol_pop = spring((local_frame - 485.0).max(0.0), fps, 12.0, 200.0, 1.0);

    let bubbles: [(f64, f64, f64, f64); 5] = [
        (-68.0, -16.0, 0.0, 46.0),
        (74.0, 24.0, 19.0, 52.0),
        (8.0, -42.0, 37.0, 42.0),
        (-22.0, 48.0, 51.0, 38.0),
        (95.0, -34.0, 11.0, 34.0),
    ];

    let steam_puffs: [(f64, f64, f64); 4] = [
        (-120.0, 0.0, 84.0),
        (15.0, 22.0, 102.0),
        (135.0, 44.0, 78.0),
        (-45.0, 66.0, 92.0),
    ];

    let mut out = String::with_capacity(10_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <radialGradient id="s2Ground" cx="50%" cy="49%" r="68%">
      <stop offset="0%" stop-color="#4A4038"/>
      <stop offset="52%" stop-color="#6D6153"/>
      <stop offset="100%" stop-color="#4B483D"/>
    </radialGradient>
    <radialGradient id="s2MudPool" cx="50%" cy="46%" r="55%">
      <stop offset="0%" stop-color="#9C8B7D"/>
      <stop offset="45%" stop-color="#65584E"/>
      <stop offset="85%" stop-color="#3D342E"/>
      <stop offset="100%" stop-color="#26201C"/>
    </radialGradient>
    <radialGradient id="s2HeatGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FF7A2F" stop-opacity="0.42"/>
      <stop offset="100%" stop-color="#FF7A2F" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#635A4F"/>

  <g transform="translate(540,960) scale(1.06) translate({tx:.2},{ty:.2})">
    <rect x="0" y="0" width="1080" height="1920" fill="url(#s2Ground)"/>

    <!-- Remaining flooded green rice patches at corners -->
    <path d="M -20 -20 L 340 -20 Q 250 220 120 340 L -20 420 Z" fill="#567C3E" stroke="{INK}" stroke-width="8"/>
    <path d="M 1100 1380 L 1100 1940 L 680 1940 Q 810 1650 960 1520 Z" fill="#4E7037" stroke="{INK}" stroke-width="8"/>

    <!-- Mud overflow puddles -->
    <path d="M 110 640 Q 280 510 540 535 Q 845 505 970 725 Q 1035 1015 880 1230 Q 650 1390 365 1350 Q 95 1270 75 960 Z"
      fill="#564A41" stroke="{INK}" stroke-width="9"
      transform="translate(540,940) scale({ov:.4}) translate(-540,-940)"/>

    <!-- Radiating stress cracks -->
    <g stroke="{INK}" stroke-width="9" stroke-linecap="round" fill="none">
      <path d="M 190 790 L 65 735 L 15 770"/>
      <path d="M 885 755 L 995 690 L 1055 725"/>
      <path d="M 225 1170 L 125 1290 L 70 1315"/>
      <path d="M 840 1215 L 945 1335"/>
    </g>

    <!-- Warning barrier prop -->
    <g transform="translate(115,360)">
      <rect x="0" y="18" width="135" height="28" rx="6" fill="{YELLOW}" stroke="{INK}" stroke-width="7"/>
      <path d="M 20 18 L 42 46 M 62 18 L 84 46 M 104 18 L 126 46" stroke="{INK}" stroke-width="9"/>
      <rect x="16" y="46" width="12" height="42" fill="#7D7268" stroke="{INK}" stroke-width="6"/>
      <rect x="106" y="46" width="12" height="42" fill="#7D7268" stroke="{INK}" stroke-width="6"/>
    </g>

    <!-- Main Boiling Mud Crater -->
    <g transform="translate(540,930) scale({crater_growth:.4})">
      <ellipse cx="0" cy="18" rx="355" ry="268" fill="#7A6C5F" stroke="{INK}" stroke-width="12"/>
      <ellipse cx="0" cy="6" rx="320" ry="235" fill="#463B34" stroke="{INK}" stroke-width="10"/>
      <ellipse cx="0" cy="16" rx="288" ry="205" fill="url(#s2MudPool)" stroke="{INK}" stroke-width="9"/>
"##,
        tx = -540.0 + shake_x,
        ty = -960.0 + shake_y,
        ov = crater_growth * 0.95,
    );

    if local_frame > 360.0 {
        let hop = interpolate(local_frame, &[360.0, 420.0], &[0.0, 1.0]);
        let _ = write!(
            out,
            r##"      <ellipse cx="0" cy="16" rx="290" ry="205" fill="url(#s2HeatGlow)" opacity="{hop:.3}"/>
"##
        );
    }

    let _ = write!(
        out,
        r##"      <g transform="scale({pulse:.4})">
        <ellipse cx="0" cy="16" rx="222" ry="148" fill="none" stroke="#8E7E70" stroke-width="8" stroke-dasharray="95 55" transform="rotate({r1:.2})"/>
        <ellipse cx="0" cy="16" rx="150" ry="98" fill="none" stroke="#A89888" stroke-width="9" stroke-dasharray="70 40" transform="rotate({r2:.2})"/>
        <ellipse cx="0" cy="12" rx="{drx:.2}" ry="{dry:.2}" fill="#8C7C6E" stroke="{INK}" stroke-width="8"/>
        <ellipse cx="-18" cy="0" rx="24" ry="13" fill="#B8A999" opacity="0.7"/>
      </g>
"##,
        r1 = swirl_angle * 0.4,
        r2 = -swirl_angle * 0.7,
        drx = 74.0 + (local_frame * 0.35).sin() * 14.0,
        dry = 50.0 + (local_frame * 0.35).cos() * 10.0,
    );

    // Bursting bubbles
    for (cx, cy, phase, max_r) in bubbles {
        let t = ((local_frame + phase) % 42.0) / 42.0;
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
        if t < 0.75 {
            let _ = write!(
                out,
                r##"      <g opacity="{op:.3}">
        <circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.2}" fill="#7D6D60" stroke="{INK}" stroke-width="7"/>
        <circle cx="{hx:.2}" cy="{hy:.2}" r="{hr:.2}" fill="#C4B5A5"/>
      </g>
"##,
                hx = cx - r * 0.3,
                hy = cy - r * 0.3,
                hr = r * 0.24,
            );
        } else {
            let _ = write!(
                out,
                r##"      <circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.2}" fill="none" stroke="#B8A99A" stroke-width="6" stroke-dasharray="16 14" opacity="{op:.3}"/>
"##
            );
        }
    }

    out.push_str("    </g>\n");

    // Rising hot steam plumes
    for (idx, (sx, delay, size)) in steam_puffs.iter().enumerate() {
        let cycle = ((local_frame + delay) % 90.0) / 90.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[860.0, 290.0]);
        let x = 540.0 + sx + (cycle * PI * 2.0 + idx as f64).sin() * 42.0;
        let sc = interpolate(cycle, &[0.0, 0.3, 1.0], &[0.45, 1.05, 1.6]);
        let op = interpolate(cycle, &[0.0, 0.2, 0.75, 1.0], &[0.0, 0.72, 0.52, 0.0]);
        let _ = write!(
            out,
            r##"    <g transform="translate({x:.2},{y:.2}) scale({sc:.4})" opacity="{op:.3}">
      <circle cx="-26" cy="12" r="{r1:.1}" fill="#EAE8E4" stroke="{INK}" stroke-width="6"/>
      <circle cx="24" cy="4" r="{r2:.1}" fill="#F7F5F2" stroke="{INK}" stroke-width="6"/>
      <circle cx="0" cy="-24" r="{r3:.1}" fill="#FFFFFF" stroke="{INK}" stroke-width="6"/>
    </g>
"##,
            r1 = size * 0.55,
            r2 = size * 0.62,
            r3 = size * 0.52,
        );
    }

    out.push_str("  </g>\n");

    // Big Bold Yellow Callout 1: 100°C
    if local_frame >= 385.0 {
        let _ = write!(
            out,
            r##"  <g transform="translate(1026,335) rotate(-2) scale({temp_pop:.4})">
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
            r##"  <g transform="translate(54,535) rotate(2) scale({vol_pop:.4})">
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
