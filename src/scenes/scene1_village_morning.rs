use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 1 (local 0..1139): 3 distinct cinematic shots synced to every story beat:
/// - Shot 01 (0..246): Maret 2006 — Peaceful Porong, Sidoarjo morning + distant drilling tower starting up
/// - Shot 02 (246..748): Sumur Banjar Panji-1 cutaway — 8.500 kaki casing warning ignored -> drilled to 9.297 kaki
/// - Shot 03 (748..1139): Night May 29, 2006 — Gas well kick & violent hot mud blowout 150 m from the well!
pub fn build_scene(frame: f64, fps: f64) -> SceneFrame {
    if frame < 246.0 {
        build_shot01_porong_morning(frame, fps)
    } else if frame < 748.0 {
        build_shot02_drilling_cutaway(frame - 246.0, fps)
    } else {
        build_shot03_night_blowout(frame - 748.0, fps)
    }
}

/// Shot 01 (local 0..246, 8.2s): "Maret 2006. Di Porong, Sidoarjo, pengeboran gas Sumur Banjar Panji Satu dimulai."
fn build_shot01_porong_morning(sf: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, 246.0], &[1.02, 1.09]);
    let cam_pan_x = interpolate(sf, &[0.0, 246.0], &[14.0, -14.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 246.0], &[10.0, -10.0]);

    let badge_pop = spring((sf - 6.0).max(0.0), fps, 13.0, 190.0, 1.0);

    // Male Farmer Cat & Female Villager Cat walking peacefully together along the dry dirt village path!
    let male_x = interpolate(sf, &[0.0, 246.0], &[105.0, 265.0]);
    let female_x = interpolate(sf, &[0.0, 246.0], &[255.0, 415.0]);
    let male_cat = render_cat(&CatSpec {
        x: male_x,
        y: 1690.0,
        scale: 1.00,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Peaceful,
        accessory: CatAccessory::CapingAndSarong,
        frame: sf,
        phase: 0.0,
        walking: true,
        rim_light: Some("#FFF2B8"),
    });
    let female_cat = render_cat(&CatSpec {
        x: female_x,
        y: 1655.0,
        scale: 0.92,
        flip_x: false,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Peaceful,
        accessory: CatAccessory::RibbonAndBasket,
        frame: sf,
        phase: 15.0,
        walking: true,
        rim_light: Some("#FFF2B8"),
    });

    // Gliding morning birds across the sunlit valley sky
    let bird1_x = 120.0 + sf * 3.1;
    let bird1_y = 430.0 + (sf * 0.08).sin() * 16.0;
    let wing1 = (sf * 0.35).sin() * 12.0;
    let bird2_x = 40.0 + sf * 2.6;
    let bird2_y = 485.0 + (sf * 0.09 + 1.4).cos() * 14.0;
    let wing2 = (sf * 0.38 + 1.2).sin() * 10.0;

    let sun_pulse = 0.28 + 0.08 * (sf * 0.08).sin();

    let world = format!(
        r##"<g>
  <defs>
    <radialGradient id="s01SunGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF7C8" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="#FFD478" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#FFD478" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s01Ray" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF5C4" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#FFF5C4" stop-opacity="0"/>
    </linearGradient>
  </defs>

  <!-- Warm Morning Sunbeams -->
  <circle cx="820" cy="340" r="290" fill="url(#s01SunGlow)" opacity="{sun_pulse:.3}"/>
  <polygon points="780,260 440,1220 620,1220 930,310" fill="url(#s01Ray)"/>
  <polygon points="620,280 280,1180 420,1180 740,320" fill="url(#s01Ray)" opacity="0.7"/>

  <!-- Gliding Morning Birds -->
  <g fill="none" stroke="#2B2420" stroke-width="3.5" stroke-linecap="round" opacity="0.72">
    <path d="M {b1x1:.1} {b1y1:.1} Q {b1xm:.1} {b1ym:.1} {b1x2:.1} {b1y2:.1} Q {b1xm2:.1} {b1ym:.1} {b1x3:.1} {b1y1:.1}"/>
    <path d="M {b2x1:.1} {b2y1:.1} Q {b2xm:.1} {b2ym:.1} {b2x2:.1} {b2y2:.1} Q {b2xm2:.1} {b2ym:.1} {b2x3:.1} {b2y1:.1}"/>
  </g>

  <!-- Walking Mochi Cat Villagers -->
  {male_cat}
  {female_cat}
</g>"##,
        b1x1 = bird1_x - 18.0,
        b1xm = bird1_x - 8.0,
        b1x2 = bird1_x,
        b1xm2 = bird1_x + 8.0,
        b1x3 = bird1_x + 18.0,
        b1y1 = bird1_y + wing1,
        b1ym = bird1_y - 9.0,
        b1y2 = bird1_y,
        b2x1 = bird2_x - 14.0,
        b2xm = bird2_x - 6.0,
        b2x2 = bird2_x,
        b2xm2 = bird2_x + 6.0,
        b2x3 = bird2_x + 14.0,
        b2y1 = bird2_y + wing2,
        b2ym = bird2_y - 7.0,
        b2y2 = bird2_y,
    );

    let hud = format!(
        r##"<g>
  <g transform="translate(540,148) scale({badge_pop:.4})">
    <rect x="-325" y="-34" width="650" height="84" rx="20" fill="#000000" opacity="0.42"/>
    <rect x="-325" y="-42" width="650" height="84" rx="20" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="30" letter-spacing="1.8">MARET 2006 • PORONG, SIDOARJO</text>
    <text x="0" y="29" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="22" letter-spacing="1.5">AWAL PENGEBORAN SUMUR BANJAR PANJI-1</text>
  </g>
</g>"##
    );

    SceneFrame {
        bg_index: 0,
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

/// Shot 02 (local 0..502, 16.7s): Casing warning at 8.500 kaki ignored -> drilled to 9.297 kaki without casing!
fn build_shot02_drilling_cutaway(sf: f64, fps: f64) -> SceneFrame {
    // Key local frames inside Shot 02:
    // 109..169: casing / 8.500 kaki
    // 248: Tapi peringatan itu diabaikan
    // 402..465: menembus >9.200 kaki tanpa pelindung
    let drill_depth_y = interpolate(
        sf,
        &[0.0, 150.0, 260.0, 415.0, 502.0],
        &[760.0, 1140.0, 1160.0, 1345.0, 1375.0],
    );
    let warn_8500_pop = spring((sf - 95.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let danger_9297_pop = spring((sf - 365.0).max(0.0), fps, 12.0, 210.0, 1.0);

    let cam_zoom = interpolate(sf, &[0.0, 250.0, 502.0], &[1.02, 1.06, 1.10]);
    let cam_pan_y = interpolate(sf, &[0.0, 250.0, 502.0], &[22.0, -8.0, -28.0]);
    let shake_amp = if sf < 385.0 {
        0.0
    } else {
        interpolate(sf, &[385.0, 502.0], &[0.5, 4.2])
    };
    let shake_x = (sf * 2.8).sin() * shake_amp;
    let shake_y = (sf * 3.1).cos() * shake_amp * 0.7;

    let cavern_glow = 0.35 + 0.35 * ((sf * 0.25).sin().abs()) + interpolate(sf, &[350.0, 502.0], &[0.0, 0.30]);
    let beacon_op = 0.35 + 0.65 * ((sf * 0.32).sin().abs());

    // Male Rig-Worker Cat frantically warning near rig; Female Villager Cat worried near houses
    let worker_cat = render_cat(&CatSpec {
        x: 138.0,
        y: 538.0,
        scale: 0.72,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if sf >= 380.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::HardHat,
        frame: sf,
        phase: 3.0,
        walking: false,
        rim_light: Some("#C4E2FF"),
    });
    let villager_cat = render_cat(&CatSpec {
        x: 685.0,
        y: 544.0,
        scale: 0.60,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::RibbonAndBasket,
        frame: sf,
        phase: 19.0,
        walking: false,
        rim_light: Some("#E8F2FF"),
    });

    let world = format!(
        r##"<g>
  <defs>
    <radialGradient id="s02CavernPulse" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFB648" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="#FF5E1A" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#FF5E1A" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <circle cx="388" cy="108" r="26" fill="#FF3B30" opacity="{b_glow:.2}"/>
  <circle cx="388" cy="108" r="7" fill="#FF857D"/>

  {worker_cat}
  {villager_cat}

  <ellipse cx="540" cy="1490" rx="390" ry="200" fill="url(#s02CavernPulse)" opacity="{cavern_glow:.3}"/>

  <!-- Animated Steel Drill Descending Past 8.500 kaki to 9.297 kaki -->
  <line x1="532" y1="538" x2="532" y2="{drill_depth_y:.1}" stroke="#CFD6DE" stroke-width="9" stroke-linecap="round"/>
  <polygon points="522,{bt1:.1} 542,{bt1:.1} 532,{bt2:.1}" fill="#FBC50F" stroke="{INK}" stroke-width="3"/>

  <!-- Red Dashed 8.500 kaki Casing Warning Line -->
  <g opacity="{warn_8500_pop:.3}">
    <line x1="100" y1="1140" x2="980" y2="1140" stroke="#FF5238" stroke-width="4.5" stroke-dasharray="16 12" opacity="0.88"/>
  </g>

  <g transform="translate(325,{gas_y:.1})">
    <circle cx="0" cy="0" r="50" fill="{YELLOW}" stroke="{INK}" stroke-width="6" opacity="0.95"/>
    <text x="0" y="12" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="32">GAS</text>
  </g>
  <g transform="translate(755,{h2o_y:.1})">
    <circle cx="0" cy="0" r="46" fill="#FF7B29" stroke="{INK}" stroke-width="6" opacity="0.95"/>
    <text x="0" y="11" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26">H₂O</text>
  </g>

  <g transform="translate(645,715)">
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
</g>"##,
        b_glow = beacon_op * 0.55,
        bt1 = drill_depth_y - 4.0,
        bt2 = drill_depth_y + 20.0,
        gas_y = 1445.0 + (sf * 0.2).sin() * 9.0,
        h2o_y = 1460.0 + (sf * 0.22).cos() * 9.0,
    );

    let mut hud = format!(
        r##"<g>
  <g transform="translate(755,126)">
    <rect x="-278" y="-34" width="556" height="82" rx="18" fill="#000000" opacity="0.48"/>
    <rect x="-278" y="-42" width="556" height="82" rx="18" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.4">SUMUR BANJAR PANJI-1</text>
    <text x="0" y="27" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="21" letter-spacing="1.6">PENGEBORAN TANPA PIPA PENGAMAN</text>
  </g>
"##
    );

    if (95.0..375.0).contains(&sf) {
        let op = interpolate(sf, &[345.0, 375.0], &[1.0, 0.0]);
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

    if sf >= 365.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(104,925) scale({danger_9297_pop:.4})">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="14" stroke-linejoin="round">9.297 KAKI</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">9.297 KAKI</text>
    <rect x="0" y="16" width="286" height="48" rx="12" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="143" y="49" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="25">TANPA CASING!</text>
  </g>
"##
        );
    }

    hud.push_str("</g>");

    SceneFrame {
        bg_index: 1,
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

/// Shot 03 (local 0..391, 13.0s): Night May 29, 2006 — Well kick & violent hot mud eruption 150 m from well!
fn build_shot03_night_blowout(sf: f64, fps: f64) -> SceneFrame {
    // Key local frames inside Shot 03:
    // 57: letupan gas bawah tanah
    // 178: malam 29 Mei 2006
    // 235: lumpur panas menyembur -> 306: 150 meter dari sumur
    let cam_zoom = interpolate(sf, &[0.0, 210.0, 391.0], &[1.02, 1.07, 1.14]);
    let cam_pan_y = interpolate(sf, &[0.0, 391.0], &[16.0, -18.0]);
    let shake_amp = interpolate(sf, &[0.0, 55.0, 225.0, 391.0], &[1.5, 9.5, 14.5, 10.5]);
    let shake_x = (sf * 2.9).sin() * shake_amp;
    let shake_y = (sf * 3.3).cos() * shake_amp * 0.75;

    let geyser_power = interpolate(sf, &[35.0, 235.0], &[0.35, 1.0]);
    let date_pop = spring((sf - 170.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let flash_op = interpolate(sf, &[48.0, 62.0, 95.0], &[0.0, 0.45, 0.0]);

    // Both Mochi Cats running away in shock along the foreground levee path!
    let worker_x = interpolate(sf, &[0.0, 391.0], &[360.0, 145.0]);
    let villager_x = interpolate(sf, &[0.0, 391.0], &[720.0, 915.0]);
    let worker_cat = render_cat(&CatSpec {
        x: worker_x,
        y: 1685.0,
        scale: 1.04,
        flip_x: true,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::HardHat,
        frame: sf,
        phase: 2.0,
        walking: true,
        rim_light: Some("#FFB968"),
    });
    let villager_cat = render_cat(&CatSpec {
        x: villager_x,
        y: 1695.0,
        scale: 0.98,
        flip_x: false,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 14.0,
        walking: true,
        rim_light: Some("#FFB968"),
    });

    let mut world = String::with_capacity(8_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s03Steam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF0D4" stop-opacity="0.65"/>
      <stop offset="55%" stop-color="#C9BEB4" stop-opacity="0.32"/>
      <stop offset="100%" stop-color="#9A918A" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s03Flare" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFAA3B" stop-opacity="0.72"/>
      <stop offset="55%" stop-color="#FF551A" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#FF551A" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Pulsing Orange Fissure Glow at Eruption Crater -->
  <ellipse cx="525" cy="1190" rx="280" ry="120" fill="url(#s03Flare)" opacity="{f_glow:.3}"/>
"##,
        f_glow = 0.45 + 0.35 * (sf * 0.32).sin().abs() * geyser_power,
    );

    // Rising illuminated night steam plumes from the erupting paddy field
    let plumes: [(f64, f64, f64); 6] = [
        (-70.0, 0.0, 125.0),
        (30.0, 14.0, 150.0),
        (95.0, 28.0, 120.0),
        (-25.0, 42.0, 145.0),
        (55.0, 56.0, 132.0),
        (0.0, 70.0, 165.0),
    ];
    for (idx, (sx, delay, size)) in plumes.iter().enumerate() {
        let cycle = ((sf * 1.15 + delay) % 80.0) / 80.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[1180.0, 440.0]);
        let x = 525.0 + sx + (cycle * PI * 2.0 + idx as f64).sin() * 44.0 + cycle * 65.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.45, 1.0, 1.7]) * geyser_power;
        let op = interpolate(cycle, &[0.0, 0.18, 0.72, 1.0], &[0.0, 0.85, 0.48, 0.0]);
        let _ = write!(
            world,
            r##"  <g transform="translate({x:.1},{y:.1}) scale({sc:.3})" opacity="{op:.3}">
    <circle cx="-22" cy="10" r="{r1:.1}" fill="url(#s03Steam)"/>
    <circle cx="24" cy="-8" r="{r2:.1}" fill="url(#s03Steam)"/>
  </g>
"##,
            r1 = size * 0.70,
            r2 = size * 0.82,
        );
    }

    // Flying hot mud droplets & glowing sparks spraying upward from crater
    for i in 0..10 {
        let cycle = ((sf * 1.8 + i as f64 * 11.0) % 52.0) / 52.0;
        let angle = -PI * 0.5 + ((i as f64 - 4.5) * 0.19);
        let speed = 260.0 + (i % 3) as f64 * 75.0;
        let dx = angle.cos() * speed * cycle;
        let dy = angle.sin() * speed * cycle + 240.0 * cycle * cycle;
        let x = 525.0 + dx;
        let y = 1130.0 + dy;
        let op = interpolate(cycle, &[0.0, 0.15, 0.85, 1.0], &[0.0, 0.92, 0.8, 0.0]) * geyser_power;
        let fill = if i % 3 == 0 { "#FFCC70" } else { "#4D3E33" };
        let r = if i % 3 == 0 { 6.0 } else { 9.0 };
        let _ = write!(
            world,
            r##"  <circle cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{fill}" opacity="{op:.3}"/>
"##
        );
    }

    // Distance marker arrow between Oil Rig (x=280) and Eruption (x=525)
    let dist_op = interpolate(sf, &[280.0, 310.0], &[0.0, 1.0]);
    if dist_op > 0.01 {
        let _ = write!(
            world,
            r##"  <g opacity="{dist_op:.3}">
    <line x1="275" y1="955" x2="525" y2="1125" stroke="{YELLOW}" stroke-width="6" stroke-dasharray="14 10"/>
    <circle cx="275" cy="955" r="10" fill="{YELLOW}" stroke="{INK}" stroke-width="3"/>
    <circle cx="525" cy="1125" r="10" fill="#FF4B3A" stroke="{INK}" stroke-width="3"/>
  </g>
"##
        );
    }

    world.push_str(&worker_cat);
    world.push_str(&villager_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if flash_op > 0.01 {
        let _ = write!(
            hud,
            r##"  <rect x="0" y="0" width="1080" height="1920" fill="#FFD28A" opacity="{flash_op:.3}"/>
"##
        );
    }
    if sf >= 170.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,210) scale({date_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="82" stroke="{INK}" stroke-width="15" stroke-linejoin="round">29 MEI 2006</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="82" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">29 MEI 2006</text>
    <rect x="-265" y="18" width="530" height="52" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="53" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26" letter-spacing="1.2">SEMBURAN 150 m DARI SUMUR BJP-1</text>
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
