use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 3: Hand-Painted Geological Cutaway + Male Rig-Worker Mochi Cat + Pressurized Borehole Blowout VFX
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    let depth_pop = spring((local_frame - 75.0).max(0.0), fps, 12.0, 190.0, 1.0);
    let surge_progress = interpolate(local_frame, &[240.0, 395.0], &[0.0, 1.0]);
    let blowout_progress = interpolate(local_frame, &[375.0, 470.0], &[0.0, 1.0]);

    // Smooth cinematic zoom + subtle vertical pan following the borehole + shake on blowout
    let cam_zoom = interpolate(local_frame, &[0.0, 260.0, 527.0], &[1.02, 1.06, 1.09]);
    let cam_pan_y = interpolate(local_frame, &[0.0, 180.0, 380.0, 527.0], &[24.0, -20.0, -10.0, 18.0]);
    let shake_amp = if local_frame < 245.0 {
        0.0
    } else {
        interpolate(local_frame, &[245.0, 380.0, 527.0], &[2.0, 12.5, 8.5])
    };
    let shake_x = (local_frame * 2.9).sin() * shake_amp;
    let shake_y = (local_frame * 3.1).cos() * shake_amp * 0.7;

    let cavern_glow = 0.42 + 0.35 * ((local_frame * 0.24).sin().abs()) + surge_progress * 0.22;
    let beacon_op = 0.35 + 0.65 * ((local_frame * 0.32).sin().abs());

    // Male Mochi Cat Rig Worker standing on painted surface grass to the left of the oil derrick
    let worker_cat = render_cat(&CatSpec {
        x: 138.0,
        y: 538.0,
        scale: 0.72,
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
        rim_light: Some("#C4E2FF"),
    });

    let mut world = String::with_capacity(9_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s3CavernPulse" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFB648" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="#FF5E1A" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#FF5E1A" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s3SoftSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#F7F2EA" stop-opacity="0.88"/>
      <stop offset="58%" stop-color="#D5CCC0" stop-opacity="0.46"/>
      <stop offset="100%" stop-color="#B0A69A" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s3ShaftGlow" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="#FF9D2E" stop-opacity="0.95"/>
      <stop offset="55%" stop-color="#FBC50F" stop-opacity="0.75"/>
      <stop offset="100%" stop-color="#FFF2B2" stop-opacity="0.85"/>
    </linearGradient>
  </defs>

  <!-- Blinking Red Warning Beacon Atop Painted Oil Drilling Derrick -->
  <circle cx="388" cy="108" r="26" fill="#FF3B30" opacity="{b_glow:.2}"/>
  <circle cx="388" cy="108" r="7" fill="#FF857D"/>

  <!-- Grounded Male Mochi Cat Rig Worker (Yellow Hard Hat) -->
  {worker_cat}

  <!-- Pulsing High-Pressure Glow Inside Painted Ancient Mud Cavern -->
  <ellipse cx="540" cy="1490" rx="390" ry="200" fill="url(#s3CavernPulse)" opacity="{cavern_glow:.3}"/>

  <!-- Floating Scientific Orbs (GAS & H₂O) Pulsing Inside the Cavern -->
  <g transform="translate(325,{gas_y:.1})">
    <circle cx="0" cy="0" r="52" fill="{YELLOW}" stroke="{INK}" stroke-width="6.5" opacity="0.95"/>
    <circle cx="-15" cy="-15" r="13" fill="#FFF7C4" opacity="0.6"/>
    <text x="0" y="12" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="33">GAS</text>
  </g>
  <g transform="translate(755,{h2o_y:.1})">
    <circle cx="0" cy="0" r="48" fill="#FF7B29" stroke="{INK}" stroke-width="6.5" opacity="0.95"/>
    <circle cx="-14" cy="-14" r="12" fill="#FFD3AD" opacity="0.55"/>
    <text x="0" y="11" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">H₂O</text>
  </g>
"##,
        b_glow = beacon_op * 0.55,
        gas_y = 1445.0 + (local_frame * 0.2).sin() * 9.0,
        h2o_y = 1460.0 + (local_frame * 0.22).cos() * 9.0,
    );

    // Animated Pressurized Mud & Gas Surge Shooting Straight Up the Painted Borehole (x=532)
    if surge_progress > 0.0 {
        let top_y = 1365.0 - 830.0 * surge_progress;
        let h = 830.0 * surge_progress;
        let _ = write!(
            world,
            r##"  <g>
    <rect x="522" y="{top_y:.1}" width="20" height="{h:.1}" rx="10" fill="url(#s3ShaftGlow)" opacity="0.88"/>
"##
        );
        for i in 0..8 {
            let cycle = ((local_frame * 2.5 + (i as f64) * 13.0) % 100.0) / 100.0;
            let y = 1350.0 - cycle * 810.0 * surge_progress;
            let x = 532.0 + (cycle * 14.0 + i as f64).sin() * 11.0;
            let r = if i % 2 == 0 { 11.0 } else { 8.0 };
            let fill = if i % 2 == 0 { YELLOW } else { "#FFE8B8" };
            let _ = write!(
                world,
                r##"    <circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fill}" opacity="0.92"/>
"##
            );
        }
        if surge_progress > 0.35 {
            let _ = write!(
                world,
                r##"    <!-- Glowing Pressure Fracture Cracks Spreading Into Shale -->
    <g stroke="{YELLOW}" stroke-width="5" stroke-linecap="round" fill="none" opacity="0.86">
      <path d="M 520 1060 L 435 1028 L 392 1048"/>
      <path d="M 544 960 L 642 928 L 680 946"/>
      <path d="M 520 790 L 448 760"/>
    </g>
"##
            );
        }
        world.push_str("  </g>\n");
    }

    // Soft Volumetric Painterly Surface Mud & Steam Blowout Out of Painted Wellhead (x=532, y=538)
    if blowout_progress > 0.0 {
        let _ = write!(
            world,
            r##"  <g transform="translate(532,538)">
    <!-- Soft Billowing Volumetric Steam Plume -->
    <g opacity="{bop:.3}" transform="translate(0,{bsy:.1}) scale({bss:.3})">
      <circle cx="-78" cy="24" r="138" fill="url(#s3SoftSteam)"/>
      <circle cx="82" cy="-4" r="150" fill="url(#s3SoftSteam)"/>
      <circle cx="0" cy="-92" r="142" fill="url(#s3SoftSteam)"/>
      <circle cx="28" cy="-165" r="115" fill="url(#s3SoftSteam)"/>
    </g>
    <!-- Multi-Strand Fanning Mud Blowout Spray (NO solid dome!) -->
    <g fill="none" stroke-linecap="round">
      <path d="M -12 4 Q -46 {a1:.1} -102 {a2:.1}" stroke="#524237" stroke-width="14" opacity="0.86"/>
      <path d="M 12 4 Q 48 {a1:.1} 106 {a2:.1}" stroke="#4A3B31" stroke-width="15" opacity="0.86"/>
      <path d="M -6 4 Q -24 {b1:.1} -48 {b2:.1}" stroke="#685648" stroke-width="16" opacity="0.90"/>
      <path d="M 6 4 Q 26 {b1:.1} 52 {b2:.1}" stroke="#5E4D40" stroke-width="15" opacity="0.90"/>
      <path d="M 0 4 Q -4 {c1:.1} 2 {c2:.1}" stroke="#3F3229" stroke-width="20" opacity="0.92"/>
      <path d="M 0 0 Q 2 {c1:.1} 0 {c3:.1}" stroke="#FFE29A" stroke-width="7" opacity="0.72"/>
    </g>
    <circle cx="{sp1x:.1}" cy="{sp1y:.1}" r="8" fill="#524237" opacity="0.88"/>
    <circle cx="{sp2x:.1}" cy="{sp2y:.1}" r="9" fill="#46382E" opacity="0.88"/>
    <circle cx="{sp3x:.1}" cy="{sp3y:.1}" r="7" fill="#9E8B78" opacity="0.82"/>
    <circle cx="{sp4x:.1}" cy="{sp4y:.1}" r="6.5" fill="#FBC50F" opacity="0.75"/>
  </g>
"##,
            bop = blowout_progress * 0.96,
            bsy = -170.0 * blowout_progress,
            bss = 0.60 + blowout_progress * 0.68,
            a1 = -165.0 * blowout_progress,
            a2 = -135.0 * blowout_progress,
            b1 = -195.0 * blowout_progress,
            b2 = -255.0 * blowout_progress,
            c1 = -175.0 * blowout_progress,
            c2 = -295.0 * blowout_progress,
            c3 = -255.0 * blowout_progress,
            sp1x = -112.0 * blowout_progress,
            sp1y = -115.0 * blowout_progress,
            sp2x = 118.0 * blowout_progress,
            sp2y = -112.0 * blowout_progress,
            sp3x = -24.0 * blowout_progress,
            sp3y = -325.0 * blowout_progress,
            sp4x = 32.0 * blowout_progress,
            sp4y = -302.0 * blowout_progress,
        );
    }

    // Clean Editorial Strata Labels & Left Depth Ruler
    let _ = write!(
        world,
        r##"  <g transform="translate(645,715)">
    <rect x="0" y="0" width="350" height="54" rx="14" fill="{INK}" opacity="0.86" stroke="#E5C08D" stroke-width="3.5"/>
    <text x="175" y="37" text-anchor="middle" fill="#FCE8C7" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">TANAH LEMPUNG</text>
  </g>
  <g transform="translate(645,1055)">
    <rect x="0" y="0" width="350" height="54" rx="14" fill="{INK}" opacity="0.86" stroke="#A8B5C2" stroke-width="3.5"/>
    <text x="175" y="37" text-anchor="middle" fill="#E6EEF5" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">BATUAN SEDIMEN</text>
  </g>
  <g opacity="{depth_pop:.3}">
    <line x1="78" y1="575" x2="78" y2="1520" stroke="{YELLOW}" stroke-width="7.5" stroke-dasharray="18 14"/>
    <line x1="52" y1="575" x2="104" y2="575" stroke="{YELLOW}" stroke-width="7.5"/>
    <line x1="52" y1="1520" x2="104" y2="1520" stroke="{YELLOW}" stroke-width="7.5"/>
  </g>
</g>"##
    );

    // HUD Layer: Top-Right Header (clear of painted oil derrick!) + Kinetic 2.800 m Callout
    let mut hud = format!(
        r##"<g>
  <g transform="translate(755,126)">
    <rect x="-278" y="-34" width="556" height="82" rx="18" fill="#000000" opacity="0.48"/>
    <rect x="-278" y="-42" width="556" height="82" rx="18" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.4">PENAMPANG BAWAH TANAH</text>
    <text x="0" y="27" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="22" letter-spacing="2">PORONG • SIDOARJO</text>
  </g>
"##
    );
    if local_frame >= 75.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(106,965) scale({depth_pop:.4})">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.8" font-family="{FONT_FAMILY}" font-weight="900" font-size="82" stroke="{INK}" stroke-width="14" stroke-linejoin="round">2.800 m</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="82" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">2.800 m</text>
    <rect x="0" y="16" width="194" height="44" rx="12" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="97" y="47" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24">KEDALAMAN</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 2,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: cam_zoom as f32,
            pan_x: shake_x as f32,
            pan_y: (cam_pan_y + shake_y) as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}
