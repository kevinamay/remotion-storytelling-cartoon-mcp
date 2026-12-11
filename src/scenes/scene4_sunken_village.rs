use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 4 (local 0..843): 4 distinct emotional & documentary shots synced to every beat:
/// - Shot 10 (0..205): 29 Mei 2026 — Genap 20 Tahun, massive active steaming earthen dike (Tanggul Sidoarjo)
/// - Shot 11 (205..432): Seeping cracked dike & contaminated well water crisis — ganti rugi belum tuntas
/// - Shot 12 (432..576): Macro close-up on rock core samples glowing with Litium (Li) & Logam Tanah Jarang (LTJ)
/// - Shot 13 (576..843): Poignant golden-hour sunset finale — Mochi Cat Family back-view & 20 Tahun Luka Sidoarjo
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    if local_frame < 205.0 {
        build_shot10_dike_2026(local_frame, fps)
    } else if local_frame < 432.0 {
        build_shot11_seeping_dike_crisis(local_frame - 205.0, fps)
    } else if local_frame < 576.0 {
        build_shot12_lithium_research(local_frame - 432.0, fps)
    } else {
        build_shot13_sunset_finale(local_frame - 576.0, fps)
    }
}

/// Shot 10 (local 0..205, 6.8s): 2026 Massive Curved Sidoarjo Dike — 20 Tahun, Lumpur Masih Mengalir
fn build_shot10_dike_2026(sf: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, 205.0], &[1.02, 1.13]);
    let cam_pan_y = interpolate(sf, &[0.0, 205.0], &[16.0, -18.0]);
    let years_pop = spring((sf - 18.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let flow_pop = spring((sf - 155.0).max(0.0), fps, 13.0, 200.0, 1.0);

    // Male & Female Mochi Cats standing atop the foreground dike crest looking out across the mud sea
    let male_cat = render_cat(&CatSpec {
        x: 240.0,
        y: 1695.0,
        scale: 1.00,
        flip_x: false,
        back_view: true,
        gender: CatGender::Male,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: false,
        rim_light: Some("#FFE4A8"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 840.0,
        y: 1700.0,
        scale: 0.94,
        flip_x: false,
        back_view: true,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 13.0,
        walking: false,
        rim_light: Some("#FFE4A8"),
    });

    let mut world = String::with_capacity(5_000);
    world.push_str(
        r##"<g>
  <defs>
    <radialGradient id="s10Steam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFFDF8" stop-opacity="0.62"/>
      <stop offset="55%" stop-color="#E5DDD2" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#D2C8BC" stop-opacity="0"/>
    </radialGradient>
  </defs>
"##,
    );

    // Continuous rising white geothermal steam plumes from the active vent at x~755, y~740
    for i in 0..5 {
        let cycle = ((sf + i as f64 * 22.0) % 110.0) / 110.0;
        let x = 755.0 + (cycle * PI * 2.0 + i as f64).sin() * 26.0 + cycle * 95.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[750.0, 390.0]);
        let sc = interpolate(cycle, &[0.0, 0.4, 1.0], &[0.4, 0.95, 1.65]);
        let op = interpolate(cycle, &[0.0, 0.2, 0.78, 1.0], &[0.0, 0.78, 0.45, 0.0]);
        let _ = write!(
            world,
            r##"  <g transform="translate({x:.1},{y:.1}) scale({sc:.3})" opacity="{op:.3}">
    <circle cx="-18" cy="10" r="64" fill="url(#s10Steam)"/>
    <circle cx="24" cy="-10" r="76" fill="url(#s10Steam)"/>
  </g>
"##
        );
    }

    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(1400);
    hud.push_str("<g>");
    if sf >= 18.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,245) scale({years_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.8" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round">20 TAHUN</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">20 TAHUN</text>
    <rect x="-240" y="20" width="480" height="52" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="56" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.6">29 MEI 2006 – 29 MEI 2026</text>
  </g>
"##
        );
    }
    if sf >= 155.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,385) scale({flow_pop:.4})">
    <rect x="-215" y="-26" width="430" height="50" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="4.5"/>
    <text x="0" y="8" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26" letter-spacing="1.8">LUMPUR MASIH MENGALIR</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 9,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: cam_zoom as f32,
            pan_x: 0.0,
            pan_y: cam_pan_y as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}

