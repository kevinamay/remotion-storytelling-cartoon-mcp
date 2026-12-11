use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 3 (local 0..1067): 3 distinct documentary shots synced to every story beat:
/// - Shot 07 (0..431): Geology study — Lapindo's Yogyakarta quake claim (X) vs Nature Geoscience drilling error (OK)
/// - Shot 08 (431..624): Indonesian courtroom — August 2009 SP3 criminal case halted (red stamp slam!)
/// - Shot 09 (624..1067): Roadside posko — Stalled compensation & state bailout debt chart (Rp773 M -> >Rp2 T)
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    if local_frame < 431.0 {
        build_shot07_geology_debate(local_frame, fps)
    } else if local_frame < 624.0 {
        build_shot08_court_sp3(local_frame - 431.0, fps)
    } else {
        build_shot09_bailout_debt(local_frame - 624.0, fps)
    }
}

/// Shot 07 (local 0..431, 14.4s): Geology Study Desk — Quake Claim Refuted vs Nature Geoscience Conclusion
fn build_shot07_geology_debate(sf: f64, fps: f64) -> SceneFrame {
    // Key local frames inside Shot 07:
    // 0..145: Klaim Lapindo: gempa Yogyakarta
    // 148: Tapi mayoritas ahli geologi dunia...
    // 239: Jurnal Nature Geoscience -> 380: kesalahan teknis pengeboran
    let cam_zoom = interpolate(sf, &[0.0, 220.0, 431.0], &[1.02, 1.07, 1.12]);
    let cam_pan_x = interpolate(sf, &[0.0, 431.0], &[12.0, -14.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 431.0], &[10.0, -12.0]);

    let claim_pop = spring((sf - 18.0).max(0.0), fps, 13.0, 195.0, 1.0);
    let cross_pop = spring((sf - 142.0).max(0.0), fps, 11.0, 250.0, 1.0);
    let science_pop = spring((sf - 215.0).max(0.0), fps, 12.0, 200.0, 1.0);
    let lamp_flicker = 0.50 + 0.08 * (sf * 0.14).sin();

    // Scientist Male Cat & Assistant Female Cat examining the geological maps on the desk rail
    let scientist_cat = render_cat(&CatSpec {
        x: 205.0,
        y: 1685.0,
        scale: 1.02,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::HardHat,
        frame: sf,
        phase: 4.0,
        walking: false,
        rim_light: Some("#FFE4A3"),
    });
    let assistant_cat = render_cat(&CatSpec {
        x: 875.0,
        y: 1690.0,
        scale: 0.96,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::RibbonAndBasket,
        frame: sf,
        phase: 19.0,
        walking: false,
        rim_light: Some("#FFE4A3"),
    });

    // Animated seismic waveform trace scrolling gently over the desk map
    let mut wave_path = String::from("M 135 1295");
    for step in 0..32 {
        let wx = 135.0 + step as f64 * 17.5;
        let phase = step as f64 * 0.55 - sf * 0.22;
        let amp = if step > 11 && step < 21 { 26.0 } else { 7.0 };
        let wy = 1295.0 + phase.sin() * amp * ((step as f64 * 0.9).cos().abs() + 0.35);
        let _ = write!(wave_path, " L {wx:.1} {wy:.1}");
    }

    let mut world = String::with_capacity(5_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s07LampGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFE89C" stop-opacity="0.62"/>
      <stop offset="55%" stop-color="#F5B841" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#F5B841" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Warm Glowing Pool from Green Banker's Lamp -->
  <circle cx="295" cy="960" r="320" fill="url(#s07LampGlow)" opacity="{lamp_flicker:.3}"/>

  <!-- Live Animated Seismic & Borehole Pressure Trace Across Desk Map -->
  <path d="{wave_path}" fill="none" stroke="{YELLOW}" stroke-width="4.5" stroke-linecap="round" opacity="0.82"/>
  <circle cx="420" cy="1295" r="{ping_r:.1}" fill="none" stroke="#FF5B49" stroke-width="4" opacity="{ping_op:.3}"/>

  {scientist_cat}
  {assistant_cat}
</g>"##,
        ping_r = 12.0 + ((sf * 1.4) % 46.0),
        ping_op = interpolate((sf * 1.4) % 46.0, &[0.0, 46.0], &[0.85, 0.0]),
    );

    let mut hud = String::with_capacity(2400);
    hud.push_str("<g>");

    // Card A (local 18..225): Lapindo Claim ("Gempa Yogyakarta") -> Slashed out in red at sf=142!
    if (18.0..225.0).contains(&sf) {
        let op = interpolate(sf, &[195.0, 225.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,255) scale({claim_pop:.4})" opacity="{op:.3}">
    <rect x="-385" y="-76" width="770" height="158" rx="22" fill="#13161E" opacity="0.88" stroke="#9EAAB8" stroke-width="5"/>
    <text x="0" y="-26" text-anchor="middle" fill="#B8C4D4" font-family="{FONT_FAMILY}" font-weight="800" font-size="25" letter-spacing="1.8">KLAIM PIHAK LAPINDO</text>
    <text x="0" y="34" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="48">“GEMPA YOGYAKARTA”</text>
"##
        );
        if sf >= 142.0 {
            let _ = write!(
                hud,
                r##"    <g transform="scale({cross_pop:.4})">
      <line x1="-290" y1="-48" x2="290" y2="56" stroke="#FF4436" stroke-width="14" stroke-linecap="round"/>
      <line x1="290" y1="-48" x2="-290" y2="56" stroke="#FF4436" stroke-width="14" stroke-linecap="round"/>
    </g>
"##
            );
        }
        hud.push_str("  </g>\n");
    }

    // Card B (local 215..431): Nature Geoscience Conclusion
    if sf >= 215.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,260) scale({science_pop:.4})">
    <rect x="-430" y="-82" width="860" height="176" rx="22" fill="#0E1117" opacity="0.88" stroke="{YELLOW}" stroke-width="5"/>
    <rect x="-430" y="-82" width="860" height="48" rx="18" fill="{YELLOW}"/>
    <text x="0" y="-49" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="1.6">FAKTA ILMIAH • JURNAL NATURE GEOSCIENCE</text>
    <text x="0" y="18" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="42">KESALAHAN TEKNIS PENGEBORAN</text>
    <text x="0" y="64" text-anchor="middle" fill="#D4DCE6" font-family="{FONT_FAMILY}" font-weight="700" font-size="25">Disimpulkan mayoritas ahli geologi internasional</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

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

