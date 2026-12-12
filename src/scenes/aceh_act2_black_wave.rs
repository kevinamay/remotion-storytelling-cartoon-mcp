use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 2: Dinding Air Hitam yang Menyapu Kota (08.42 – 09.15 WIB)
/// - Shot 03 (0..54%): Towering 30-meter black tsunami wave wall surging down the Rumoh Aceh lane!
/// - Shot 04 (54%..100%): Aftermath — Masjid Raya Baiturrahman standing intact amid ruins (~230.000 jiwa)
pub fn build_scene(local_frame: f64, scene_len: f64, fps: f64) -> SceneFrame {
    let split = (scene_len * 0.613).max(200.0);
    if local_frame < split {
        build_shot03_black_wave(local_frame, split, fps)
    } else {
        build_shot04_aftermath_mosque(local_frame - split, (scene_len - split).max(160.0), fps)
    }
}

/// Shot 03: Exact same Banda Aceh street (bg_index = 11) storm-darkened + colossal 30m black wave advancing!
fn build_shot03_black_wave(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.03, 1.15]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[16.0, -20.0]);
    let shake_amp = interpolate(sf, &[0.0, len * 0.35, len * 0.8, len], &[5.5, 13.5, 16.5, 11.0]);
    let shake_x = (sf * 3.2).sin() * shake_amp;
    let shake_y = (sf * 3.6).cos() * shake_amp * 0.72;

    let wave_prog = interpolate(sf, &[0.0, len], &[0.0, 1.0]);
    let wave_top_y = interpolate(wave_prog, &[0.0, 1.0], &[840.0, 390.0]);
    let flood_y = interpolate(wave_prog, &[0.0, 1.0], &[1520.0, 1210.0]);

    let stat_30m = spring((sf - len * 0.22).max(0.0), fps, 12.0, 200.0, 1.0);
    let times_pop = spring((sf - len * 0.52).max(0.0), fps, 12.0, 210.0, 1.0);

    // First-person narrator & family running urgently away from the surging black wall of water!
    let male_x = interpolate(sf, &[0.0, len], &[410.0, 215.0]);
    let female_x = interpolate(sf, &[0.0, len], &[675.0, 865.0]);
    let kit_x = interpolate(sf, &[0.0, len], &[545.0, 410.0]);

    let male_cat = render_cat(&CatSpec {
        x: male_x,
        y: 1690.0,
        scale: 1.04,
        flip_x: true,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: true,
        rim_light: Some("#B2C8D8"),
    });
    let female_cat = render_cat(&CatSpec {
        x: female_x,
        y: 1695.0,
        scale: 0.96,
        flip_x: false,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 10.0,
        walking: true,
        rim_light: Some("#B2C8D8"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: kit_x,
        y: 1720.0,
        scale: 0.64,
        flip_x: true,
        back_view: false,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 19.0,
        walking: true,
        rim_light: Some("#B2C8D8"),
    });

    let mut world = String::with_capacity(9_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <linearGradient id="a03StormGrade" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#141C24" stop-opacity="0.72"/>
      <stop offset="50%" stop-color="#1B232B" stop-opacity="0.52"/>
      <stop offset="100%" stop-color="#0E141A" stop-opacity="0.34"/>
    </linearGradient>
    <linearGradient id="a03WaveBody" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#273640"/>
      <stop offset="28%" stop-color="#152028"/>
      <stop offset="72%" stop-color="#0C1216"/>
      <stop offset="100%" stop-color="#1C1916"/>
    </linearGradient>
    <radialGradient id="a03Foam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#F2F7FA" stop-opacity="0.88"/>
      <stop offset="55%" stop-color="#B9CBD4" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#788C96" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Dark Stormy Atmosphere Grade Over the Banda Aceh Lane -->
  <rect x="-120" y="-120" width="1320" height="2160" fill="url(#a03StormGrade)"/>

  <!-- Colossal Advancing 30-Meter Ink-Black Tsunami Wall with Layered Wave Ridges -->
  <path d="M -120 {wt_l:.1}
           Q 160 {wt_c1:.1} 420 {wt_m:.1}
           Q 720 {wt_c2:.1} 1200 {wt_r:.1}
           L 1200 1620 L -120 1620 Z"
        fill="url(#a03WaveBody)" opacity="0.95"/>
  <!-- Mid-Wave Churning Water Ridge Highlights -->
  <path d="M -120 {wr1:.1} Q 220 {wr2:.1} 560 {wr3:.1} Q 880 {wr2:.1} 1200 {wr1:.1}"
        fill="none" stroke="#4D6878" stroke-width="18" opacity="0.48" stroke-linecap="round"/>
  <path d="M -120 {wr4:.1} Q 340 {wr5:.1} 680 {wr4:.1} Q 960 {wr5:.1} 1200 {wr4:.1}"
        fill="none" stroke="#364C59" stroke-width="14" opacity="0.42" stroke-linecap="round"/>
  <!-- Continuous Roaring White Cel-Shaded Surf Curl Along Wave Crest -->
  <path d="M -120 {wt_l:.1}
           Q 40 {wc_a:.1} 190 {wt_c1:.1}
           Q 310 {wc_b:.1} 450 {wt_m:.1}
           Q 610 {wc_a:.1} 760 {wt_c2:.1}
           Q 960 {wc_b:.1} 1200 {wt_r:.1}
           L 1200 {wc_bot_r:.1}
           Q 860 {wc_bot_m:.1} 540 {wc_bot_c:.1}
           Q 220 {wc_bot_m:.1} -120 {wc_bot_l:.1} Z"
        fill="#DCE8F0" opacity="0.88"/>
  <path d="M -120 {wt_l:.1}
           Q 40 {wc_a:.1} 190 {wt_c1:.1}
           Q 310 {wc_b:.1} 450 {wt_m:.1}
           Q 610 {wc_a:.1} 760 {wt_c2:.1}
           Q 960 {wc_b:.1} 1200 {wt_r:.1}"
        fill="none" stroke="#FFFFFF" stroke-width="12" stroke-linecap="round" opacity="0.92"/>
"##,
        wt_l = wave_top_y + 32.0 + (sf * 0.24).sin() * 14.0,
        wt_c1 = wave_top_y - 54.0 + (sf * 0.29).cos() * 16.0,
        wt_m = wave_top_y - 10.0 + (sf * 0.22).sin() * 14.0,
        wt_c2 = wave_top_y - 62.0 + (sf * 0.27 + 1.1).sin() * 16.0,
        wt_r = wave_top_y + 24.0 + (sf * 0.25).cos() * 15.0,
        wc_a = wave_top_y - 82.0 + (sf * 0.31).sin() * 14.0,
        wc_b = wave_top_y - 34.0 + (sf * 0.26).cos() * 14.0,
        wc_bot_l = wave_top_y + 92.0,
        wc_bot_m = wave_top_y + 42.0 + (sf * 0.28).sin() * 16.0,
        wc_bot_c = wave_top_y + 78.0 + (sf * 0.24).cos() * 14.0,
        wc_bot_r = wave_top_y + 84.0,
        wr1 = wave_top_y + 225.0,
        wr2 = wave_top_y + 175.0 + (sf * 0.21).sin() * 18.0,
        wr3 = wave_top_y + 245.0 + (sf * 0.25).cos() * 15.0,
        wr4 = wave_top_y + 410.0,
        wr5 = wave_top_y + 365.0 + (sf * 0.23).cos() * 16.0,
    );

    // Subtle blended sea-mist spray along crest (soft, low opacity so it never looks like dots)
    for i in 0..6 {
        let fx = 40.0 + i as f64 * 200.0 + (sf * 0.32 + i as f64).sin() * 28.0;
        let fy = wave_top_y - 38.0 + (sf * 0.35 + i as f64).cos() * 16.0;
        let _ = write!(
            world,
            r##"  <ellipse cx="{fx:.1}" cy="{fy:.1}" rx="155" ry="62" fill="url(#a03Foam)" opacity="0.45"/>
"##
        );
    }

    // Surging dark muddy turbulent front lip + tumbling wooden planks
    let _ = write!(
        world,
        r##"  <path d="M -120 {fy1:.1} Q 260 {fy2:.1} 580 {fy3:.1} Q 900 {fy4:.1} 1200 {fy1:.1} L 1200 1640 L -120 1640 Z"
        fill="#1F1C18" opacity="0.88"/>
"##,
        fy1 = flood_y,
        fy2 = flood_y - 26.0 + (sf * 0.36).sin() * 12.0,
        fy3 = flood_y + 10.0 + (sf * 0.31).cos() * 10.0,
        fy4 = flood_y - 22.0 + (sf * 0.39).sin() * 12.0,
    );

    // Churning debris timbers caught inside the rushing dark water
    for i in 0..6 {
        let dx = ((sf * 7.5 + i as f64 * 210.0) % 1260.0) - 90.0;
        let dy = flood_y + 35.0 + (i % 3) as f64 * 58.0 + (sf * 0.35 + i as f64).sin() * 16.0;
        let rot = (sf * 2.5 + i as f64 * 45.0) % 360.0;
        let _ = write!(
            world,
            r##"  <g transform="translate({dx:.1},{dy:.1}) rotate({rot:.1})">
    <rect x="-42" y="-7" width="84" height="14" rx="3" fill="#6E5239" stroke="{INK}" stroke-width="3.5"/>
  </g>
"##
        );
    }

    // Driving diagonal spray/rain streaks
    world.push_str(r##"  <g stroke="#CFE2EE" stroke-width="2.5" opacity="0.34" stroke-linecap="round">"##);
    for i in 0..16 {
        let rx = ((i as f64 * 83.0 + sf * 19.0) % 1240.0) - 80.0;
        let ry = ((i as f64 * 137.0 + sf * 38.0) % 1980.0) - 40.0;
        let _ = write!(
            world,
            r##"    <line x1="{rx:.1}" y1="{ry:.1}" x2="{x2:.1}" y2="{y2:.1}"/>
"##,
            x2 = rx - 22.0,
            y2 = ry + 64.0,
        );
    }
    world.push_str("  </g>\n");

    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str(&kitten_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if sf >= len * 0.22 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,210) scale({stat_30m:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.86" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round">~30 METER</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">~30 METER</text>
    <rect x="-255" y="18" width="510" height="52" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="53" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26" letter-spacing="1.4">DINDING AIR HITAM MENYAPU KOTA</text>
  </g>
"##
        );
    }
    if sf >= len * 0.52 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,368) scale({times_pop:.4})">
    <rect x="-330" y="-28" width="660" height="56" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="9" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="1.4">3 GELOMBANG: 08.42 • 08.53 • 09.15 WIB</text>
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
            tilt_deg: ((sf * 1.4).sin() * 0.7) as f32,
        },
        world_svg: world,
        hud_svg: hud,
    }
}