/// Shot 11 (local 0..227, 7.6s): Tight Zoom on Weathered Mud Dike Slope & Murky Puddles — Seepage & Water Crisis
fn build_shot11_seeping_dike_crisis(sf: f64, fps: f64) -> SceneFrame {
    // Tight dramatic close-up framing on the right-upper towering cracked mud dike wall & murky puddles of BG 8!
    let cam_zoom = interpolate(sf, &[0.0, 227.0], &[1.38, 1.48]);
    let cam_pan_x = interpolate(sf, &[0.0, 227.0], &[-145.0, -175.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 227.0], &[45.0, 15.0]);

    let crisis_pop = spring((sf - 14.0).max(0.0), fps, 13.0, 195.0, 1.0);

    // Worried Female Cat (with water basket) & Male Cat standing in world-space near the murky puddle
    let female_cat = render_cat(&CatSpec {
        x: 785.0,
        y: 1410.0,
        scale: 0.72,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::RibbonAndBasket,
        frame: sf,
        phase: 5.0,
        walking: false,
        rim_light: Some("#CBD6E0"),
    });
    let male_cat = render_cat(&CatSpec {
        x: 535.0,
        y: 1415.0,
        scale: 0.76,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 18.0,
        walking: false,
        rim_light: Some("#CBD6E0"),
    });

    let mut world = String::with_capacity(4_500);
    let mist_x = 520.0 + (sf * 0.9) % 420.0;
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s11DampMist" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#D9E2EA" stop-opacity="0.34"/>
      <stop offset="100%" stop-color="#BCC7D2" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <!-- Damp Seeping Mist Drifting Along the Base of the Weathered Mud Embankment -->
  <ellipse cx="{mist_x:.1}" cy="1095" rx="320" ry="72" fill="url(#s11DampMist)"/>
  <!-- Soft Overcast Rain Drizzle Falling Over the Embankment & Murky Puddles -->
  <g stroke="#D8E3EE" stroke-width="1.8" stroke-linecap="round" opacity="0.30">
"##
    );
    for i in 0..18 {
        let rx = 220.0 + ((i as f64 * 89.0 + sf * 3.8) % 860.0);
        let ry = 420.0 + ((i as f64 * 137.0 + sf * 21.0) % 1240.0);
        let _ = write!(
            world,
            r##"    <line x1="{rx:.1}" y1="{ry:.1}" x2="{x2:.1}" y2="{y2:.1}"/>
"##,
            x2 = rx - 10.0,
            y2 = ry + 42.0,
        );
    }
    world.push_str("  </g>\n");

    // Expanding contaminated puddle ripples right inside the painted foreground muddy puddles
    let puddle_pts: [(f64, f64); 3] = [(640.0, 1510.0), (745.0, 1555.0), (580.0, 1545.0)];
    for (i, (cx, cy)) in puddle_pts.iter().enumerate() {
        let t = ((sf + i as f64 * 19.0) % 54.0) / 54.0;
        let rx = interpolate(t, &[0.0, 1.0], &[8.0, 68.0]);
        let ry = rx * 0.26;
        let op = interpolate(t, &[0.0, 0.2, 1.0], &[0.0, 0.62, 0.0]);
        let _ = write!(
            world,
            r##"  <ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="none" stroke="#D2CCC2" stroke-width="2.6" opacity="{op:.3}"/>
"##
        );
    }

    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str("</g>");

    let hud = format!(
        r##"<g>
  <g transform="translate(540,255) scale({crisis_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="80" stroke="{INK}" stroke-width="15" stroke-linejoin="round">BELUM TUNTAS</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="80" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">BELUM TUNTAS</text>
    <rect x="-320" y="20" width="640" height="54" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="56" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="1.2">TANGGUL REMBES • AIR TERCEMAR • GANTI RUGI</text>
  </g>
</g>"##
    );

    SceneFrame {
        bg_index: 8,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: cam_zoom as f32,
            pan_x: cam_pan_x as f32,
            pan_y: cam_pan_y as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}