/// Shot 08 (local 0..193, 6.4s): Indonesian Courtroom — August 2009 Criminal Case Halted via SP3 Stamp Slam!
fn build_shot08_court_sp3(sf: f64, fps: f64) -> SceneFrame {
    // Key local frames inside Shot 08:
    // 54: Agustus 2009
    // 125..170: kasus pidananya dihentikan lewat SP3 -> big red stamp slam at sf=126!
    let cam_zoom = interpolate(sf, &[0.0, 126.0, 193.0], &[1.02, 1.07, 1.12]);
    let cam_pan_y = interpolate(sf, &[0.0, 193.0], &[10.0, -10.0]);

    // Dramatic impact camera shake right when the red SP3 stamp slams down!
    let slam_shake = if sf >= 126.0 && sf < 154.0 {
        interpolate(sf, &[126.0, 154.0], &[14.0, 0.0])
    } else {
        0.0
    };
    let shake_x = (sf * 3.7).sin() * slam_shake;
    let shake_y = (sf * 4.1).cos() * slam_shake;

    let date_pop = spring((sf - 38.0).max(0.0), fps, 13.0, 200.0, 1.0);
    let stamp_t = ((sf - 118.0) / 10.0).clamp(0.0, 1.0);
    let stamp_scale = interpolate(stamp_t, &[0.0, 1.0], &[2.35, 1.0]);
    let stamp_op = interpolate(sf, &[118.0, 124.0], &[0.0, 1.0]);

    // Somber Mochi Cats standing behind the wooden courtroom gallery railing
    let male_cat = render_cat(&CatSpec {
        x: 225.0,
        y: 1695.0,
        scale: 1.02,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if sf >= 118.0 {
            CatEmotion::Shocked
        } else {
            CatEmotion::Worried
        },
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 7.0,
        walking: false,
        rim_light: Some("#C7D6E8"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 855.0,
        y: 1700.0,
        scale: 0.96,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 22.0,
        walking: false,
        rim_light: Some("#C7D6E8"),
    });

    // Floating courtroom dust motes in the diagonal window light shafts
    let mut world = String::with_capacity(4_000);
    world.push_str("<g>\n");
    for i in 0..12 {
        let mx = 120.0 + ((i as f64 * 67.0 + sf * 0.7) % 520.0);
        let my = 420.0 + ((i as f64 * 93.0 + sf * 0.55) % 720.0);
        let op = 0.25 + 0.35 * ((sf * 0.08 + i as f64).sin().abs());
        let _ = write!(
            world,
            r##"  <circle cx="{mx:.1}" cy="{my:.1}" r="3.5" fill="#FFF4D6" opacity="{op:.3}"/>
"##
        );
    }
    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if sf >= 38.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,195) scale({date_pop:.4})">
    <rect x="-295" y="-34" width="590" height="66" rx="16" fill="{INK}" opacity="0.88" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="10" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="30" letter-spacing="2">AGUSTUS 2009 • PROSES HUKUM</text>
  </g>
"##
        );
    }
    if sf >= 118.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,470) rotate(-6) scale({stamp_scale:.4})" opacity="{stamp_op:.3}">
    <rect x="-395" y="-110" width="790" height="220" rx="26" fill="#210B0E" opacity="0.90" stroke="#FF4A3D" stroke-width="11"/>
    <rect x="-375" y="-92" width="750" height="184" rx="18" fill="none" stroke="#FF4A3D" stroke-width="3.5" stroke-dasharray="14 8"/>
    <text x="0" y="-4" text-anchor="middle" fill="#FF5A4E" font-family="{FONT_FAMILY}" font-weight="900" font-size="94" letter-spacing="4">SP3 PIDANA</text>
    <rect x="-295" y="20" width="590" height="54" rx="12" fill="#D93B2B"/>
    <text x="0" y="57" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="29" letter-spacing="2">KASUS DIHENTIKAN</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

    SceneFrame {
        bg_index: 7,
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

/// Shot 09 (local 0..443, 14.8s): Roadside Posko — Stalled Compensation & Growing Bailout Debt Chart (Rp773 M -> >Rp2 T)
fn build_shot09_bailout_debt(sf: f64, fps: f64) -> SceneFrame {
    // Key local frames inside Shot 09:
    // 146: negara menalangi 773 miliar rupiah
    // 245..312: utang membengkak menembus 2 triliun rupiah -> belum juga dilunasi
    let cam_zoom = interpolate(sf, &[0.0, 443.0], &[1.02, 1.10]);
    let cam_pan_x = interpolate(sf, &[0.0, 443.0], &[-14.0, 14.0]);
    let cam_pan_y = interpolate(sf, &[0.0, 443.0], &[8.0, -12.0]);

    let chart_pop = spring((sf - 125.0).max(0.0), fps, 13.0, 195.0, 1.0);
    let bar1_h = interpolate(sf, &[130.0, 185.0], &[0.0, 115.0]);
    let bar2_h = interpolate(sf, &[240.0, 315.0], &[0.0, 255.0]);
    let unpaid_pop = spring((sf - 330.0).max(0.0), fps, 12.0, 210.0, 1.0);

    // Somber Mochi Cats waiting beside the empty muddy Posko shelter
    let male_cat = render_cat(&CatSpec {
        x: 210.0,
        y: 1685.0,
        scale: 1.04,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 9.0,
        walking: false,
        rim_light: Some("#D4DCE4"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 865.0,
        y: 1690.0,
        scale: 0.98,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 24.0,
        walking: false,
        rim_light: Some("#D4DCE4"),
    });

    let mist_x = (sf * 1.1) % 1200.0 - 100.0;
    let world = format!(
        r##"<g>
  <defs>
    <radialGradient id="s09Mist" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#E6EBF0" stop-opacity="0.34"/>
      <stop offset="100%" stop-color="#C8D1DC" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <ellipse cx="{mist_x:.1}" cy="740" rx="370" ry="100" fill="url(#s09Mist)"/>
  {male_cat}
  {female_cat}
</g>"##
    );

    let mut hud = String::with_capacity(2500);
    hud.push_str("<g>");
    if sf >= 125.0 {
        let b1_y = 265.0 - bar1_h;
        let b2_y = 265.0 - bar2_h;
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,320) scale({chart_pop:.4})">
    <rect x="-435" y="-175" width="870" height="495" rx="26" fill="#101218" opacity="0.88" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-122" text-anchor="middle" fill="#FFD97D" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.6">UTANG DANA TALANGAN NEGARA</text>

    <!-- Baseline -->
    <line x1="-355" y1="265" x2="355" y2="265" stroke="#6E7886" stroke-width="4"/>

    <!-- Bar 1: Rp773 Miliar (2015) -->
    <rect x="-255" y="{b1_y:.1}" width="175" height="{bar1_h:.1}" rx="12" fill="{YELLOW}" stroke="{INK}" stroke-width="4"/>
    <text x="-167" y="{b1_lbl:.1}" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="38">Rp773 M</text>
    <text x="-167" y="300" text-anchor="middle" fill="#D4DCE6" font-family="{FONT_FAMILY}" font-weight="800" font-size="22">POKOK (2015)</text>
"##,
            b1_lbl = b1_y - 16.0,
        );
        if sf >= 240.0 {
            let _ = write!(
                hud,
                r##"    <!-- Bar 2: >Rp2 Triliun (+Bunga & Denda) -->
    <rect x="75" y="{b2_y:.1}" width="185" height="{bar2_h:.1}" rx="12" fill="#E04334" stroke="{INK}" stroke-width="4"/>
    <text x="167" y="{b2_lbl:.1}" text-anchor="middle" fill="#FF6B5E" font-family="{FONT_FAMILY}" font-weight="900" font-size="42">&gt;Rp2 T</text>
    <text x="167" y="300" text-anchor="middle" fill="#FFD4CF" font-family="{FONT_FAMILY}" font-weight="800" font-size="22">+BUNGA &amp; DENDA</text>
"##,
                b2_lbl = b2_y - 16.0,
            );
        }
        hud.push_str("  </g>\n");
    }
    if sf >= 330.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,685) rotate(-1.5) scale({unpaid_pop:.4})">
    <rect x="-275" y="-30" width="550" height="58" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="0" y="9" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="28" letter-spacing="1.6">BERTAHUN-TAHUN BELUM LUNAS</text>
  </g>
"##
        );
    }
    hud.push_str("</g>");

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
