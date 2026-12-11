use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 2 (local 0..811): 3 distinct cinematic shots synced to every story beat:
/// - Shot 04 (0..221): "Awalnya dikira kecil. Ternyata semburannya memutus Tol Surabaya Gempol."
/// - Shot 05 (221..411): "Perlahan, tiga kecamatan tenggelam. Porong, Tanggulangin, dan Jabon."
/// - Shot 06 (411..811): "Rumah, pabrik, tempat ibadah, 23 sekolah... 60.000+ warga mengungsi & >20 korban jiwa."
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    if local_frame < 221.0 {
        build_shot04_broken_toll(local_frame, fps)
    } else if local_frame < 411.0 {
        build_shot05_mud_volcano(local_frame - 221.0, fps)
    } else {
        build_shot06_flooded_evacuation(local_frame - 411.0, fps)
    }
}

/// Shot 04 (local 0..221, 7.4s): Broken Submerged Tol Surabaya-Gempol
fn build_shot04_broken_toll(sf: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, 221.0], &[1.02, 1.12]);
    let cam_pan_x = interpolate(sf, &[0.0, 221.0], &[12.0, -16.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 221.0], &[12.0, -12.0]);
    let shake_amp = interpolate(sf, &[0.0, 110.0, 221.0], &[1.0, 3.5, 5.5]);
    let shake_x = (sf * 2.1).sin() * shake_amp;
    let shake_y = (sf * 2.6).cos() * shake_amp * 0.6;

    let tol_pop = spring((sf - 140.0).max(0.0), fps, 12.0, 210.0, 1.0);
    let ripple_shift = (sf * 0.09).sin() * 20.0;

    // Shocked Mochi Cats watching the toll highway collapse into the mud
    let male_cat = render_cat(&CatSpec {
        x: 205.0,
        y: 1655.0,
        scale: 1.06,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if sf > 120.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 5.0,
        walking: false,
        rim_light: Some("#D6DEE6"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 875.0,
        y: 1665.0,
        scale: 1.00,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: if sf > 120.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 21.0,
        walking: false,
        rim_light: Some("#DCE3EB"),
    });

    let world = format!(
        r##"<g>
  <defs>
    <radialGradient id="s04Mist" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#E8EDF2" stop-opacity="0.34"/>
      <stop offset="100%" stop-color="#C8D1DC" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <ellipse cx="{mist_x:.1}" cy="780" rx="360" ry="95" fill="url(#s04Mist)"/>
  <!-- Surging Animated Mud Waves Around the Broken Toll Bridge -->
  <g stroke="#DFD5C8" stroke-linecap="round" fill="none" opacity="0.40">
    <path d="M {r1:.1} 1230 Q 430 1222 {r1b:.1} 1230" stroke-width="5"/>
    <path d="M {r2:.1} 1355 Q 520 1347 {r2b:.1} 1355" stroke-width="4.5"/>
    <path d="M {r3:.1} 1120 Q 640 1114 {r3b:.1} 1120" stroke-width="4"/>
  </g>
  {male_cat}
  {female_cat}
</g>"##,
        mist_x = (sf * 1.4) % 1200.0 - 100.0,
        r1 = 260.0 + ripple_shift,
        r1b = 580.0 + ripple_shift,
        r2 = 360.0 - ripple_shift * 0.85,
        r2b = 690.0 - ripple_shift * 0.85,
        r3 = 460.0 + ripple_shift * 0.7,
        r3b = 810.0 + ripple_shift * 0.7,
    );

    let mut hud = String::with_capacity(1024);
    hud.push_str("<g>");
    if sf >= 140.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,245) rotate(-1.2) scale({tol_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="68" stroke="{INK}" stroke-width="14" stroke-linejoin="round">TOL SURABAYA–GEMPOL</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="68" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">TOL SURABAYA–GEMPOL</text>
    <rect x="-220" y="18" width="440" height="54" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="54" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="28" letter-spacing="2">PUTUS &amp; TENGGELAM</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 3,
        camera: CameraTransform {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: cam_zoom as f32,
            pan_x: (cam_pan_x + shake_x) as f32,
            pan_y: (cam_pan_y + shake_y) as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}

/// Shot 05 (local 0..190, 6.3s): Boiling Mud Volcano Swallowing 3 Districts (Porong, Tanggulangin, Jabon)
fn build_shot05_mud_volcano(sf: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, 190.0], &[1.02, 1.14]);
    let cam_pan_y = interpolate(sf, &[0.0, 190.0], &[14.0, -22.0]);
    let shake_amp = interpolate(sf, &[0.0, 190.0], &[3.5, 8.5]);
    let shake_x = (sf * 2.1).sin() * shake_amp;
    let shake_y = (sf * 2.5).cos() * shake_amp * 0.7;

    let kec_pop = spring((sf - 32.0).max(0.0), fps, 12.0, 210.0, 1.0);
    let heat_glow = interpolate(sf, &[0.0, 190.0], &[0.32, 0.72]);

    let male_cat = render_cat(&CatSpec {
        x: 205.0,
        y: 1645.0,
        scale: 1.08,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 5.0,
        walking: false,
        rim_light: Some("#FFB468"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 865.0,
        y: 1650.0,
        scale: 1.02,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Shocked,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 23.0,
        walking: false,
        rim_light: Some("#FFC278"),
    });

    let mut world = String::with_capacity(8_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s05VolSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF5E6" stop-opacity="0.60"/>
      <stop offset="52%" stop-color="#E3D4C3" stop-opacity="0.30"/>
      <stop offset="100%" stop-color="#C9B7A3" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s05CraterHeat" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FF7F24" stop-opacity="0.55"/>
      <stop offset="55%" stop-color="#FF551A" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#FF551A" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <ellipse cx="540" cy="915" rx="345" ry="135" fill="url(#s05CraterHeat)" opacity="{heat_glow:.3}"/>
"##
    );

    for ring_i in 0..3 {
        let t = ((sf + (ring_i as f64) * 24.0) % 72.0) / 72.0;
        let rx = interpolate(t, &[0.0, 1.0], &[45.0, 275.0]);
        let ry = interpolate(t, &[0.0, 1.0], &[16.0, 76.0]);
        let op = interpolate(t, &[0.0, 0.2, 0.8, 1.0], &[0.0, 0.48, 0.24, 0.0]);
        let _ = write!(
            world,
            r##"  <ellipse cx="540" cy="920" rx="{rx:.1}" ry="{ry:.1}" fill="none" stroke="#E5D3BE" stroke-width="4" opacity="{op:.3}"/>
"##
        );
    }

    let bubbles: [(f64, f64, f64, f64); 5] = [
        (465.0, 915.0, 0.0, 26.0),
        (605.0, 938.0, 14.0, 30.0),
        (535.0, 898.0, 29.0, 24.0),
        (495.0, 955.0, 41.0, 22.0),
        (638.0, 912.0, 9.0, 20.0),
    ];
    for (bx, by, phase, max_r) in bubbles {
        let t = ((sf + phase) % 38.0) / 38.0;
        let r = if t < 0.72 {
            interpolate(t, &[0.0, 0.72], &[5.0, max_r])
        } else {
            interpolate(t, &[0.72, 1.0], &[max_r, max_r * 1.3])
        };
        let op = if t < 0.74 {
            0.80
        } else {
            interpolate(t, &[0.74, 1.0], &[0.65, 0.0])
        };
        if t < 0.72 {
            let _ = write!(
                world,
                r##"  <g opacity="{op:.3}">
    <ellipse cx="{bx:.1}" cy="{by:.1}" rx="{r:.1}" ry="{ry:.1}" fill="#6B5C50" stroke="#2D241E" stroke-width="3"/>
    <ellipse cx="{hx:.1}" cy="{hy:.1}" rx="{hr:.1}" ry="{hry:.1}" fill="#DFCBB5" opacity="0.65"/>
  </g>
"##,
                ry = r * 0.65,
                hx = bx - r * 0.25,
                hy = by - r * 0.2,
                hr = r * 0.3,
                hry = r * 0.16,
            );
        } else {
            let _ = write!(
                world,
                r##"  <ellipse cx="{bx:.1}" cy="{by:.1}" rx="{r:.1}" ry="{ry:.1}" fill="none" stroke="#E2D0BC" stroke-width="3.5" opacity="{op:.3}"/>
"##,
                ry = r * 0.55,
            );
        }
    }

    let steam_wisps: [(f64, f64, f64); 6] = [
        (-85.0, 0.0, 145.0),
        (25.0, 15.0, 175.0),
        (110.0, 30.0, 138.0),
        (-35.0, 45.0, 165.0),
        (65.0, 60.0, 152.0),
        (-10.0, 75.0, 190.0),
    ];
    for (idx, (sx, delay, size)) in steam_wisps.iter().enumerate() {
        let cycle = ((sf + delay) % 90.0) / 90.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[900.0, 175.0]);
        let x = 540.0 + sx + (cycle * PI * 2.0 + idx as f64).sin() * 52.0 + cycle * 48.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.45, 1.05, 1.75]);
        let op = interpolate(cycle, &[0.0, 0.18, 0.7, 1.0], &[0.0, 0.85, 0.45, 0.0]);
        let _ = write!(
            world,
            r##"  <g transform="translate({x:.1},{y:.1}) scale({sc:.3})" opacity="{op:.3}">
    <circle cx="-26" cy="14" r="{r1:.1}" fill="url(#s05VolSteam)"/>
    <circle cx="28" cy="-8" r="{r2:.1}" fill="url(#s05VolSteam)"/>
  </g>
"##,
            r1 = size * 0.72,
            r2 = size * 0.84,
        );
    }

    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(1200);
    hud.push_str("<g>");
    if sf >= 32.0 {
        let p1 = if sf >= 95.0 { YELLOW } else { "#FFFFFF" };
        let p2 = if sf >= 122.0 { YELLOW } else { "#FFFFFF" };
        let p3 = if sf >= 150.0 { YELLOW } else { "#FFFFFF" };
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,265) scale({kec_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="88" stroke="{INK}" stroke-width="16" stroke-linejoin="round">3 KECAMATAN</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="88" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">3 KECAMATAN</text>
    <rect x="-335" y="20" width="670" height="56" rx="16" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="-210" y="57" text-anchor="middle" fill="{p1}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">PORONG</text>
    <text x="0" y="57" text-anchor="middle" fill="{p2}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">• TANGGULANGIN •</text>
    <text x="220" y="57" text-anchor="middle" fill="{p3}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">JABON</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 4,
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

/// Shot 06 (local 0..400, 13.3s): Flooded Village, 23 Schools & 60.000+ Citizens Evacuating in Rain!
fn build_shot06_flooded_evacuation(sf: f64, fps: f64) -> SceneFrame {
    // Key local frames inside Shot 06:
    // 121: 23 sekolah hilang ditelan lumpur
    // 221: 60.000+ warga kehilangan tempat tinggal & >20 nyawa
    let cam_zoom = interpolate(sf, &[0.0, 400.0], &[1.02, 1.11]);
    let cam_pan_x = interpolate(sf, &[0.0, 400.0], &[18.0, -18.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 400.0], &[8.0, -14.0]);

    let sek_pop = spring((sf - 108.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let warga_pop = spring((sf - 208.0).max(0.0), fps, 12.0, 200.0, 1.0);

    // Mochi Cat Family (Dad + Kitten + Mom) actively walking/evacuating left-to-right along the muddy road embankment!
    let base_walk_x = interpolate(sf, &[0.0, 400.0], &[140.0, 620.0]);
    let dad_cat = render_cat(&CatSpec {
        x: base_walk_x + 175.0,
        y: 1660.0,
        scale: 1.00,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: true,
        rim_light: Some("#D6DEE8"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: base_walk_x + 82.0,
        y: 1705.0,
        scale: 0.56,
        flip_x: false,
        back_view: false,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 9.0,
        walking: true,
        rim_light: Some("#E2E8F0"),
    });
    let mom_cat = render_cat(&CatSpec {
        x: base_walk_x,
        y: 1690.0,
        scale: 0.92,
        flip_x: false,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::RibbonAndBasket,
        frame: sf,
        phase: 17.0,
        walking: true,
        rim_light: Some("#D6DEE8"),
    });

    let mut world = String::with_capacity(6_000);
    world.push_str("<g>\n");

    // Gentle flooded-courtyard mud ripples
    let r_shift = (sf * 0.07).sin() * 14.0;
    let _ = write!(
        world,
        r##"  <g stroke="#E3DACB" stroke-linecap="round" fill="none" opacity="0.34">
    <path d="M {r1:.1} 1205 Q 640 1198 {r1b:.1} 1205" stroke-width="4"/>
    <path d="M {r2:.1} 1310 Q 480 1304 {r2b:.1} 1310" stroke-width="3.5"/>
  </g>
"##,
        r1 = 510.0 + r_shift,
        r1b = 790.0 + r_shift,
        r2 = 310.0 - r_shift,
        r2b = 640.0 - r_shift,
    );

    // Diagonal atmospheric drizzle rain streaks
    world.push_str("  <g stroke=\"#DCE6F2\" stroke-width=\"2.2\" stroke-linecap=\"round\" opacity=\"0.34\">\n");
    for i in 0..22 {
        let rx = ((i as f64 * 97.0 + sf * 5.2) % 1160.0) - 40.0;
        let ry = ((i as f64 * 173.0 + sf * 26.0) % 1980.0) - 60.0;
        let _ = write!(
            world,
            r##"    <line x1="{rx:.1}" y1="{ry:.1}" x2="{x2:.1}" y2="{y2:.1}"/>
"##,
            x2 = rx - 14.0,
            y2 = ry + 54.0,
        );
    }
    world.push_str("  </g>\n");

    world.push_str(&dad_cat);
    world.push_str(&mom_cat);
    world.push_str(&kitten_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if (108.0..235.0).contains(&sf) {
        let op = interpolate(sf, &[200.0, 235.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,245) scale({sek_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.8" font-family="{FONT_FAMILY}" font-weight="900" font-size="84" stroke="{INK}" stroke-width="15" stroke-linejoin="round">23 SEKOLAH</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="84" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">23 SEKOLAH</text>
    <rect x="-275" y="18" width="550" height="50" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="52" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="25">RUMAH, PABRIK &amp; MASJID TENGGELAM</text>
  </g>
"##
        );
    }
    if sf >= 208.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,255) scale({warga_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="86" stroke="{INK}" stroke-width="15" stroke-linejoin="round">60.000+ WARGA</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="86" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">60.000+ WARGA</text>
    <rect x="-275" y="18" width="550" height="52" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="53" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="26">KEHILANGAN RUMAH • &gt;20 KORBAN JIWA</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 5,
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