/// Shot 12 (local 0..144, 4.8s): Macro Close-Up on Geological Core Samples Glowing with Litium (Li) & Rare-Earth Minerals!
fn build_shot12_lithium_research(sf: f64, fps: f64) -> SceneFrame {
    // Macro zoom focused tightly onto the painted rock core sample tray & laboratory jars of BG 6!
    let cam_zoom = interpolate(sf, &[0.0, 144.0], &[1.52, 1.66]);
    let cam_pan_x = interpolate(sf, &[0.0, 144.0], &[-175.0, -215.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 144.0], &[-85.0, -115.0]);

    let lithium_pop = spring((sf - 18.0).max(0.0), fps, 13.0, 200.0, 1.0);
    let scan_rot = sf * 1.8;
    let glow_pulse = 0.50 + 0.25 * (sf * 0.16).sin();

    // Curious Researcher Male Cat inspecting the glowing lithium rock cores!
    let researcher_cat = render_cat(&CatSpec {
        x: 525.0,
        y: 1385.0,
        scale: 0.66,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Peaceful,
        accessory: CatAccessory::HardHat,
        frame: sf,
        phase: 2.0,
        walking: false,
        rim_light: Some("#6CE5B1"),
    });

    let mut world = String::with_capacity(5_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s12LiGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#6CE5B1" stop-opacity="0.78"/>
      <stop offset="50%" stop-color="#22B8CF" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#22B8CF" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Subtle Cool Teal Scientific Wash Over the Rock Core Tray -->
  <rect x="0" y="0" width="1080" height="1920" fill="#0A2E36" opacity="0.22"/>
  <ellipse cx="775" cy="1075" rx="235" ry="125" fill="url(#s12LiGlow)" opacity="{glow_pulse:.3}"/>

  <!-- Rotating Scientific Element Reticle Over Core Samples: Li & LTJ -->
  <g transform="translate(760,1065)">
    <g transform="rotate({scan_rot:.1})">
      <circle cx="0" cy="0" r="92" fill="none" stroke="#6CE5B1" stroke-width="3.5" stroke-dasharray="18 12" opacity="0.88"/>
    </g>
    <g transform="rotate({rev_rot:.1})">
      <circle cx="0" cy="0" r="64" fill="none" stroke="#99F6E4" stroke-width="2.5" stroke-dasharray="10 10" opacity="0.75"/>
    </g>
    <rect x="-34" y="-26" width="68" height="46" rx="10" fill="#0B1F24" opacity="0.90" stroke="#6CE5B1" stroke-width="3"/>
    <text x="0" y="9" text-anchor="middle" fill="#6CE5B1" font-family="{FONT_FAMILY}" font-weight="900" font-size="34">Li</text>
  </g>
"##,
        rev_rot = -scan_rot * 1.3,
    );

    // Rising shimmering turquoise-emerald mineral crystal sparkles off the core samples
    for i in 0..14 {
        let cyc = ((sf * 1.3 + i as f64 * 12.0) % 72.0) / 72.0;
        let sx = 610.0 + (i as f64 * 28.0) % 320.0 + (cyc * 6.0 + i as f64).sin() * 16.0;
        let sy = 1125.0 - cyc * 240.0;
        let op = interpolate(cyc, &[0.0, 0.25, 0.8, 1.0], &[0.0, 0.95, 0.7, 0.0]);
        let r = if i % 2 == 0 { 5.0 } else { 3.5 };
        let fill = if i % 3 == 0 { "#D1FAE5" } else { "#5EEAD4" };
        let _ = write!(
            world,
            r##"  <circle cx="{sx:.1}" cy="{sy:.1}" r="{r:.1}" fill="{fill}" opacity="{op:.3}"/>
"##
        );
    }

    world.push_str(&researcher_cat);
    world.push_str("</g>");

    let hud = format!(
        r##"<g>
  <g transform="translate(540,255) scale({lithium_pop:.4})">
    <rect x="-405" y="-62" width="810" height="132" rx="22" fill="#0D1920" opacity="0.90" stroke="#6CE5B1" stroke-width="5"/>
    <text x="0" y="-14" text-anchor="middle" fill="#6CE5B1" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="1.8">RISET BADAN GEOLOGI ESDM</text>
    <text x="0" y="40" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="39">LITIUM &amp; LOGAM TANAH JARANG</text>
  </g>
</g>"##
    );

    SceneFrame {
        bg_index: 6,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: cam_zoom as f32,
            pan_x: cam_pan_x as f32,
            pan_y: cam_pan_y as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}

/// Shot 13 (local 0..267, 8.9s): Poignant Golden-Hour Sunset Finale — Mochi Cat Family & 20 Tahun Luka Sidoarjo
fn build_shot13_sunset_finale(sf: f64, _fps: f64) -> SceneFrame {
    let camera_scale = interpolate(sf, &[0.0, 267.0], &[1.10, 1.01]);
    let pan_y = interpolate(sf, &[0.0, 267.0], &[-14.0, 10.0]);
    let closing_opacity = interpolate(sf, &[45.0, 95.0], &[0.0, 1.0]);

    let horizon_steam: [(f64, f64, f64); 3] = [(425.0, 0.0, 1.0), (885.0, 48.0, 0.85), (610.0, 96.0, 0.9)];
    let fireflies: [(f64, f64, f64); 9] = [
        (135.0, 640.0, 0.52),
        (340.0, 495.0, 0.40),
        (765.0, 540.0, 0.48),
        (925.0, 690.0, 0.36),
        (615.0, 385.0, 0.44),
        (215.0, 1265.0, 0.28),
        (465.0, 1340.0, 0.32),
        (780.0, 1295.0, 0.34),
        (910.0, 1465.0, 0.30),
    ];

    // Heartwarming Mochi Cat Family (Dad + Kitten + Mom) sitting closely on painted grassy tanggul crest
    let dad_cat = render_cat(&CatSpec {
        x: 148.0,
        y: 1322.0,
        scale: 0.96,
        flip_x: false,
        back_view: true,
        gender: CatGender::Male,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: false,
        rim_light: Some("#FFD98E"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: 234.0,
        y: 1356.0,
        scale: 0.54,
        flip_x: false,
        back_view: true,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 22.0,
        walking: false,
        rim_light: Some("#FFE7AD"),
    });
    let mom_cat = render_cat(&CatSpec {
        x: 320.0,
        y: 1352.0,
        scale: 0.88,
        flip_x: false,
        back_view: true,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 11.0,
        walking: false,
        rim_light: Some("#FFD98E"),
    });

    let shimmer_shift = (sf * 0.06).sin() * 18.0;
    let sun_pulse = 0.24 + 0.08 * (sf * 0.06).sin();

    let mut world = String::with_capacity(7_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s13HorizonSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFEAD4" stop-opacity="0.48"/>
      <stop offset="55%" stop-color="#F2C8A8" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#F2C8A8" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s13SunBloom" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF4BA" stop-opacity="0.72"/>
      <stop offset="48%" stop-color="#FF9B4A" stop-opacity="0.26"/>
      <stop offset="100%" stop-color="#FF9B4A" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s13Firefly" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFFBE0" stop-opacity="0.95"/>
      <stop offset="45%" stop-color="#FFD46B" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#FFD46B" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <circle cx="605" cy="825" r="340" fill="url(#s13SunBloom)" opacity="{sun_pulse:.3}"/>

  <g stroke="#FFE5A8" stroke-linecap="round" fill="none" opacity="0.42">
    <path d="M {s1:.1} 918 Q 595 912 {s1b:.1} 918" stroke-width="5"/>
    <path d="M {s2:.1} 965 Q 585 959 {s2b:.1} 965" stroke-width="4.5"/>
    <path d="M {s3:.1} 1025 Q 560 1019 {s3b:.1} 1025" stroke-width="4"/>
  </g>
"##,
        s1 = 485.0 + shimmer_shift,
        s1b = 710.0 + shimmer_shift,
        s2 = 505.0 - shimmer_shift * 0.8,
        s2b = 675.0 - shimmer_shift * 0.8,
        s3 = 460.0 + shimmer_shift * 0.6,
        s3b = 655.0 + shimmer_shift * 0.6,
    );

    for (idx, (sx, delay, s)) in horizon_steam.iter().enumerate() {
        let cycle = ((sf + delay) % 160.0) / 160.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[850.0, 560.0]);
        let x = sx + (cycle * PI * 2.0 + idx as f64).sin() * 24.0 + cycle * 35.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.45, 1.0, 1.65]) * s;
        let op = interpolate(cycle, &[0.0, 0.25, 0.78, 1.0], &[0.0, 0.75, 0.42, 0.0]);
        let _ = write!(
            world,
            r##"  <g transform="translate({x:.1},{y:.1}) scale({sc:.3})" opacity="{op:.3}">
    <circle cx="-18" cy="8" r="68" fill="url(#s13HorizonSteam)"/>
    <circle cx="22" cy="-10" r="76" fill="url(#s13HorizonSteam)"/>
  </g>
"##
        );
    }

    world.push_str(&dad_cat);
    world.push_str(&mom_cat);
    world.push_str(&kitten_cat);

    for (idx, (mx, my, speed)) in fireflies.iter().enumerate() {
        let x = (mx + sf * speed) % 1080.0;
        let y = my + (sf * 0.05 + idx as f64).sin() * 18.0;
        let pulse = 0.55 + 0.45 * (sf * 0.09 + idx as f64).sin();
        let _ = write!(
            world,
            r##"  <circle cx="{x:.1}" cy="{y:.1}" r="18" fill="url(#s13Firefly)" opacity="{pulse:.3}"/>
"##
        );
    }
    world.push_str("</g>");

    let hud = format!(
        r##"<g>
  <g transform="translate(540,255)" opacity="{closing_opacity:.3}">
    <text x="0" y="8" text-anchor="middle" fill="{INK}" opacity="0.68" font-family="{FONT_FAMILY}" font-weight="900" font-size="56" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round">LUMPUR LAPINDO</text>
    <text x="0" y="0" text-anchor="middle" fill="#FFF8E8" font-family="{FONT_FAMILY}" font-weight="900" font-size="56" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round" paint-order="stroke fill">LUMPUR LAPINDO</text>
    <rect x="-355" y="24" width="710" height="54" rx="16" fill="{INK}" opacity="0.84" stroke="{YELLOW}" stroke-width="4"/>
    <text x="0" y="61" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="800" font-size="26" letter-spacing="1.8">20 TAHUN LUKA SIDOARJO • 2006 – 2026</text>
  </g>
</g>"##
    );

    SceneFrame {
        bg_index: 10,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 920.0,
            zoom: camera_scale as f32,
            pan_x: 0.0,
            pan_y: pan_y as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}