/// Shot 04: Masjid Raya Baiturrahman standing intact amid muddy ruins (bg_index = 12) + ~230.000 Korban Jiwa!
fn build_shot04_aftermath_mosque(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.02, 1.11]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[18.0, -16.0]);

    let mosque_pop = spring((sf - 10.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let tolls_start = len * 0.48;
    let tolls_pop = spring((sf - tolls_start).max(0.0), fps, 12.0, 200.0, 1.0);

    // Lone survivor narrator Mochi Cat standing on the muddy embankment looking toward Masjid Raya Baiturrahman
    let narrator_cat = render_cat(&CatSpec {
        x: 245.0,
        y: 1695.0,
        scale: 1.02,
        flip_x: false,
        back_view: true,
        gender: CatGender::Male,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: false,
        rim_light: Some("#F2DFBE"),
    });

    let mut world = String::with_capacity(4_500);
    world.push_str(
        r##"<g>
  <defs>
    <radialGradient id="a04Mist" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#E6DDD0" stop-opacity="0.34"/>
      <stop offset="65%" stop-color="#B5ACA0" stop-opacity="0.14"/>
      <stop offset="100%" stop-color="#9A9185" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="a04LightBeam" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF0C4" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#FFF0C4" stop-opacity="0"/>
    </linearGradient>
  </defs>

  <!-- Soft Solemn Golden Shaft Above Masjid Raya Baiturrahman -->
  <polygon points="610,160 350,1040 730,1040 830,180" fill="url(#a04LightBeam)" opacity="0.68"/>
"##,
    );

    // Slow drifting aftermath mist across the muddy ruins
    for i in 0..4 {
        let cyc = ((sf * 0.55 + i as f64 * 45.0) % 180.0) / 180.0;
        let mx = interpolate(cyc, &[0.0, 1.0], &[-120.0, 1220.0]);
        let my = 1040.0 + (i as f64 * 75.0) + (cyc * PI * 2.0).sin() * 18.0;
        let _ = write!(
            world,
            r##"  <ellipse cx="{mx:.1}" cy="{my:.1}" rx="280" ry="95" fill="url(#a04Mist)"/>
"##
        );
    }

    world.push_str(&narrator_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if sf < tolls_start + 18.0 {
        let fade_out = interpolate(sf, &[tolls_start - 10.0, tolls_start + 14.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,152) scale({mosque_pop:.4})" opacity="{fade_out:.3}">
    <rect x="-335" y="-34" width="670" height="84" rx="20" fill="#000000" opacity="0.46"/>
    <rect x="-335" y="-42" width="670" height="84" rx="20" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="29" letter-spacing="1.6">MASJID RAYA BAITURRAHMAN</text>
    <text x="0" y="29" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="22" letter-spacing="1.4">TETAP BERDIRI DI TENGAH KEHANCURAN</text>
  </g>
"##
        );
    }
    if sf >= tolls_start {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,215) scale({tolls_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.86" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" stroke="{INK}" stroke-width="16" stroke-linejoin="round">~230.000 JIWA</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">~230.000 JIWA</text>
    <rect x="-365" y="18" width="730" height="54" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="53" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="23" letter-spacing="1.0">~170.000 DI ACEH • 14 NEGARA SAMUDRA HINDIA</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 12,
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
