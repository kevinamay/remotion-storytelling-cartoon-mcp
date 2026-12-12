use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 4: Bangkit dari Puing & Merawat Ingatan (2006 – Sekarang)
/// - Shot 07 (0..46%): Rebuilt Banda Aceh & Monumental Kapal PLTD Apung resting inland (saksi bisu)
/// - Shot 08 (46%..100%): Poignant Golden-Hour Dusk at Museum Tsunami Aceh (23 Feb 2009) & Closing Tribute!
pub fn build_scene(local_frame: f64, scene_len: f64, fps: f64) -> SceneFrame {
    let split = (scene_len * 0.438).max(180.0);
    if local_frame < split {
        build_shot07_pltd_apung(local_frame, split, fps)
    } else {
        build_shot08_museum_dusk(local_frame - split, (scene_len - split).max(200.0), fps)
    }
}

/// Shot 07: Bright Rebuilt Aceh & Towering Monumental Kapal PLTD Apung Inland!
fn build_shot07_pltd_apung(sf: f64, len: f64, fps: f64) -> SceneFrame {
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.02, 1.10]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[16.0, -16.0]);

    let title_pop = spring((sf - 8.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let ship_pop = spring((sf - len * 0.42).max(0.0), fps, 12.0, 200.0, 1.0);

    let narrator_cat = render_cat(&CatSpec {
        x: 245.0,
        y: 1690.0,
        scale: 1.02,
        flip_x: false,
        back_view: true,
        gender: CatGender::Male,
        emotion: CatEmotion::Peaceful,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: false,
        rim_light: Some("#FFF2B8"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: 375.0,
        y: 1715.0,
        scale: 0.64,
        flip_x: false,
        back_view: true,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Peaceful,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 14.0,
        walking: false,
        rim_light: Some("#FFF2B8"),
    });

    let b1x = 140.0 + sf * 2.4;
    let b1y = 435.0 + (sf * 0.08).sin() * 14.0;
    let w1 = (sf * 0.34).sin() * 11.0;

    let world = format!(
        r##"<g>
  <defs>
    <linearGradient id="a07Sky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#3B82C4"/>
      <stop offset="52%" stop-color="#7EBCE6"/>
      <stop offset="100%" stop-color="#F7E8C6"/>
    </linearGradient>
    <radialGradient id="a07Cloud" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFFDF5" stop-opacity="0.92"/>
      <stop offset="65%" stop-color="#E7EEF5" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#E7EEF5" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="a07Hull" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#353B45"/>
      <stop offset="55%" stop-color="#1E232B"/>
      <stop offset="100%" stop-color="#14171D"/>
    </linearGradient>
    <linearGradient id="a07Ground" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#5E8C4E"/>
      <stop offset="42%" stop-color="#8B7E6B"/>
      <stop offset="100%" stop-color="#594F42"/>
    </linearGradient>
  </defs>

  <!-- Hopeful Bright Makoto Shinkai Daytime Sky -->
  <rect x="-120" y="-120" width="1320" height="1450" fill="url(#a07Sky)"/>

  <!-- Layered Makoto Shinkai Horizon Cloud Banks -->
  <g opacity="0.88">
    <ellipse cx="180" cy="640" rx="280" ry="110" fill="url(#a07Cloud)"/>
    <ellipse cx="470" cy="610" rx="310" ry="125" fill="url(#a07Cloud)"/>
    <ellipse cx="860" cy="635" rx="295" ry="115" fill="url(#a07Cloud)"/>
    <ellipse cx="540" cy="705" rx="520" ry="95" fill="url(#a07Cloud)" opacity="0.65"/>
  </g>
  <!-- Distant Tropical Palm Silhouettes Behind Neighborhood -->
  <g stroke="#2F593A" stroke-linecap="round" fill="none" opacity="0.72">
    <path d="M 140 1160 Q 155 1010 175 910" stroke="#5E4A39" stroke-width="11"/>
    <path d="M 175 910 Q 120 880 80 915 M 175 910 Q 225 878 265 910 M 175 910 Q 210 925 235 965" stroke-width="9"/>
    <path d="M 945 1160 Q 930 1005 912 905" stroke="#5E4A39" stroke-width="11"/>
    <path d="M 912 905 Q 855 875 815 910 M 912 905 Q 965 875 1010 908 M 912 905 Q 875 925 850 965" stroke-width="9"/>
  </g>

  <!-- Gliding Bird -->
  <path d="M {bx1:.1} {by1:.1} Q {bxm:.1} {bym:.1} {bx2:.1} {by2:.1} Q {bxm2:.1} {bym:.1} {bx3:.1} {by1:.1}"
        fill="none" stroke="#24303B" stroke-width="3.5" stroke-linecap="round" opacity="0.72"/>

  <!-- Rebuilt Lush Green Neighborhood & Paved Memorial Park -->
  <rect x="-120" y="1210" width="1320" height="820" fill="url(#a07Ground)"/>
  <path d="M -120 1470 Q 540 1385 1200 1470 L 1200 2020 L -120 2020 Z" fill="#C7B99F" stroke="{INK}" stroke-width="6"/>
  <path d="M -120 1565 Q 540 1500 1200 1565" fill="none" stroke="#9B8E76" stroke-width="5" stroke-dasharray="16 14"/>

  <!-- Rebuilt Colorful Banda Aceh Houses Around the Ship -->
  <g stroke="{INK}" stroke-width="5.5" stroke-linejoin="round">
    <!-- Left House -->
    <rect x="-25" y="1140" width="215" height="150" fill="#F4E3C2"/>
    <polygon points="-45,1145 82,1055 210,1145" fill="#C9593B"/>
    <rect x="25" y="1190" width="44" height="52" fill="#4E6F85"/>
    <rect x="105" y="1190" width="48" height="98" fill="#7D4E32"/>
    <!-- Right House -->
    <rect x="885" y="1150" width="220" height="145" fill="#DCEBD6"/>
    <polygon points="865,1155 995,1068 1125,1155" fill="#B84B32"/>
    <rect x="930" y="1195" width="48" height="50" fill="#4E6F85"/>
    <rect x="1008" y="1195" width="46" height="98" fill="#7D4E32"/>
  </g>

  <!-- === COLOSSAL KAPAL PLTD APUNG (2.600-TON POWER BARGE RESTING INLAND) === -->
  <g transform="translate(545,1035)">
    <!-- Ground Shadow -->
    <ellipse cx="0" cy="255" rx="430" ry="48" fill="#1C1914" opacity="0.42"/>
    <!-- Upper Yellow/White Power Plant Superstructure & Twin Chimneys -->
    <rect x="-150" y="-345" width="46" height="155" rx="6" fill="#D94532" stroke="{INK}" stroke-width="7"/>
    <rect x="-150" y="-345" width="46" height="34" fill="#23272E" stroke="{INK}" stroke-width="6"/>
    <rect x="-78" y="-325" width="44" height="135" rx="6" fill="#D94532" stroke="{INK}" stroke-width="7"/>
    <rect x="-78" y="-325" width="44" height="30" fill="#23272E" stroke="{INK}" stroke-width="6"/>
    <!-- Main Generator Deckhouse -->
    <rect x="-255" y="-215" width="515" height="165" rx="10" fill="#EFE8D8" stroke="{INK}" stroke-width="7.5"/>
    <rect x="-255" y="-215" width="515" height="32" fill="#D6C7A9" stroke="{INK}" stroke-width="6"/>
    <!-- Bridge Cabin -->
    <rect x="90" y="-295" width="165" height="84" rx="8" fill="#F7F2E6" stroke="{INK}" stroke-width="7"/>
    <rect x="112" y="-274" width="122" height="34" rx="5" fill="#2C4A63" stroke="{INK}" stroke-width="5"/>
    <!-- Industrial Deck Windows -->
    <g fill="#36556E" stroke="{INK}" stroke-width="4.5">
      <rect x="-215" y="-155" width="52" height="44" rx="4"/>
      <rect x="-135" y="-155" width="52" height="44" rx="4"/>
      <rect x="-55" y="-155" width="52" height="44" rx="4"/>
      <rect x="25" y="-155" width="52" height="44" rx="4"/>
      <rect x="105" y="-155" width="52" height="44" rx="4"/>
    </g>
    <!-- Giant Black & Red Steel Hull -->
    <path d="M -385 -55 L 385 -55 L 345 145 L -345 145 Z" fill="url(#a07Hull)" stroke="{INK}" stroke-width="8.5" stroke-linejoin="round"/>
    <!-- Iconic Red Lower Anti-Fouling Hull Band -->
    <path d="M -358 88 L 358 88 L 332 238 L -332 238 Z" fill="#B53126" stroke="{INK}" stroke-width="8.5" stroke-linejoin="round"/>
    <!-- White Plimsoll Accent Stripe -->
    <line x1="-355" y1="88" x2="355" y2="88" stroke="#F4EFE6" stroke-width="7"/>
    <!-- Painted Hull Label -->
    <text x="0" y="34" text-anchor="middle" fill="#F4EFE6" font-family="{FONT_FAMILY}" font-weight="900" font-size="42" letter-spacing="4">PLTD APUNG</text>
  </g>

  <!-- Lush Rebuilt Garden Bushes Framing Bottom Sides -->
  <g fill="#45783E" stroke="{INK}" stroke-width="5.5">
    <circle cx="45" cy="1465" r="78"/>
    <circle cx="130" cy="1485" r="58"/>
    <circle cx="1025" cy="1465" r="82"/>
    <circle cx="940" cy="1490" r="56"/>
  </g>

  {narrator_cat}
  {kitten_cat}
</g>"##,
        bx1 = b1x - 18.0,
        bxm = b1x - 8.0,
        bx2 = b1x,
        bxm2 = b1x + 8.0,
        bx3 = b1x + 18.0,
        by1 = b1y + w1,
        bym = b1y - 9.0,
        by2 = b1y,
    );

    let mut hud = format!(
        r##"<g>
  <g transform="translate(540,152) scale({title_pop:.4})">
    <rect x="-330" y="-34" width="660" height="84" rx="20" fill="#000000" opacity="0.42"/>
    <rect x="-330" y="-42" width="660" height="84" rx="20" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="-4" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="29" letter-spacing="1.6">2006 – SEKARANG • ACEH BANGKIT</text>
    <text x="0" y="29" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="800" font-size="22" letter-spacing="1.4">REHABILITASI &amp; REKONSTRUKSI KOTA</text>
  </g>
"##
    );

    if sf >= len * 0.42 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,320) scale({ship_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="14" stroke-linejoin="round">PLTD APUNG</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">PLTD APUNG</text>
    <rect x="-320" y="18" width="640" height="48" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="50" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="23" letter-spacing="1.2">SAKSI BISU DI TENGAH KOTA BANDA ACEH</text>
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

/// Shot 08: Poignant Golden-Hour Sunset Finale — Museum Tsunami Aceh (23 Feb 2009) & 26 Desember Tribute!
fn build_shot08_museum_dusk(sf: f64, len: f64, fps: f64) -> SceneFrame {
    // Slow emotional pull-back camera!
    let cam_zoom = interpolate(sf, &[0.0, len], &[1.10, 1.01]);
    let cam_pan_y = interpolate(sf, &[0.0, len], &[-14.0, 12.0]);

    let museum_pop = spring((sf - 10.0).max(0.0), fps, 13.0, 185.0, 1.0);
    let tribute_start = len * 0.40;
    let tribute_pop = spring((sf - tribute_start).max(0.0), fps, 13.0, 175.0, 1.0);

    // Mochi Cat Family sitting side-by-side in back-view silhouette on the stone promenade facing the Museum!
    let male_cat = render_cat(&CatSpec {
        x: 345.0,
        y: 1685.0,
        scale: 1.02,
        flip_x: false,
        back_view: true,
        gender: CatGender::Male,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::PeciAndScarf,
        frame: sf,
        phase: 0.0,
        walking: false,
        rim_light: Some("#FFB968"),
    });
    let kitten_cat = render_cat(&CatSpec {
        x: 525.0,
        y: 1712.0,
        scale: 0.66,
        flip_x: false,
        back_view: true,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::None,
        frame: sf,
        phase: 9.0,
        walking: false,
        rim_light: Some("#FFB968"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 695.0,
        y: 1690.0,
        scale: 0.96,
        flip_x: false,
        back_view: true,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: sf,
        phase: 17.0,
        walking: false,
        rim_light: Some("#FFB968"),
    });

    let mut world = String::with_capacity(7_500);
    world.push_str(
        r##"<g>
  <defs>
    <linearGradient id="a08Sunset" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#2B2447"/>
      <stop offset="32%" stop-color="#693E5E"/>
      <stop offset="64%" stop-color="#C9695B"/>
      <stop offset="88%" stop-color="#F2A963"/>
      <stop offset="100%" stop-color="#FFE09C"/>
    </linearGradient>
    <linearGradient id="a08Pool" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#C9735A"/>
      <stop offset="38%" stop-color="#4A3248"/>
      <stop offset="100%" stop-color="#1E1826"/>
    </linearGradient>
    <radialGradient id="a08SunGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF7D6" stop-opacity="0.92"/>
      <stop offset="45%" stop-color="#FFBA66" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#FF8A4C" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="a08CloudWarm" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFD093" stop-opacity="0.42"/>
      <stop offset="65%" stop-color="#9A5362" stop-opacity="0.18"/>
      <stop offset="100%" stop-color="#693E5E" stop-opacity="0"/>
    </radialGradient>
  </defs>

  <!-- Breathtaking Makoto Shinkai Golden-Hour Dusk Sky -->
  <rect x="-120" y="-120" width="1320" height="1220" fill="url(#a08Sunset)"/>
  <circle cx="540" cy="835" r="320" fill="url(#a08SunGlow)"/>
  <circle cx="540" cy="845" r="88" fill="#FFF4CC" opacity="0.94"/>
  <circle cx="230" cy="490" r="210" fill="url(#a08CloudWarm)"/>
  <circle cx="850" cy="540" r="230" fill="url(#a08CloudWarm)"/>

  <!-- Tranquil Reflecting Pool -->
  <rect x="-120" y="1065" width="1320" height="580" fill="url(#a08Pool)"/>
  <!-- Shimmering Golden Water Reflection Ripples -->
  <g stroke="#FFD48C" stroke-linecap="round" opacity="0.46">
    <line x1="360" y1="1125" x2="720" y2="1125" stroke-width="6"/>
    <line x1="410" y1="1165" x2="670" y2="1165" stroke-width="5"/>
    <line x1="445" y1="1205" x2="635" y2="1205" stroke-width="4"/>
    <line x1="470" y1="1245" x2="610" y2="1245" stroke-width="3.5"/>
  </g>

  <!-- === ICONIC MUSEUM TSUNAMI ACEH (RIDWAN KAMIL, 2009) === -->
  <g transform="translate(540,955)">
    <!-- Water Reflection Silhouette Beneath -->
    <path d="M -390 118 Q 0 185 390 118 L 350 225 Q 0 265 -350 225 Z" fill="#1C1421" opacity="0.42"/>
    <!-- Support Pillars Over Reflecting Pool -->
    <g fill="#2C2230" stroke="{INK}" stroke-width="5">
      <rect x="-270" y="52" width="26" height="72"/>
      <rect x="-120" y="58" width="26" height="66"/>
      <rect x="94" y="58" width="26" height="66"/>
      <rect x="244" y="52" width="26" height="72"/>
    </g>
    <!-- Graceful Ship-Like Curved Woven Saman-Lattice Facade -->
    <path d="M -420 -68 Q 0 -138 420 -68 L 372 68 Q 0 102 -372 68 Z"
          fill="#3E2D38" stroke="{INK}" stroke-width="8" stroke-linejoin="round"/>
    <!-- Warm Glowing Interior Architectural Light Behind Lattice -->
    <path d="M -385 -45 Q 0 -106 385 -45 L 348 48 Q 0 78 -348 48 Z"
          fill="#FFBE66" opacity="0.72"/>
    <!-- Iconic Acehnese Saman-Dance Geometric Lattice Overlay -->
    <g stroke="#2C1E26" stroke-width="5.5" opacity="0.92">
      <line x1="-340" y1="-55" x2="-270" y2="55"/>
      <line x1="-260" y1="-72" x2="-190" y2="62"/>
      <line x1="-180" y1="-84" x2="-110" y2="66"/>
      <line x1="-100" y1="-92" x2="-30" y2="68"/>
      <line x1="-20" y1="-94" x2="50" y2="68"/>
      <line x1="60" y1="-92" x2="130" y2="66"/>
      <line x1="140" y1="-84" x2="210" y2="62"/>
      <line x1="220" y1="-72" x2="290" y2="55"/>
      <line x1="300" y1="-55" x2="360" y2="42"/>
      <!-- Cross diagonals -->
      <line x1="-270" y1="-68" x2="-340" y2="48"/>
      <line x1="-190" y1="-82" x2="-260" y2="58"/>
      <line x1="-110" y1="-90" x2="-180" y2="64"/>
      <line x1="-30" y1="-94" x2="-100" y2="68"/>
      <line x1="50" y1="-94" x2="-20" y2="68"/>
      <line x1="130" y1="-90" x2="60" y2="66"/>
      <line x1="210" y1="-82" x2="140" y2="62"/>
      <line x1="290" y1="-68" x2="220" y2="55"/>
    </g>
    <!-- Curved Roof Rim Highlight -->
    <path d="M -420 -68 Q 0 -138 420 -68" fill="none" stroke="#FFE2A8" stroke-width="6" stroke-linecap="round"/>
  </g>

  <!-- Stone Promenade Terrace Foreground -->
  <path d="M -120 1545 Q 540 1510 1200 1545 L 1200 2040 L -120 2040 Z" fill="#2A2029" stroke="{INK}" stroke-width="7"/>
  <path d="M -120 1550 Q 540 1515 1200 1550" fill="none" stroke="#8C6668" stroke-width="5" opacity="0.72"/>
"##,
    );

    // Floating Golden Prayer Fireflies / Light Motes rising gently into the twilight
    for i in 0..14 {
        let cyc = ((sf * 0.55 + i as f64 * 17.0) % 140.0) / 140.0;
        let fx = 95.0 + (i as f64 * 72.0) + (cyc * PI * 2.0 + i as f64).sin() * 34.0;
        let fy = interpolate(cyc, &[0.0, 1.0], &[1520.0, 420.0]);
        let r = 4.0 + (i % 3) as f64 * 2.2;
        let op = interpolate(cyc, &[0.0, 0.25, 0.78, 1.0], &[0.0, 0.90, 0.65, 0.0]);
        let _ = write!(
            world,
            r##"  <circle cx="{fx:.1}" cy="{fy:.1}" r="{r:.1}" fill="#FFE494" opacity="{op:.3}"/>
"##
        );
    }

    world.push_str(&male_cat);
    world.push_str(&kitten_cat);
    world.push_str(&female_cat);
    world.push_str("</g>");

    let mut hud = String::with_capacity(2048);
    hud.push_str("<g>");
    if sf < tribute_start + 16.0 {
        let fade = interpolate(sf, &[tribute_start - 10.0, tribute_start + 14.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,198) scale({museum_pop:.4})" opacity="{fade:.3}">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.82" font-family="{FONT_FAMILY}" font-weight="900" font-size="68" stroke="{INK}" stroke-width="14" stroke-linejoin="round">MUSEUM TSUNAMI</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="68" stroke="{INK}" stroke-width="14" stroke-linejoin="round" paint-order="stroke fill">MUSEUM TSUNAMI</text>
    <rect x="-315" y="18" width="630" height="50" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="4.5"/>
    <text x="0" y="51" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24" letter-spacing="1.4">23 FEBRUARI 2009 • RANCANGAN RIDWAN KAMIL</text>
  </g>
"##
        );
    }
    if sf >= tribute_start {
        let _ = write!(
            hud,
            r##"  <!-- Poignant Closing Title Tribute Card -->
  <g transform="translate(540,255) scale({tribute_pop:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{INK}" opacity="0.85" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="15" stroke-linejoin="round">26 DESEMBER 2004</text>
    <text x="0" y="0" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">26 DESEMBER 2004</text>
    <rect x="-370" y="20" width="740" height="54" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="0" y="55" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="23" letter-spacing="1.3">KESAKSIAN DARI PAGI KELABU • MERAWAT DAMAI</text>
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
