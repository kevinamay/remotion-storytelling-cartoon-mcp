use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 4 (local 0..788): Genap 20 Tahun Berlalu (29 Mei 2006 – 29 Mei 2026)
/// Tanggul rembes, krisis air bersih, ganti rugi belum tuntas, riset Litium & LTJ + Mochi Cat Family at Sunset
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    // Key spoken local frames inside Act 4 (DP-aligned to real waveform):
    // 11..113: 29 Mei 2026 -> genap 20 tahun
    // 217..249: tanggul masih rawan rembes, air sumur tercemar, menunggu hak ganti rugi
    // 525: potensi litium dan logam tanah jarang
    // 648..771: keadilan dan luka dua dekade warga Sidoarjo tak pernah selesai

    let camera_scale = interpolate(local_frame, &[0.0, 788.0], &[1.13, 1.01]);
    let pan_y = interpolate(local_frame, &[0.0, 788.0], &[-16.0, 12.0]);

    let years_pop = spring((local_frame - 35.0).max(0.0), fps, 13.0, 185.0, 1.0);
    let crisis_pop = spring((local_frame - 220.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let lithium_pop = spring((local_frame - 510.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let closing_opacity = interpolate(local_frame, &[640.0, 690.0], &[0.0, 1.0]);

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
        frame: local_frame,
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
        frame: local_frame,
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
        frame: local_frame,
        phase: 11.0,
        walking: false,
        rim_light: Some("#FFD98E"),
    });

    let shimmer_shift = (local_frame * 0.06).sin() * 18.0;
    let sun_pulse = 0.22 + 0.08 * (local_frame * 0.05).sin();

    let mut world = String::with_capacity(8_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s4HorizonSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFEAD4" stop-opacity="0.48"/>
      <stop offset="55%" stop-color="#F2C8A8" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#F2C8A8" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s4SunBloom" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF4BA" stop-opacity="0.72"/>
      <stop offset="48%" stop-color="#FF9B4A" stop-opacity="0.26"/>
      <stop offset="100%" stop-color="#FF9B4A" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s4Firefly" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFFBE0" stop-opacity="0.95"/>
      <stop offset="45%" stop-color="#FFD46B" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#FFD46B" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <circle cx="605" cy="825" r="340" fill="url(#s4SunBloom)" opacity="{sun_pulse:.3}"/>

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
        let cycle = ((local_frame + delay) % 160.0) / 160.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[850.0, 560.0]);
        let x = sx + (cycle * PI * 2.0 + idx as f64).sin() * 24.0 + cycle * 35.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.45, 1.0, 1.65]) * s;
        let op = interpolate(cycle, &[0.0, 0.25, 0.78, 1.0], &[0.0, 0.75, 0.42, 0.0]);
        let _ = write!(
            world,
            r##"  <g transform="translate({x:.1},{y:.1}) scale({sc:.3})" opacity="{op:.3}">
    <circle cx="-18" cy="8" r="68" fill="url(#s4HorizonSteam)"/>
    <circle cx="22" cy="-10" r="76" fill="url(#s4HorizonSteam)"/>
  </g>
"##
        );
    }

    world.push_str(&dad_cat);
    world.push_str(&mom_cat);
    world.push_str(&kitten_cat);

    for (idx, (mx, my, speed)) in fireflies.iter().enumerate() {
        let x = (mx + local_frame * speed) % 1080.0;
        let y = my + (local_frame * 0.05 + idx as f64).sin() * 18.0;
        let pulse = 0.55 + 0.45 * (local_frame * 0.09 + idx as f64).sin();
        let _ = write!(
            world,
            r##"  <circle cx="{x:.1}" cy="{y:.1}" r="18" fill="url(#s4Firefly)" opacity="{pulse:.3}"/>
"##
        );
    }

    world.push_str("</g>");

    // HUD Layer: Exact 2026 Factual Milestones (cleanly sequenced in upper dusk sky!)
    let mut hud = String::with_capacity(3200);
    hud.push_str("<g>");

    // 1. Genap 20 Tahun (local 35..235)
    if (35.0..235.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[205.0, 235.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(58,285) scale({years_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="104" stroke="{INK}" stroke-width="16" stroke-linejoin="round">20 TAHUN</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="104" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">20 TAHUN</text>
    <rect x="0" y="20" width="420" height="52" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="210" y="56" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26" letter-spacing="1.4">29 MEI 2006 – 29 MEI 2026</text>
  </g>
"##
        );
    }

    // 2. Krisis Air, Tanggul Rembes & Ganti Rugi Belum Tuntas (local 220..520)
    if (220.0..520.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[485.0, 520.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(1022,285) scale({crisis_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="end" fill="{INK}" opacity="0.8" font-family="{FONT_FAMILY}" font-weight="900" font-size="72" stroke="{INK}" stroke-width="14" stroke-linejoin="round">BELUM TUNTAS</text>
    <text x="0" y="0" text-anchor="end" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="72" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">BELUM TUNTAS</text>
    <rect x="-520" y="18" width="520" height="50" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="-260" y="52" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="23" letter-spacing="1">TANGGUL REMBES • KRISIS AIR • GANTI RUGI</text>
  </g>
"##
        );
    }

    // 3. Potensi Litium & Logam Tanah Jarang (local 510..650)
    if (510.0..650.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[620.0, 650.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,265) scale({lithium_pop:.4})" opacity="{op:.3}">
    <rect x="-385" y="-56" width="770" height="122" rx="20" fill="#141822" opacity="0.86" stroke="#6CE5B1" stroke-width="4.5"/>
    <text x="0" y="-12" text-anchor="middle" fill="#6CE5B1" font-family="{FONT_FAMILY}" font-weight="900" font-size="24" letter-spacing="1.6">RISET BADAN GEOLOGI ESDM</text>
    <text x="0" y="38" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="38">LITIUM &amp; LOGAM TANAH JARANG</text>
  </g>
"##
        );
    }

    // 4. Closing Documentary Title Card (local 640..788)
    if local_frame >= 640.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,255)" opacity="{closing_opacity:.3}">
    <text x="0" y="8" text-anchor="middle" fill="{INK}" opacity="0.68" font-family="{FONT_FAMILY}" font-weight="900" font-size="54" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round">LUMPUR LAPINDO</text>
    <text x="0" y="0" text-anchor="middle" fill="#FFF8E8" font-family="{FONT_FAMILY}" font-weight="900" font-size="54" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round" paint-order="stroke fill">LUMPUR LAPINDO</text>
    <rect x="-355" y="24" width="710" height="54" rx="16" fill="{INK}" opacity="0.84" stroke="{YELLOW}" stroke-width="4"/>
    <text x="0" y="61" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="800" font-size="26" letter-spacing="1.8">20 TAHUN LUKA SIDOARJO • 2006 – 2026</text>
  </g>
"##
        );
    }

    hud.push_str("</g>");

    SceneFrame {
        bg_index: 3,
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
