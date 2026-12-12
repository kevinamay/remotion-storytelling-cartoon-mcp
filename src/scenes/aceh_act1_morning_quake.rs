use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 1: Pagi yang Berguncang (26 Desember 2004, 07.58 WIB)
/// - Shot 01 (0..54%): Peaceful Sunday morning in Banda Aceh -> sudden violent 07.58 WIB earthquake!
/// - Shot 02 (54%..100%): Megathrust 9,1-9,3 Mw Subsurface Cutaway + Eerie Receding Banda Aceh Sea!
pub fn build_scene(local_frame: f64, scene_len: f64, fps: f64) -> SceneFrame {
    let split = (scene_len * 0.576).max(180.0);
    if local_frame < split {
        build_shot01_morning_quake(local_frame, split, fps)
    } else {
        build_shot02_megathrust_receding(local_frame - split, (scene_len - split).max(120.0), fps)
    }
}

/// Shot 01: Sunlit Rumoh Aceh neighborhood (bg_index = 11) -> 07.58 WIB violent tremor!
fn build_shot01_morning_quake(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let quake_start = len * 0.31;
    let is_quaking = sf >= quake_start;

    let cam_zoom = interpolate(sf, &[0.0, quake_start, len], &[1.02, 1.07, 1.13]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[14.0, -14.0]);

    let shake_amp = if !is_quaking {
        0.0
    } else {
        interpolate(sf, &[quake_start, quake_start + 35.0, len * 0.85, len], &[2.0, 14.5, 16.0, 10.0])
    };
    let shake_x = (sf * 3.1).sin() * shake_amp;
    let shake_y = (sf * 3.7).cos() * shake_amp * 0.78;
    let tilt = if is_quaking {
        (sf * 1.9).sin() * (shake_amp * 0.12)
    } else {
        0.0
    };

    let badge_pop = spring((sf - 6.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let time_pop = spring((sf - quake_start).max(0.0), fps, 12.0, 210.0, 1.0);

    // First-person narrator Mochi Cat (Male, PeciAndScarf) + family (Female + Kitten) on the morning lane!
    let walk_x = interpolate(sf, &[0.0, quake_start, len], &[220.0, 355.0, 385.0]);
    let fem_x = interpolate(sf, &[0.0, quake_start, len], &[730.0, 620.0, 645.0]);
    let kit_x = interpolate(sf, &[0.0, quake_start, len], &[530.0, 500.0, 515.0]);

    let emotion = if is_quaking {
        CatEmotion::Shocked
    } else {
        CatEmotion::Peaceful
    };

    let male_cat = render_cat(&CatSpec {
        x: walk_x,
        y: 1685.0,
        scale: 1.02,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: !is_quaking,
        rim_light: Some("#FFF2B8"),
    });
    let female_cat = render_cat(&CatSpec {
        x: fem_x,
        y: 1675.0,
        scale: 0.94,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 11.0,
        walking: !is_quaking,
        rim_light: Some("#FFF2B8"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: kit_x,
        y: 1710.0,
        scale: 0.62,
        flip_x: false,
        back_view: false,
        gender: CatGender::Kitten,
        emotion,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 22.0,
        walking: !is_quaking,
        rim_light: Some("#FFF2B8"),
    });

    // Morning birds scatter upwards when quake hits!
    let bird_scatter = if is_quaking { (sf - quake_start) * 6.5 } else { 0.0 };
    let b1x = 210.0 + sf * 2.2;
    let b1y = 430.0 - bird_scatter + (sf * 0.09).sin() * 14.0;
    let w1 = (sf * if is_quaking { 0.85 } else { 0.34 }).sin() * 12.0;
    let b2x = 680.0 - sf * 1.9;
    let b2y = 390.0 - bird_scatter * 1.15 + (sf * 0.1 + 1.1).cos() * 12.0;
    let w2 = (sf * if is_quaking { 0.9 } else { 0.38 } + 1.0).sin() * 11.0;

    let crack_prog = interpolate(sf, &[quake_start + 10.0, quake_start + 75.0], &[0.0, 1.0]);
    let dust_op = interpolate(sf, &[quake_start + 8.0, quake_start + 45.0, len], &[0.0, 0.72, 0.45]);

    let mut world = String::with_capacity(6_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="a01Sun" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF7CC" stop-opacity="0.65"/>
      <stop offset="60%" stop-color="#FFD478" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#FFD478" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="a01Dust" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#D7C3A5" stop-opacity="0.68"/>
      <stop offset="60%" stop-color="#A89276" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#8A765C" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <circle cx="830" cy="300" r="280" fill="url(#a01Sun)" opacity="0.55"/>

  <!-- Morning Birds -->
  <g fill="none" stroke="#2B2420" stroke-width="3.5" stroke-linecap="round" opacity="0.72">
    <path d="M {b1x1:.1} {b1y1:.1} Q {b1xm:.1} {b1ym:.1} {b1x2:.1} {b1y2:.1} Q {b1xm2:.1} {b1ym:.1} {b1x3:.1} {b1y1:.1}"/>
    <path d="M {b2x1:.1} {b2y1:.1} Q {b2xm:.1} {b2ym:.1} {b2x2:.1} {b2y2:.1} Q {b2xm2:.1} {b2ym:.1} {b2x3:.1} {b2y1:.1}"/>
  </g>
"##,
        b1x1 = b1x - 18.0,
        b1xm = b1x - 8.0,
        b1x2 = b1x,
        b1xm2 = b1x + 8.0,
        b1x3 = b1x + 18.0,
        b1y1 = b1y + w1,
        b1ym = b1y - 9.0,
        b1y2 = b1y,
        b2x1 = b2x - 16.0,
        b2xm = b2x - 7.0,
        b2x2 = b2x,
        b2xm2 = b2x + 7.0,
        b2x3 = b2x + 16.0,
        b2y1 = b2y + w2,
        b2ym = b2y - 8.0,
        b2y2 = b2y,
    );

    // Animated jagged ground crack & rising dust when earthquake hits at 07.58 WIB
    if crack_prog > 0.01 {
        let _ = write!(
            world,
            r##"  <g opacity="{crack_prog:.3}">
    <path d="M 520 1290 L 492 1355 L 548 1420 L 478 1510 L 555 1595 L 495 1700"
      fill="none" stroke="{INK}" stroke-width="11" stroke-linecap="round" stroke-linejoin="round"/>
    <path d="M 548 1420 L 635 1475 L 675 1530"
      fill="none" stroke="{INK}" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/>
    <path d="M 478 1510 L 380 1560 L 330 1625"
      fill="none" stroke="{INK}" stroke-width="6.5" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
"##
        );
    }

    if dust_op > 0.01 {
        for i in 0..4 {
            let cyc = (((sf - quake_start) * 0.9 + i as f64 * 22.0) % 75.0) / 75.0;
            let dx = 180.0 + i as f64 * 240.0 + (cyc * PI * 2.0).sin() * 28.0;
            let dy = interpolate(cyc, &[0.0, 1.0], &[1580.0, 1260.0]);
            let r = interpolate(cyc, &[0.0, 1.0], &[65.0, 145.0]);
            let op = dust_op * interpolate(cyc, &[0.0, 0.25, 1.0], &[0.0, 1.0, 0.0]);
            let _ = write!(
                world,
                r##"  <circle cx="{dx:.1}" cy="{dy:.1}" r="{r:.1}" fill="url(#a01Dust)" opacity="{op:.3}"/>
"##
            );
        }
    }

    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str(&kitten_cat);
    world.push_str("</g>");

    let mut hud = format!(
        r##"<g>
  <!-- Top Location Badge -->
  <g transform="translate(540,148) scale({badge_pop:.4})">
    <rect x="-345" y="-34" width="690" height="86" rx="20" fill="#000000" opacity="0.45"/>
    <rect x="-345" y="-42" width="690" height="86" rx="20" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="29" letter-spacing="1.6">MINGGU, 26 DESEMBER 2004 • BANDA ACEH</text>
    <text x="0" y="29" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="22" letter-spacing="1.4">KESAKSIAN DARI PAGI KELABU</text>
  </g>
"##
    );

    if is_quaking {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,330) scale({time_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" stroke="{INK}" stroke-width="15" stroke-linejoin="round">07.58 WIB</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">07.58 WIB</text>
    <rect x="-220" y="18" width="440" height="50" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="52" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26" letter-spacing="1.5">BUMI BERGETAR HEBAT!</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 11,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: cam_zoom as f32,
            pan_x: shake_x as f32,
            pan_y: (cam_pan_y + shake_y) as f32,
            tilt_deg: tilt as f32,
        },
        world_svg: world,
        hud_svg: hud,
    }
}

/// Shot 02: Painterly Cel-Shaded Subsurface Megathrust 9,1-9,3 Mw Cutaway + Receding Banda Aceh Shoreline!
fn build_shot02_megathrust_receding(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.02, 1.09]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[12.0, -14.0]);

    let shake_amp = interpolate(sf, &[0.0, len * 0.45, len * 0.72, len], &[7.5, 4.0, 0.8, 0.4]);
    let shake_x = (sf * 2.8).sin() * shake_amp;
    let shake_y = (sf * 3.1).cos() * shake_amp * 0.7;

    let mag_pop = spring((sf - 10.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let recede_start = len * 0.62;
    let recede_prog = interpolate(sf, &[recede_start * 0.7, len], &[0.0, 1.0]);
    let recede_badge = spring((sf - recede_start).max(0.0), fps, 12.0, 200.0, 1.0);

    // Sea surface pulls back dramatically toward the right horizon, exposing wet sandbar & tilted boat!
    let sea_edge_x = interpolate(recede_prog, &[0.0, 1.0], &[340.0, 815.0]);
    let fault_pulse = 0.45 + 0.55 * (sf * 0.28).sin().abs();
    let uplift_y = interpolate(sf, &[0.0, len * 0.48], &[0.0, -24.0]);

    let male_cat = render_cat(&CatSpec {
        x: 175.0,
        y: 805.0,
        scale: 0.78,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 3.0,
        walking: false,
        rim_light: Some("#D4E4F5"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 300.0,
        y: 822.0,
        scale: 0.70,
        flip_x: false,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 15.0,
        walking: false,
        rim_light: Some("#D4E4F5"),
    });

    let world = format!(
        r##"<g>
  <defs>
    <linearGradient id="a02Sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#485B73"/>
      <stop offset="52%" stop-color="#8B99A6"/>
      <stop offset="100%" stop-color="#D4C7B2"/>
    </linearGradient>
    <linearGradient id="a02Sea" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#285873"/>
      <stop offset="100%" stop-color="#0E283B"/>
    </linearGradient>
    <linearGradient id="a02Sand" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#C8AD82"/>
      <stop offset="100%" stop-color="#8A6E4B"/>
    </linearGradient>
    <linearGradient id="a02Crust" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#5E4638"/>
      <stop offset="45%" stop-color="#3C2B25"/>
      <stop offset="100%" stop-color="#1E1514"/>
    </linearGradient>
    <linearGradient id="a02Slab" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#6B5347"/>
      <stop offset="100%" stop-color="#2E1F1C"/>
    </linearGradient>
    <radialGradient id="a02FaultGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFCA4B" stop-opacity="0.88"/>
      <stop offset="45%" stop-color="#FF5424" stop-opacity="0.48"/>
      <stop offset="100%" stop-color="#FF3B1A" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="a02Cloud" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#E5DDD0" stop-opacity="0.52"/>
      <stop offset="65%" stop-color="#9CA8B3" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#9CA8B3" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Painterly Overcast Coastal Sky -->
  <rect x="-120" y="-120" width="1320" height="1060" fill="url(#a02Sky)"/>
  <circle cx="240" cy="360" r="240" fill="url(#a02Cloud)"/>
  <circle cx="760" cy="420" r="270" fill="url(#a02Cloud)"/>
  <circle cx="520" cy="540" r="210" fill="url(#a02Cloud)"/>

  <!-- Distant Ominous Ocean Swell Building on Horizon -->
  <path d="M 520 795 Q 840 {swell_y:.1} 1220 770 L 1220 920 L 520 920 Z" fill="#183245" opacity="0.88"/>

  <!-- Exposed Shimmering Wet Sandbar (Pesisir Banda Aceh) -->
  <path d="M -120 825 Q 320 810 1200 885 L 1200 1050 L -120 1050 Z" fill="url(#a02Sand)" stroke="{INK}" stroke-width="6"/>

  <!-- Receding Ocean Water Pulling Far Out to the Right! -->
  <path d="M {sea_edge_x:.1} 835 Q {sea_mid:.1} {sea_crest:.1} 1220 825 L 1220 1180 L {sea_edge_x:.1} 1020 Z"
    fill="url(#a02Sea)" stroke="{INK}" stroke-width="6"/>
  <!-- White Receding Foam Edge -->
  <path d="M {sea_edge_x:.1} 835 Q {foam_x:.1} 845 {sea_edge_x:.1} 862"
    fill="none" stroke="#EAF6FF" stroke-width="8" stroke-linecap="round" opacity="0.82"/>

  <!-- Stranded Tilted Acehnese Wooden Fishing Boat on Exposed Seabed -->
  <g transform="translate(540,860) rotate(13)">
    <path d="M -78 0 Q 0 34 86 -4 L 68 24 Q 0 42 -64 24 Z" fill="#C94A38" stroke="{INK}" stroke-width="5.5" stroke-linejoin="round"/>
    <path d="M -70 2 Q 0 22 76 -2" fill="none" stroke="#F5E6C8" stroke-width="5"/>
    <line x1="-10" y1="6" x2="-10" y2="-48" stroke="{INK}" stroke-width="5" stroke-linecap="round"/>
  </g>

  <!-- Coastal Palm Trees Framing Left Foreground -->
  <g stroke="{INK}" stroke-width="5" stroke-linejoin="round">
    <path d="M 42 840 Q 65 650 92 520" fill="none" stroke="#5C4432" stroke-width="18" stroke-linecap="round"/>
    <path d="M 92 520 Q 15 470 -30 530 M 92 520 Q 165 465 225 510 M 92 520 Q 150 545 190 605 M 92 520 Q 30 555 -5 615"
      fill="none" stroke="#2D5A3C" stroke-width="14" stroke-linecap="round"/>
  </g>

  <!-- Actors Standing on Banda Aceh Coastline -->
  {male_cat}
  {female_cat}

  <!-- === SUBSURFACE MEGATHRUST GEOLOGY CROSS-SECTION === -->
  <rect x="-120" y="965" width="1320" height="1080" fill="url(#a02Crust)"/>
  <!-- Upper Sedimentary Layers -->
  <path d="M -120 965 L 1200 965 L 1200 1075 Q 600 1105 -120 1065 Z" fill="#785B45" stroke="{INK}" stroke-width="5"/>

  <!-- Eurasia Plate (Overriding Sumatra Plate, pushed UP during rupture!) -->
  <g transform="translate(0,{uplift_y:.1})">
    <path d="M -120 1065 Q 240 1080 560 1185 L 250 1560 L -120 1560 Z" fill="#523C32" stroke="{INK}" stroke-width="7"/>
    <text x="190" y="1275" text-anchor="middle" fill="#FCE8C7" font-family="{FONT_FAMILY}" font-weight="900" font-size="28">LEMPENG</text>
    <text x="190" y="1310" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="30">EURASIA</text>
  </g>

  <!-- Indo-Australian Plate Subducting Beneath Sumatra -->
  <path d="M 1220 1110 L 560 1185 L 250 1560 L 560 1850 L 1220 1850 Z" fill="url(#a02Slab)" stroke="{INK}" stroke-width="7"/>
  <text x="815" y="1360" text-anchor="middle" fill="#FCE8C7" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">LEMPENG</text>
  <text x="815" y="1395" text-anchor="middle" fill="#82D4FF" font-family="{FONT_FAMILY}" font-weight="900" font-size="28">INDO-AUSTRALIA</text>

  <!-- Subduction Motion Arrows -->
  <g stroke="{YELLOW}" stroke-width="7" fill="none" stroke-linecap="round" stroke-linejoin="round">
    <line x1="870" y1="1225" x2="670" y2="1285"/>
    <polyline points="695,1260 668,1286 705,1294"/>
    <!-- Vertical Seafloor Uplift Thrust Arrow -->
    <line x1="560" y1="1165" x2="560" y2="995" stroke="#FF5E3A" stroke-width="8"/>
    <polyline points="538,1022 560,992 582,1022" stroke="#FF5E3A" stroke-width="8"/>
  </g>

  <!-- Glowing Epicenter Megathrust Rupture Hypocenter -->
  <circle cx="520" cy="1260" r="195" fill="url(#a02FaultGlow)" opacity="{fault_pulse:.3}"/>
  <circle cx="520" cy="1260" r="{ring1:.1}" fill="none" stroke="{YELLOW}" stroke-width="5" opacity="{ring_op1:.3}"/>
  <circle cx="520" cy="1260" r="{ring2:.1}" fill="none" stroke="#FF5E3A" stroke-width="4" opacity="{ring_op2:.3}"/>
  <circle cx="520" cy="1260" r="22" fill="#FFF3B0" stroke="{INK}" stroke-width="5"/>
</g>"##,
        swell_y = 778.0 - recede_prog * 22.0,
        sea_mid = (sea_edge_x + 1220.0) * 0.5,
        sea_crest = 825.0 + (sf * 0.18).sin() * 8.0,
        foam_x = sea_edge_x + 18.0,
        ring1 = 35.0 + ((sf * 2.4) % 130.0),
        ring_op1 = (1.0 - (((sf * 2.4) % 130.0) / 130.0)) * 0.85,
        ring2 = 35.0 + (((sf * 2.4) + 65.0) % 130.0),
        ring_op2 = (1.0 - ((((sf * 2.4) + 65.0) % 130.0) / 130.0)) * 0.85,
    );

    let mut hud = format!(
        r##"<g>
  <g transform="translate(540,210) scale({mag_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.84" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" stroke="{INK}" stroke-width="15" stroke-linejoin="round">9,1 – 9,3 Mw</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">9,1 – 9,3 Mw</text>
    <rect x="-340" y="18" width="680" height="52" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="52" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24" letter-spacing="1.1">GEMPA MEGATHRUST PANTAI BARAT SUMATRA</text>
  </g>
"##
    );

    if sf >= recede_start {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,368) scale({recede_badge:.4})">
    <rect x="-255" y="-28" width="510" height="54" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="9" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="26" letter-spacing="1.6">AIR LAUT MENDADAK SURUT JAUH!</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: usize::MAX,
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
