use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 2: Hand-Painted Boiling Mud Volcano Panorama + Living Volumetric Steam/Ripples + Mochi Cats on Embankment
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(local_frame, &[0.0, 320.0, 585.0], &[1.02, 1.09, 1.15]);
    let cam_pan_y = interpolate(local_frame, &[0.0, 585.0], &[18.0, -24.0]);
    let shake_amp = interpolate(
        local_frame,
        &[0.0, 220.0, 340.0, 585.0],
        &[1.2, 4.0, 8.5, 10.0],
    );
    let shake_x = (local_frame * 1.9).sin() * shake_amp;
    let shake_y = (local_frame * 2.5).cos() * shake_amp * 0.7;

    let heat_glow = interpolate(local_frame, &[355.0, 420.0], &[0.12, 0.72]);
    let temp_pop = spring((local_frame - 385.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let vol_pop = spring((local_frame - 485.0).max(0.0), fps, 12.0, 200.0, 1.0);

    // Male & Female Mochi Cats standing directly on the painted foreground earthen embankment (y ~ 1630, clear below captions!)
    let cat_emotion = if local_frame > 360.0 {
        CatEmotion::Shocked
    } else {
        CatEmotion::Worried
    };
    let male_cat = render_cat(&CatSpec {
        x: 205.0,
        y: 1645.0,
        scale: 1.08,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: cat_emotion,
        accessory: CatAccessory::PeciAndScarf,
        frame: local_frame,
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
        emotion: cat_emotion,
        accessory: CatAccessory::Selendang,
        frame: local_frame,
        phase: 23.0,
        walking: false,
        rim_light: Some("#FFC278"),
    });

    // Soft feathered rising steam wisps over the painted mud crater (x=540, y=910)
    let steam_wisps: [(f64, f64, f64); 6] = [
        (-85.0, 0.0, 145.0),
        (25.0, 16.0, 175.0),
        (110.0, 32.0, 138.0),
        (-35.0, 48.0, 165.0),
        (65.0, 64.0, 152.0),
        (-10.0, 80.0, 190.0),
    ];

    // Subtle organic bursting bubbles right inside the painted caldera surface (y ~ 920)
    let bubbles: [(f64, f64, f64, f64); 5] = [
        (465.0, 915.0, 0.0, 26.0),
        (605.0, 938.0, 14.0, 30.0),
        (535.0, 898.0, 29.0, 24.0),
        (495.0, 955.0, 41.0, 22.0),
        (638.0, 912.0, 9.0, 20.0),
    ];

    // Drifting glowing warm volcanic ash / embers
    let embers: [(f64, f64, f64); 7] = [
        (290.0, 740.0, 1.3),
        (470.0, 560.0, 1.6),
        (620.0, 690.0, 1.4),
        (780.0, 510.0, 1.2),
        (390.0, 420.0, 1.5),
        (680.0, 380.0, 1.1),
        (520.0, 810.0, 1.7),
    ];

    let mut world = String::with_capacity(9_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s2VolSteam" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF5E6" stop-opacity="0.58"/>
      <stop offset="52%" stop-color="#E3D4C3" stop-opacity="0.30"/>
      <stop offset="100%" stop-color="#C9B7A3" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="s2CraterHeat" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FF7F24" stop-opacity="0.55"/>
      <stop offset="55%" stop-color="#FF551A" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#FF551A" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Living Heat Glow Over Painted Mud Caldera -->
  <ellipse cx="540" cy="915" rx="345" ry="135" fill="url(#s2CraterHeat)" opacity="{heat_glow:.3}"/>

  <!-- Organic Expanding Ripples on the Painted Mud Pool -->
"##
    );

    for ring_i in 0..3 {
        let t = ((local_frame + (ring_i as f64) * 28.0) % 84.0) / 84.0;
        let rx = interpolate(t, &[0.0, 1.0], &[45.0, 265.0]);
        let ry = interpolate(t, &[0.0, 1.0], &[16.0, 72.0]);
        let op = interpolate(t, &[0.0, 0.2, 0.8, 1.0], &[0.0, 0.45, 0.22, 0.0]);
        let _ = write!(
            world,
            r##"  <ellipse cx="540" cy="920" rx="{rx:.1}" ry="{ry:.1}" fill="none" stroke="#E5D3BE" stroke-width="4" opacity="{op:.3}"/>
"##
        );
    }

    // Subtle painterly mud bubbles popping inside caldera
    for (bx, by, phase, max_r) in bubbles {
        let t = ((local_frame + phase) % 42.0) / 42.0;
        let r = if t < 0.72 {
            interpolate(t, &[0.0, 0.72], &[5.0, max_r])
        } else {
            interpolate(t, &[0.72, 1.0], &[max_r, max_r * 1.3])
        };
        let op = if t < 0.74 {
            0.78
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

    // Soft Feathered Volumetric Rising Steam Wisps (NO hard outlines!)
    for (idx, (sx, delay, size)) in steam_wisps.iter().enumerate() {
        let cycle = ((local_frame + delay) % 96.0) / 96.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[900.0, 175.0]);
        let x = 540.0 + sx + (cycle * PI * 2.0 + idx as f64).sin() * 52.0 + cycle * 48.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.45, 1.05, 1.75]);
        let op = interpolate(cycle, &[0.0, 0.18, 0.7, 1.0], &[0.0, 0.85, 0.45, 0.0]);
        let _ = write!(
            world,
            r##"  <g transform="translate({x:.1},{y:.1}) scale({sc:.3})" opacity="{op:.3}">
    <circle cx="-26" cy="14" r="{r1:.1}" fill="url(#s2VolSteam)"/>
    <circle cx="28" cy="-8" r="{r2:.1}" fill="url(#s2VolSteam)"/>
  </g>
"##,
            r1 = size * 0.72,
            r2 = size * 0.84,
        );
    }

    // Rising glowing heat motes
    for (idx, (ex, ey, sp)) in embers.iter().enumerate() {
        let cycle = ((local_frame * sp + idx as f64 * 27.0) % 160.0) / 160.0;
        let y = ey - cycle * 280.0;
        let x = ex + (cycle * 8.0 + idx as f64).sin() * 24.0;
        let op = interpolate(cycle, &[0.0, 0.25, 0.8, 1.0], &[0.0, 0.7, 0.5, 0.0]);
        let _ = write!(
            world,
            r##"  <circle cx="{x:.1}" cy="{y:.1}" r="4.5" fill="#FFCA7A" opacity="{op:.3}"/>
"##
        );
    }

    // Grounded Mochi Cats standing directly on the painted foreground embankment
    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str("</g>");

    // HUD Layer: Big Bold Kinetic Yellow Callouts (cleanly in upper twilight sky)
    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if local_frame >= 385.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(1026,268) rotate(-2) scale({temp_pop:.4})">
    <text x="0" y="10" text-anchor="end" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="112" stroke="{INK}" stroke-width="16" stroke-linejoin="round">100°C</text>
    <text x="0" y="0" text-anchor="end" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="112" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">100°C</text>
    <rect x="-295" y="18" width="295" height="54" rx="16" fill="#D93B2B" stroke="{INK}" stroke-width="6"/>
    <text x="-148" y="55" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="30" letter-spacing="1">SUHU MENDIDIH</text>
  </g>
"##
        );
    }
    if local_frame >= 485.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(54,435) rotate(2) scale({vol_pop:.4})">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="88" stroke="{INK}" stroke-width="15" stroke-linejoin="round">100.000 m³</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="88" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">100.000 m³</text>
    <rect x="0" y="18" width="248" height="52" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="124" y="54" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="30" letter-spacing="1.2">SETIAP HARI</text>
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
