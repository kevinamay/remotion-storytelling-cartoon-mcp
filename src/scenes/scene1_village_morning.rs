use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 1: Hand-Painted Porong Morning Village + Animated Mochi Cats on Dirt Path + Soft Volumetric Eruption VFX
pub fn build_scene(frame: f64, fps: f64) -> SceneFrame {
    let crack_progress = interpolate(frame, &[342.0, 392.0], &[0.0, 1.0]);
    let erupt_progress = interpolate(frame, &[402.0, 456.0], &[0.0, 1.0]);

    // Smooth Ken Burns dolly-in + earthquake tremor & subtle handheld tilt on rupture
    let base_zoom = interpolate(frame, &[0.0, 290.0, 360.0, 462.0], &[1.03, 1.09, 1.13, 1.22]);
    let pan_x = interpolate(frame, &[0.0, 300.0, 462.0], &[16.0, -6.0, -32.0]);
    let pan_y = interpolate(frame, &[0.0, 320.0, 462.0], &[10.0, -14.0, -28.0]);
    let shake_intensity = if frame < 300.0 {
        0.0
    } else {
        interpolate(frame, &[300.0, 355.0, 415.0, 462.0], &[2.2, 11.5, 18.0, 11.0])
    };
    let shake_x = (frame * 2.7).sin() * shake_intensity;
    let shake_y = (frame * 3.4).cos() * shake_intensity * 0.7;
    let tilt_deg = if frame < 340.0 {
        0.0
    } else {
        (frame * 1.1).sin() * interpolate(frame, &[340.0, 415.0, 462.0], &[0.0, 1.6, 0.7])
    };

    // Cats hop happily forward along the upper-mid painted dirt footpath (completely above y=1600 caption!)
    let is_shocked = frame >= 342.0;
    let walk_t = interpolate(frame, &[0.0, 338.0], &[0.0, 1.0]);
    let male_x = interpolate(walk_t, &[0.0, 1.0], &[150.0, 265.0]);
    let male_y = interpolate(walk_t, &[0.0, 1.0], &[1470.0, 1345.0]);
    let female_x = interpolate(walk_t, &[0.0, 1.0], &[252.0, 368.0]);
    let female_y = interpolate(walk_t, &[0.0, 1.0], &[1492.0, 1368.0]);

    // Scale perspective slightly smaller as they walk up the footpath into midground
    let persp = interpolate(walk_t, &[0.0, 1.0], &[1.02, 0.88]);

    let shock_pop = spring((frame - 344.0).max(0.0), fps, 10.0, 240.0, 1.0);
    let badge_pop = spring((frame - 14.0).max(0.0), fps, 14.0, 160.0, 1.0);

    let male_cat = render_cat(&CatSpec {
        x: male_x,
        y: male_y,
        scale: 1.04 * persp,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if is_shocked { CatEmotion::Shocked } else { CatEmotion::Peaceful },
        accessory: CatAccessory::CapingAndSarong,
        frame,
        phase: 0.0,
        walking: !is_shocked,
        rim_light: Some("#FFE8A6"),
    });

    let female_cat = render_cat(&CatSpec {
        x: female_x,
        y: female_y,
        scale: 0.94 * persp,
        flip_x: false,
        back_view: false,
        gender: CatGender::Female,
        emotion: if is_shocked { CatEmotion::Shocked } else { CatEmotion::Peaceful },
        accessory: CatAccessory::RibbonAndBasket,
        frame,
        phase: 17.0,
        walking: !is_shocked,
        rim_light: Some("#FFF3C8"),
    });

    // Subtle animated morning sunbeams, floating golden pollen, and distant birds
    let ray_shift = (frame * 0.03).sin() * 24.0;
    let bird_x = (frame * 1.05 + 140.0) % 1300.0 - 120.0;
    let wing = (frame * 0.24).sin() * 7.5;
    let smoke_tint = interpolate(frame, &[382.0, 460.0], &[0.0, 0.26]);

    let pollen: [(f64, f64, f64); 8] = [
        (180.0, 820.0, 0.55),
        (420.0, 660.0, 0.42),
        (740.0, 760.0, 0.50),
        (890.0, 990.0, 0.36),
        (310.0, 1180.0, 0.48),
        (610.0, 1320.0, 0.44),
        (830.0, 1490.0, 0.38),
        (210.0, 1520.0, 0.52),
    ];

    let mut world = String::with_capacity(9_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <linearGradient id="s1Ray" x1="1" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF5C8" stop-opacity="0.24"/>
      <stop offset="100%" stop-color="#FFF5C8" stop-opacity="0"/>
    </linearGradient>
    <radialGradient id="s1SoftSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FAF6EF" stop-opacity="0.88"/>
      <stop offset="55%" stop-color="#DCD4C8" stop-opacity="0.52"/>
      <stop offset="100%" stop-color="#B8AEA0" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s1CrackShadow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#1E1511" stop-opacity="0.95"/>
      <stop offset="65%" stop-color="#4A3A2E" stop-opacity="0.72"/>
      <stop offset="100%" stop-color="#4A3A2E" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s1MudCol" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="#2D231E"/>
      <stop offset="50%" stop-color="#5A4B40"/>
      <stop offset="100%" stop-color="#8A7A6C"/>
    </linearGradient>
  </defs>

  <!-- Sweeping Atmospheric Golden Morning Sunbeams -->
  <g transform="translate({ray_shift:.2},0)">
    <polygon points="1080,140 240,1240 440,1280 1120,340" fill="url(#s1Ray)"/>
    <polygon points="1040,360 520,1360 720,1390 1120,560" fill="url(#s1Ray)"/>
  </g>

  <!-- Distant Silhouetted Birds Gliding Across Sky -->
  <g stroke="#3F586E" stroke-width="3.5" stroke-linecap="round" fill="none" opacity="0.62">
    <path d="M {b1:.1} 455 Q {b1a:.1} {bw1:.1} {b1b:.1} 457 Q {b1c:.1} {bw1:.1} {b1d:.1} 455"/>
    <path d="M {b2:.1} 492 Q {b2a:.1} {bw2:.1} {b2b:.1} 494 Q {b2c:.1} {bw2:.1} {b2d:.1} 492"/>
  </g>

  <!-- Ground Rupture & Volumetric Hot Mud Eruption on the Flooded Rice Paddy (right-middle) -->
"##,
        b1 = bird_x,
        b1a = bird_x + 11.0,
        b1b = bird_x + 22.0,
        b1c = bird_x + 33.0,
        b1d = bird_x + 44.0,
        bw1 = 447.0 + wing,
        b2 = bird_x - 68.0,
        b2a = bird_x - 57.0,
        b2b = bird_x - 46.0,
        b2c = bird_x - 35.0,
        b2d = bird_x - 24.0,
        bw2 = 484.0 - wing * 0.8,
    );

    if crack_progress > 0.0 {
        let _ = write!(
            world,
            r##"  <g transform="translate(745,1415)">
    <ellipse cx="0" cy="12" rx="{rx1:.1}" ry="{ry1:.1}" fill="url(#s1CrackShadow)"/>
    <path d="M 0 0 L {c1x:.1} {c1y:.1} L {c2x:.1} {c2y:.1}" fill="none" stroke="#221712" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" opacity="0.9"/>
    <path d="M 0 0 L {c3x:.1} {c3y:.1} L {c4x:.1} {c4y:.1}" fill="none" stroke="#221712" stroke-width="8" stroke-linecap="round" stroke-linejoin="round" opacity="0.9"/>
    <path d="M -16 8 L {c5x:.1} {c5y:.1}" fill="none" stroke="#221712" stroke-width="7" stroke-linecap="round" opacity="0.85"/>
  </g>
"##,
            rx1 = 210.0 * crack_progress,
            ry1 = 68.0 * crack_progress,
            c1x = -160.0 * crack_progress,
            c1y = 36.0 * crack_progress,
            c2x = -225.0 * crack_progress,
            c2y = 12.0 * crack_progress,
            c3x = 148.0 * crack_progress,
            c3y = -24.0 * crack_progress,
            c4x = 215.0 * crack_progress,
            c4y = 22.0 * crack_progress,
            c5x = -68.0 * crack_progress,
            c5y = 108.0 * crack_progress,
        );
    }

    if erupt_progress > 0.0 {
        let _ = write!(
            world,
            r##"  <g transform="translate(745,1415)">
    <!-- Soft Muddy Churning Crater Mouth Blending Into Rice Paddy Water -->
    <ellipse cx="0" cy="8" rx="{pool_rx:.1}" ry="{pool_ry:.1}" fill="url(#s1CrackShadow)"/>
    <ellipse cx="0" cy="6" rx="{rim_rx:.1}" ry="{rim_ry:.1}" fill="#4A3B30" opacity="0.88"/>
    <ellipse cx="0" cy="4" rx="{core_rx:.1}" ry="{core_ry:.1}" fill="#261C16" opacity="0.92"/>

    <!-- Billowing Volumetric Hot Steam Cloud Rising Dynamically Behind & Around Spray -->
    <g opacity="{sop:.3}" transform="translate(0,{sy:.1}) scale({ss:.3})">
      <circle cx="-110" cy="36" r="165" fill="url(#s1SoftSteam)"/>
      <circle cx="105" cy="10" r="180" fill="url(#s1SoftSteam)"/>
      <circle cx="-14" cy="-95" r="175" fill="url(#s1SoftSteam)"/>
      <circle cx="46" cy="-185" r="150" fill="url(#s1SoftSteam)"/>
      <circle cx="-48" cy="-250" r="130" fill="url(#s1SoftSteam)"/>
    </g>

    <!-- Multi-Strand Fanning Organic Mud Spray Jets (NO solid bullet dome!) -->
    <g fill="none" stroke-linecap="round">
      <!-- Outer wide fanning mud arcs -->
      <path d="M -22 4 Q -68 {a1:.1} -155 {a2:.1}" stroke="#4E3F34" stroke-width="20" opacity="0.86"/>
      <path d="M 22 4 Q 72 {a1:.1} 162 {a2:.1}" stroke="#47392F" stroke-width="22" opacity="0.86"/>
      <!-- Mid upward bursting mud streams -->
      <path d="M -12 4 Q -42 {b1:.1} -82 {b2:.1}" stroke="#5F4E41" stroke-width="26" opacity="0.90"/>
      <path d="M 12 4 Q 44 {b1:.1} 88 {b2:.1}" stroke="#57473B" stroke-width="24" opacity="0.90"/>
      <!-- Tall central geyser core + wet specular spray -->
      <path d="M 0 4 Q -8 {c1:.1} 4 {c2:.1}" stroke="#3E3229" stroke-width="34" opacity="0.92"/>
      <path d="M -4 0 Q -12 {c1:.1} -2 {c3:.1}" stroke="#9C8A78" stroke-width="11" opacity="0.68"/>
      <path d="M 8 0 Q 26 {b1:.1} 48 {b3:.1}" stroke="#B8A692" stroke-width="8" opacity="0.58"/>
    </g>

    <!-- Irregular Flying Mud Clods & Foamy Splash Droplets -->
    <ellipse cx="{d1x:.1}" cy="{d1y:.1}" rx="14" ry="9" fill="#46382E" opacity="0.9"/>
    <ellipse cx="{d2x:.1}" cy="{d2y:.1}" rx="16" ry="10" fill="#3D3027" opacity="0.9"/>
    <circle cx="{d3x:.1}" cy="{d3y:.1}" r="10" fill="#6E5D4F" opacity="0.86"/>
    <circle cx="{d4x:.1}" cy="{d4y:.1}" r="9" fill="#524338" opacity="0.86"/>
    <circle cx="{d5x:.1}" cy="{d5y:.1}" r="7.5" fill="#9E8C79" opacity="0.78"/>
    <circle cx="{d6x:.1}" cy="{d6y:.1}" r="8.5" fill="#59493E" opacity="0.84"/>
    <circle cx="{d7x:.1}" cy="{d7y:.1}" r="6.5" fill="#C9B8A5" opacity="0.72"/>
  </g>
"##,
            pool_rx = 185.0 * erupt_progress,
            pool_ry = 52.0 * erupt_progress,
            rim_rx = 118.0 * erupt_progress,
            rim_ry = 34.0 * erupt_progress,
            core_rx = 68.0 * erupt_progress,
            core_ry = 20.0 * erupt_progress,
            sop = erupt_progress * 0.96,
            sy = -310.0 * erupt_progress,
            ss = 0.68 + erupt_progress * 0.72,
            a1 = -255.0 * erupt_progress,
            a2 = -195.0 * erupt_progress,
            b1 = -285.0 * erupt_progress,
            b2 = -365.0 * erupt_progress,
            b3 = -320.0 * erupt_progress,
            c1 = -245.0 * erupt_progress,
            c2 = -435.0 * erupt_progress,
            c3 = -395.0 * erupt_progress,
            d1x = -182.0 * erupt_progress,
            d1y = -155.0 * erupt_progress,
            d2x = 188.0 * erupt_progress,
            d2y = -168.0 * erupt_progress,
            d3x = -96.0 * erupt_progress,
            d3y = -405.0 * erupt_progress,
            d4x = 104.0 * erupt_progress,
            d4y = -395.0 * erupt_progress,
            d5x = -26.0 * erupt_progress,
            d5y = -478.0 * erupt_progress,
            d6x = 38.0 * erupt_progress,
            d6y = -462.0 * erupt_progress,
            d7x = -132.0 * erupt_progress,
            d7y = -295.0 * erupt_progress,
        );
    }

    // Signature Animated Mochi Cat Hero Cast Grounded on the Painted Dirt Footpath
    world.push_str(&male_cat);
    world.push_str(&female_cat);

    if is_shocked {
        let _ = write!(
            world,
            r##"  <g transform="translate({ax:.1},{ay:.1}) scale({shock_pop:.4})">
    <circle cx="0" cy="0" r="34" fill="{YELLOW}" stroke="{INK}" stroke-width="6.5"/>
    <rect x="-6" y="-20" width="12" height="24" rx="5" fill="{INK}"/>
    <circle cx="0" cy="14" r="6" fill="{INK}"/>
  </g>
"##,
            ax = (male_x + female_x) * 0.5,
            ay = male_y - 165.0,
        );
    }

    // Warm Floating Golden Morning Pollen Dust Motes
    for (idx, (px, py, sp)) in pollen.iter().enumerate() {
        let x = (px + frame * sp) % 1080.0;
        let y = py + (frame * 0.05 + idx as f64).sin() * 14.0;
        let op = 0.35 + (frame * 0.08 + idx as f64).sin() * 0.25;
        let _ = write!(
            world,
            r##"  <circle cx="{x:.1}" cy="{y:.1}" r="4.5" fill="#FFF6C8" opacity="{op:.3}"/>
"##
        );
    }

    if smoke_tint > 0.001 {
        let _ = write!(
            world,
            r##"  <rect x="-120" y="-120" width="1320" height="2160" fill="#2A1E16" opacity="{smoke_tint:.3}"/>
"##
        );
    }
    world.push_str("</g>");

    // HUD Layer (stays rock-steady above camera motion)
    let hud = format!(
        r##"<g transform="translate(540,118) scale({badge_pop:.4})">
  <rect x="-356" y="-30" width="712" height="74" rx="22" fill="{INK}" opacity="0.72" transform="translate(0,9)"/>
  <rect x="-356" y="-40" width="712" height="74" rx="22" fill="{YELLOW}" stroke="{INK}" stroke-width="6.5"/>
  <text x="0" y="10" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="34" letter-spacing="1.5">29 MEI 2006 • PORONG, SIDOARJO</text>
</g>"##
    );

    SceneFrame {
        bg_index: 0,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 1120.0,
            zoom: base_zoom as f32,
            pan_x: (pan_x + shake_x) as f32,
            pan_y: (pan_y + shake_y) as f32,
            tilt_deg: tilt_deg as f32,
        },
        world_svg: world,
        hud_svg: hud,
    }
}
