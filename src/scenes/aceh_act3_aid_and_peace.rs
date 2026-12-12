use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 3: Uluran Tangan Dunia & Jalan Menuju Damai (2005)
/// - Shot 05 (0..48%): Relief camp & humanitarian solidarity from Indonesia & the world (bg_index = 13)
/// - Shot 06 (48%..100%): Helsinki Diplomatic Desk Cutaway — MoU Helsinki 15 Agustus 2005 (RI – GAM)
pub fn build_scene(local_frame: f64, scene_len: f64, fps: f64) -> SceneFrame {
    let split = (scene_len * 0.471).max(180.0);
    if local_frame < split {
        build_shot05_world_aid(local_frame, split, fps)
    } else {
        build_shot06_helsinki_peace(local_frame - split, (scene_len - split).max(160.0), fps)
    }
}

/// Shot 05: Relief tents & sunlit sky clearing (bg_index = 13) with reunited Mochi Cat family
fn build_shot05_world_aid(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.02, 1.10]);
    let cam_pan_x = interpolate(sf, &[0.0, len], &[-12.0, 14.0]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[12.0, -10.0]);

    let badge_pop = spring((sf - 8.0).max(0.0), fps, 13.0, 190.0, 1.0);

    let male_cat = render_cat(&CatSpec {
        x: 340.0,
        y: 1690.0,
        scale: 1.00,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: false,
        rim_light: Some("#FFF2C8"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 685.0,
        y: 1685.0,
        scale: 0.94,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::RibbonAndBasket,
        frame: sf,
        phase: 12.0,
        walking: false,
        rim_light: Some("#FFF2C8"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: 512.0,
        y: 1712.0,
        scale: 0.64,
        flip_x: false,
        back_view: false,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Peaceful,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 21.0,
        walking: false,
        rim_light: Some("#FFF2C8"),
    });

    // Floating warm sunlight motes symbolizing hope arriving
    let mut world = String::with_capacity(4_500);
    world.push_str(
        r##"<g>
  <defs>
    <radialGradient id="a05Sun" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF8D2" stop-opacity="0.58"/>
      <stop offset="60%" stop-color="#FFD980" stop-opacity="0.16"/>
      <stop offset="100%" stop-color="#FFD980" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <circle cx="310" cy="300" r="300" fill="url(#a05Sun)"/>
"##,
    );

    for i in 0..8 {
        let px = 140.0 + i as f64 * 115.0 + (sf * 0.05 + i as f64).sin() * 24.0;
        let py = 620.0 + ((i * 173) % 520) as f64 - (sf * 0.65) % 140.0;
        let op = 0.25 + 0.45 * ((sf * 0.1 + i as f64).sin().abs());
        let _ = write!(
            world,
            r##"  <circle cx="{px:.1}" cy="{py:.1}" r="5.5" fill="#FFF4C2" opacity="{op:.3}"/>
"##
        );
    }

    world.push_str(&male_cat);
    world.push_str(&female_cat);
    world.push_str(&kitten_cat);
    world.push_str("</g>");

    let hud = format!(
        r##"<g>
  <g transform="translate(540,168) scale({badge_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="72" stroke="{INK}" stroke-width="14" stroke-linejoin="round">SOLIDARITAS DUNIA</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="72" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">SOLIDARITAS DUNIA</text>
    <rect x="-295" y="18" width="590" height="50" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="51" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24" letter-spacing="1.4">RELAWAN &amp; BANTUAN KEMANUSIAAN • 2005</text>
  </g>
</g>"##
    );

    SceneFrame {
        bg_index: 13,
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

/// Shot 06: Atmospheric Helsinki Diplomatic Desk Cutaway — MoU Helsinki 15 Agustus 2005 (RI – GAM)
/// Combines studio gouache warm lighting with Kok-Janggal-inspired documentary parchment & animated seal stamp!
fn build_shot06_helsinki_peace(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.01, 1.07]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[10.0, -10.0]);

    let doc_pop = spring((sf - 6.0).max(0.0), fps, 13.0, 175.0, 1.0);
    let stamp_start = len * 0.54;
    let stamp_pop = spring((sf - stamp_start).max(0.0), fps, 11.0, 260.0, 1.0);
    let stamp_scale = 1.9 - stamp_pop * 0.9;
    let sign_prog = interpolate(sf, &[len * 0.22, len * 0.44], &[0.0, 1.0]);

    let world = format!(
        r##"<g>
  <defs>
    <linearGradient id="a06Room" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#30241D"/>
      <stop offset="48%" stop-color="#4A3528"/>
      <stop offset="100%" stop-color="#241812"/>
    </linearGradient>
    <linearGradient id="a06Desk" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#6B462E"/>
      <stop offset="55%" stop-color="#4B2E1E"/>
      <stop offset="100%" stop-color="#2B1910"/>
    </linearGradient>
    <linearGradient id="a06WindowSky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#87B8D9"/>
      <stop offset="65%" stop-color="#E7E0C8"/>
      <stop offset="100%" stop-color="#F7D89B"/>
    </linearGradient>
    <linearGradient id="a06Paper" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#FCF4E3"/>
      <stop offset="100%" stop-color="#E9D7B7"/>
    </linearGradient>
    <radialGradient id="a06Glow" cx="50%" cy="35%" r="55%">
      <stop offset="0%" stop-color="#FFE6A3" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#FFE6A3" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Warm Diplomatic Room Backdrop -->
  <rect x="-120" y="-120" width="1320" height="2160" fill="url(#a06Room)"/>

  <!-- Tall Arched Helsinki Window in Upper Background -->
  <g transform="translate(540,340)">
    <path d="M -270 300 L -270 -140 A 270 180 0 0 1 270 -140 L 270 300 Z" fill="url(#a06WindowSky)" stroke="#241812" stroke-width="14"/>
    <!-- Soft Nordic Birch Silhouettes Outside -->
    <ellipse cx="-120" cy="210" rx="115" ry="95" fill="#6F9468" opacity="0.65"/>
    <ellipse cx="130" cy="225" rx="130" ry="88" fill="#5D8458" opacity="0.68"/>
    <line x1="0" y1="-320" x2="0" y2="300" stroke="#241812" stroke-width="12"/>
    <line x1="-270" y1="45" x2="270" y2="45" stroke="#241812" stroke-width="12"/>
  </g>

  <!-- Polished Mahogany Conference Desk -->
  <path d="M -120 620 L 1200 620 L 1200 2040 L -120 2040 Z" fill="url(#a06Desk)" stroke="{INK}" stroke-width="8"/>
  <rect x="-120" y="620" width="1320" height="24" fill="#8C5F40" opacity="0.55"/>

  <!-- Warm Afternoon Sunbeam Across the Desk -->
  <polygon points="310,360 110,1620 970,1620 770,360" fill="url(#a06Glow)"/>

  <!-- Peace Agreement Parchment Dossier (MoU Helsinki) -->
  <g transform="translate(540,1035) rotate(-1.5) scale({doc_pop:.4})">
    <!-- Shadow -->
    <rect x="-350" y="-335" width="700" height="690" rx="16" fill="#120B07" opacity="0.48"/>
    <!-- Paper -->
    <rect x="-360" y="-350" width="700" height="690" rx="16" fill="url(#a06Paper)" stroke="{INK}" stroke-width="7"/>
    <!-- Decorative Top Masking Tape Label (Documentary Touch!) -->
    <g transform="translate(0,-346) rotate(1.2)">
      <rect x="-205" y="-26" width="410" height="52" fill="#E8D7B0" stroke="{INK}" stroke-width="4"/>
      <text x="0" y="9" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="2.2">HELSINKI • FINLANDIA</text>
    </g>

    <text x="0" y="-250" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="40" letter-spacing="1.6">NOTA KESEPAHAMAN</text>
    <text x="0" y="-202" text-anchor="middle" fill="#9E2A22" font-family="{FONT_FAMILY}" font-weight="900" font-size="32" letter-spacing="1.5">MoU HELSINKI</text>
    <line x1="-260" y1="-174" x2="260" y2="-174" stroke="{INK}" stroke-width="4" opacity="0.7"/>

    <!-- Parties Box -->
    <rect x="-265" y="-142" width="530" height="106" rx="12" fill="#EFE0C2" stroke="#9C8462" stroke-width="3.5"/>
    <text x="0" y="-98" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="27">PEMERINTAH REPUBLIK INDONESIA</text>
    <text x="0" y="-56" text-anchor="middle" fill="#6E5238" font-family="{FONT_FAMILY}" font-weight="900" font-size="26">&amp; GERAKAN ACEH MERDEKA (GAM)</text>

    <!-- Stylized Clause Lines -->
    <g fill="#B39F82" opacity="0.72">
      <rect x="-255" y="-4" width="510" height="14" rx="6"/>
      <rect x="-255" y="28" width="460" height="14" rx="6"/>
      <rect x="-255" y="60" width="490" height="14" rx="6"/>
      <rect x="-255" y="92" width="380" height="14" rx="6"/>
    </g>

    <!-- Signature Lines + Animated Gold Pen Stroke -->
    <line x1="-240" y1="230" x2="-40" y2="230" stroke="{INK}" stroke-width="4"/>
    <line x1="40" y1="230" x2="240" y2="230" stroke="{INK}" stroke-width="4"/>
    <text x="-140" y="264" text-anchor="middle" fill="#594534" font-family="{FONT_FAMILY}" font-weight="800" font-size="21">PERUNDINGAN JAN 2005</text>
    <text x="140" y="264" text-anchor="middle" fill="#594534" font-family="{FONT_FAMILY}" font-weight="800" font-size="21">15 AGUSTUS 2005</text>

    <!-- Animated Ink Signature Flourishes -->
    <path d="M -210 212 Q -170 176 -140 214 T -68 205" fill="none" stroke="#1E3557" stroke-width="6" stroke-linecap="round" opacity="{sign_prog:.3}"/>
    <path d="M 70 214 Q 112 178 148 212 T 218 202" fill="none" stroke="#1E3557" stroke-width="6" stroke-linecap="round" opacity="{sign_prog:.3}"/>

    <!-- Olive Branch Accent at Bottom Right -->
    <g transform="translate(260,305) rotate(-25)">
      <path d="M -80 0 Q 0 -18 85 -6" fill="none" stroke="#3D6B3C" stroke-width="6" stroke-linecap="round"/>
      <ellipse cx="-35" cy="-14" rx="22" ry="9" transform="rotate(-25,-35,-14)" fill="#588B4E" stroke="{INK}" stroke-width="3"/>
      <ellipse cx="10" cy="-20" rx="24" ry="9" transform="rotate(-18,10,-20)" fill="#6FA35F" stroke="{INK}" stroke-width="3"/>
      <ellipse cx="48" cy="-18" rx="20" ry="8" transform="rotate(-12,48,-18)" fill="#588B4E" stroke="{INK}" stroke-width="3"/>
    </g>
  </g>
</g>"##
    );

    let mut hud = format!(
        r##"<g>
  <g transform="translate(540,164)">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="76" stroke="{INK}" stroke-width="14" stroke-linejoin="round">JALAN DAMAI</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="76" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">JALAN DAMAI</text>
    <rect x="-320" y="18" width="640" height="50" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="50" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="23" letter-spacing="1.2">AKHIR KONFLIK PULUHAN TAHUN DI ACEH</text>
  </g>
"##
    );

    if sf >= stamp_start {
        let _ = write!(
            hud,
            r##"  <!-- Kinetic Red Documentary Seal Stamp -->
  <g transform="translate(540,1135) rotate(-9) scale({stamp_scale:.4})" opacity="{stamp_pop:.3}">
    <rect x="-278" y="-56" width="556" height="112" rx="16" fill="#FFF4E6" fill-opacity="0.90" stroke="#C62B24" stroke-width="9"/>
    <rect x="-266" y="-44" width="532" height="88" rx="10" fill="none" stroke="#C62B24" stroke-width="3.5" stroke-dasharray="10 6"/>
    <text x="0" y="-4" text-anchor="middle" fill="#C62B24" font-family="{FONT_FAMILY}" font-weight="900" font-size="38" letter-spacing="2.2">RESMI DITANDATANGANI</text>
    <text x="0" y="34" text-anchor="middle" fill="#8C1D18" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="2.0">15 AGUSTUS 2005 • DAMAI RI – GAM</text>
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
            pan_x: 0.0,
            pan_y: cam_pan_y as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}
