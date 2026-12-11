use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 1 (local 0..1139): Pengeboran Sumur Banjar Panji-1 (Maret–29 Mei 2006)
/// Casing warning at 8.500 kaki ignored -> drilled to 9.297 kaki -> well kick -> 29 Mei 2006 blowout (150 m from well)
pub fn build_scene(frame: f64, fps: f64) -> SceneFrame {
    // Key spoken local frames inside Act 1 (DP-aligned to real waveform):
    // 8: Maret 2006 / 126: pengeboran Banjar Panji-1
    // 355..415: peringatan casing di 8.500 kaki
    // 648..711: dipaksa menembus >9.200 / 9.297 kaki tanpa pelindung
    // 805: letupan gas bawah tanah (well kick)
    // 926..1054: malam 29 Mei 2006, lumpur panas menyembur 150 meter dari lokasi sumur

    let drill_depth_y = interpolate(
        frame,
        &[0.0, 160.0, 415.0, 665.0, 795.0],
        &[610.0, 820.0, 1140.0, 1345.0, 1365.0],
    );
    let warn_8500_pop = spring((frame - 350.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let danger_9297_pop = spring((frame - 635.0).max(0.0), fps, 12.0, 210.0, 1.0);
    let date_pop = spring((frame - 915.0).max(0.0), fps, 13.0, 190.0, 1.0);

    let surge_progress = interpolate(frame, &[795.0, 930.0], &[0.0, 1.0]);
    let blowout_progress = interpolate(frame, &[915.0, 1055.0], &[0.0, 1.0]);

    // Smooth camera pan following the drill down to 9.297 kaki, then violent shake on well kick & blowout!
    let cam_zoom = interpolate(frame, &[0.0, 520.0, 800.0, 1139.0], &[1.02, 1.05, 1.08, 1.11]);
    let cam_pan_y = interpolate(frame, &[0.0, 470.0, 785.0, 960.0, 1139.0], &[28.0, -8.0, -24.0, 12.0, 22.0]);
    let shake_amp = if frame < 795.0 {
        0.0
    } else {
        interpolate(frame, &[795.0, 935.0, 1139.0], &[3.0, 13.5, 9.0])
    };
    let shake_x = (frame * 2.9).sin() * shake_amp;
    let shake_y = (frame * 3.1).cos() * shake_amp * 0.7;

    let cavern_glow = 0.35 + 0.32 * ((frame * 0.24).sin().abs()) + surge_progress * 0.30;
    let beacon_op = 0.35 + 0.65 * ((frame * 0.32).sin().abs());

    // Male Rig-Worker Mochi Cat wearing yellow safety helmet on surface grass beside drilling rig
    let worker_cat = render_cat(&CatSpec {
        x: 138.0,
        y: 538.0,
        scale: 0.72,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if frame >= 795.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::HardHat,
        frame,
        phase: 3.0,
        walking: false,
        rim_light: Some("#C4E2FF"),
    });

    // Female Villager Mochi Cat watching uneasily near the painted houses on the right
    let villager_cat = render_cat(&CatSpec {
        x: 685.0,
        y: 544.0,
        scale: 0.60,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: if frame >= 915.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::RibbonAndBasket,
        frame,
        phase: 19.0,
        walking: false,
        rim_light: Some("#E8F2FF"),
    });

    let mut world = String::with_capacity(11_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s1CavernPulse" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFB648" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="#FF5E1A" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#FF5E1A" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s1SoftSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#F7F2EA" stop-opacity="0.90"/>
      <stop offset="58%" stop-color="#D5CCC0" stop-opacity="0.48"/>
      <stop offset="100%" stop-color="#B0A69A" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s1ShaftGlow" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="#FF7F24" stop-opacity="0.95"/>
      <stop offset="55%" stop-color="#FBC50F" stop-opacity="0.80"/>
      <stop offset="100%" stop-color="#FFF2B2" stop-opacity="0.88"/>
    </linearGradient>
  </defs>

  <!-- Blinking Red Beacon Atop Oil Drilling Derrick -->
  <circle cx="388" cy="108" r="26" fill="#FF3B30" opacity="{b_glow:.2}"/>
  <circle cx="388" cy="108" r="7" fill="#FF857D"/>

  <!-- Grounded Mochi Cat Actors on Surface -->
  {worker_cat}
  {villager_cat}

  <!-- Pulsing High-Pressure Glow Inside Deep Cavern -->
  <ellipse cx="540" cy="1490" rx="390" ry="200" fill="url(#s1CavernPulse)" opacity="{cavern_glow:.3}"/>

  <!-- Animated Steel Drill String Descending Inside Borehole (x=532) -->
  <line x1="532" y1="538" x2="532" y2="{drill_depth_y:.1}" stroke="#CFD6DE" stroke-width="9" stroke-linecap="round"/>
  <polygon points="522,{bt1:.1} 542,{bt1:.1} 532,{bt2:.1}" fill="#FBC50F" stroke="{INK}" stroke-width="3"/>

  <!-- Horizontal Dashed Casing Warning Line at 8.500 kaki (y=1140) -->
  <g opacity="{warn_8500_pop:.3}">
    <line x1="100" y1="1140" x2="980" y2="1140" stroke="#FF5238" stroke-width="4.5" stroke-dasharray="16 12" opacity="0.85"/>
  </g>

  <!-- Floating GAS & H₂O Orbs Inside Pressurized Deep Cavern -->
  <g transform="translate(325,{gas_y:.1})">
    <circle cx="0" cy="0" r="50" fill="{YELLOW}" stroke="{INK}" stroke-width="6" opacity="0.95"/>
    <text x="0" y="12" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="32">GAS</text>
  </g>
  <g transform="translate(755,{h2o_y:.1})">
    <circle cx="0" cy="0" r="46" fill="#FF7B29" stroke="{INK}" stroke-width="6" opacity="0.95"/>
    <text x="0" y="11" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26">H₂O</text>
  </g>
"##,
        b_glow = beacon_op * 0.55,
        bt1 = drill_depth_y - 4.0,
        bt2 = drill_depth_y + 20.0,
        gas_y = 1445.0 + (frame * 0.2).sin() * 9.0,
        h2o_y = 1460.0 + (frame * 0.22).cos() * 9.0,
    );

    // Well-Kick Upward Gas & Mud Surge (frames 935..1280)
    if surge_progress > 0.0 {
        let top_y = 1365.0 - 830.0 * surge_progress;
        let h = 830.0 * surge_progress;
        let _ = write!(
            world,
            r##"  <g>
    <rect x="522" y="{top_y:.1}" width="20" height="{h:.1}" rx="10" fill="url(#s1ShaftGlow)" opacity="0.88"/>
"##
        );
        for i in 0..8 {
            let cycle = ((frame * 2.5 + (i as f64) * 13.0) % 100.0) / 100.0;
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
                r##"    <g stroke="{YELLOW}" stroke-width="5" stroke-linecap="round" fill="none" opacity="0.86">
      <path d="M 520 1060 L 435 1028 L 392 1048"/>
      <path d="M 544 960 L 642 928 L 680 946"/>
      <path d="M 520 790 L 448 760"/>
    </g>
"##
            );
        }
        world.push_str("  </g>\n");
    }

    // Surface Mud & Steam Blowout (frames 1065..1280 — 150 m from BJP-1!)
    if blowout_progress > 0.0 {
        let _ = write!(
            world,
            r##"  <g transform="translate(532,538)">
    <g opacity="{bop:.3}" transform="translate(0,{bsy:.1}) scale({bss:.3})">
      <circle cx="-78" cy="24" r="142" fill="url(#s1SoftSteam)"/>
      <circle cx="82" cy="-4" r="154" fill="url(#s1SoftSteam)"/>
      <circle cx="0" cy="-94" r="146" fill="url(#s1SoftSteam)"/>
      <circle cx="28" cy="-168" r="118" fill="url(#s1SoftSteam)"/>
    </g>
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
        );
    }

    // Left depth ruler + clean strata labels
    let _ = write!(
        world,
        r##"  <g transform="translate(645,715)">
    <rect x="0" y="0" width="350" height="52" rx="14" fill="{INK}" opacity="0.86" stroke="#E5C08D" stroke-width="3.5"/>
    <text x="175" y="36" text-anchor="middle" fill="#FCE8C7" font-family="{FONT_FAMILY}" font-weight="900" font-size="25">ZONA LEMPUNG ATAS</text>
  </g>
  <g transform="translate(645,1055)">
    <rect x="0" y="0" width="350" height="52" rx="14" fill="{INK}" opacity="0.86" stroke="#FF7A66" stroke-width="3.5"/>
    <text x="175" y="36" text-anchor="middle" fill="#FFD6CC" font-family="{FONT_FAMILY}" font-weight="900" font-size="24">8.500 KAKI • WAJIB CASING</text>
  </g>
  <g opacity="{warn_8500_pop:.3}">
    <line x1="74" y1="575" x2="74" y2="1365" stroke="{YELLOW}" stroke-width="7" stroke-dasharray="18 14"/>
    <line x1="50" y1="575" x2="98" y2="575" stroke="{YELLOW}" stroke-width="7"/>
    <line x1="50" y1="1365" x2="98" y2="1365" stroke="{YELLOW}" stroke-width="7"/>
  </g>
</g>"##
    );

    // HUD Layer: Top-right title (clear of oil rig!) + sequential factual callouts
    let mut hud = format!(
        r##"<g>
  <g transform="translate(755,126)">
    <rect x="-278" y="-34" width="556" height="82" rx="18" fill="#000000" opacity="0.48"/>
    <rect x="-278" y="-42" width="556" height="82" rx="18" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.4">SUMUR BANJAR PANJI-1</text>
    <text x="0" y="27" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="21" letter-spacing="1.6">PT LAPINDO BRANTAS • MARET 2006</text>
  </g>
"##
    );

    // Callout 1: 8.500 KAKI (local 350..650) -> replaced smoothly by 9.297 KAKI TANPA CASING (local 635..925)
    if (350.0..650.0).contains(&frame) {
        let op = interpolate(frame, &[620.0, 650.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(104,925) scale({warn_8500_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.8" font-family="{FONT_FAMILY}" font-weight="900" font-size="76" stroke="{INK}" stroke-width="14" stroke-linejoin="round">8.500 KAKI</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="76" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">8.500 KAKI</text>
    <rect x="0" y="16" width="325" height="46" rx="12" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="162" y="48" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="23">PERINGATAN PASANG CASING</text>
  </g>
"##
        );
    }

    if (635.0..925.0).contains(&frame) {
        let op = interpolate(frame, &[895.0, 925.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(104,925) scale({danger_9297_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="14" stroke-linejoin="round">9.297 KAKI</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">9.297 KAKI</text>
    <rect x="0" y="16" width="286" height="48" rx="12" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="143" y="49" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="25">TANPA CASING!</text>
  </g>
"##
        );
    }

    if frame >= 915.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(104,925) scale({date_pop:.4})">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="74" stroke="{INK}" stroke-width="14" stroke-linejoin="round">29 MEI 2006</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="74" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">29 MEI 2006</text>
    <rect x="0" y="16" width="328" height="48" rx="12" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="164" y="49" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24">150 m DARI SUMUR BJP-1</text>
  </g>
"##
        );
    }

    hud.push_str("</g>");

    SceneFrame {
        bg_index: 0,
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
