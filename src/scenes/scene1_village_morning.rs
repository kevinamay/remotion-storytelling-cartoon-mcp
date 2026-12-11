use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 1: Lush Painterly Golden Morning in Porong + Male & Female Mochi Cats -> Earthquake & Mud Blowout
pub fn render_svg(frame: f64, fps: f64) -> String {
    let crack_progress = interpolate(frame, &[342.0, 392.0], &[0.0, 1.0]);
    let erupt_progress = interpolate(frame, &[402.0, 456.0], &[0.0, 1.0]);

    // Smooth cinematic dolly-in + earthquake camera shake + subtle Dutch tilt on rupture
    let base_zoom = interpolate(frame, &[0.0, 290.0, 360.0, 462.0], &[1.02, 1.08, 1.12, 1.22]);
    let pan_x = interpolate(frame, &[0.0, 300.0, 462.0], &[18.0, -10.0, -34.0]);
    let shake_intensity = if frame < 300.0 {
        0.0
    } else {
        interpolate(frame, &[300.0, 355.0, 415.0, 462.0], &[2.5, 12.0, 19.0, 13.0])
    };
    let shake_x = (frame * 2.7).sin() * shake_intensity;
    let shake_y = (frame * 3.4).cos() * shake_intensity * 0.7;
    let tilt_deg = if frame < 340.0 {
        0.0
    } else {
        (frame * 1.1).sin() * interpolate(frame, &[340.0, 415.0, 462.0], &[0.0, 1.8, 0.8])
    };

    let smoke_overlay = interpolate(frame, &[382.0, 460.0], &[0.0, 0.30]);
    let cloud_drift = frame * 0.42;
    let cloud1_x = (cloud_drift % 1400.0) - 220.0;
    let cloud2_x = ((cloud_drift * 0.65 + 540.0) % 1400.0) - 220.0;
    let palm_sway = (frame * 0.055).sin() * 4.5;
    let grass_sway = (frame * 0.08).sin() * 6.0;

    // Cats walk happily along the curved path until frame 338, then leap in shock!
    let is_shocked = frame >= 342.0;
    let male_x = interpolate(frame, &[0.0, 338.0], &[145.0, 295.0]);
    let female_x = interpolate(frame, &[0.0, 338.0], &[280.0, 425.0]);
    let male_y = 1235.0 + (male_x * 0.012).sin() * 14.0;
    let female_y = 1265.0 + (female_x * 0.012).cos() * 12.0;

    let shock_pop = spring((frame - 344.0).max(0.0), fps, 10.0, 240.0, 1.0);
    let badge_pop = spring((frame - 14.0).max(0.0), fps, 14.0, 160.0, 1.0);

    let male_cat = render_cat(&CatSpec {
        x: male_x,
        y: male_y,
        scale: 1.08,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: if is_shocked { CatEmotion::Shocked } else { CatEmotion::Peaceful },
        accessory: CatAccessory::CapingAndSarong,
        frame,
        phase: 0.0,
        walking: !is_shocked,
        rim_light: Some("#FFE9A8"),
    });

    let female_cat = render_cat(&CatSpec {
        x: female_x,
        y: female_y,
        scale: 0.96,
        flip_x: is_shocked, // turns right toward eruption when shocked, or walks beside male
        back_view: false,
        gender: CatGender::Female,
        emotion: if is_shocked { CatEmotion::Shocked } else { CatEmotion::Peaceful },
        accessory: CatAccessory::RibbonAndBasket,
        frame,
        phase: 17.0,
        walking: !is_shocked,
        rim_light: Some("#FFF3C4"),
    });

    // Flapping silhouette birds drifting across the morning sky
    let bird_x = (frame * 1.15 + 110.0) % 1280.0 - 100.0;
    let wing = (frame * 0.25).sin() * 9.0;

    let mut out = String::with_capacity(18_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s1SkyRich" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#2D74B8"/>
      <stop offset="38%" stop-color="#69B3E5"/>
      <stop offset="72%" stop-color="#F7D99C"/>
      <stop offset="100%" stop-color="#F5AE62"/>
    </linearGradient>
    <radialGradient id="s1SunAura" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFFCE0" stop-opacity="0.95"/>
      <stop offset="35%" stop-color="#FFD46B" stop-opacity="0.45"/>
      <stop offset="100%" stop-color="#FFAE42" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s1GodRay" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF5C2" stop-opacity="0.24"/>
      <stop offset="100%" stop-color="#FFF5C2" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="s1MtnFar" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#6E8EAA"/>
      <stop offset="100%" stop-color="#A8C1CE"/>
    </linearGradient>
    <linearGradient id="s1MtnMid" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#4B7B7E"/>
      <stop offset="100%" stop-color="#7EA698"/>
    </linearGradient>
    <linearGradient id="s1Mist" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF3D4" stop-opacity="0"/>
      <stop offset="55%" stop-color="#FFF3D4" stop-opacity="0.48"/>
      <stop offset="100%" stop-color="#FFF3D4" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="s1Terrace1" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#8FD454"/>
      <stop offset="100%" stop-color="#68AD3A"/>
    </linearGradient>
    <linearGradient id="s1Terrace2" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#74BE42"/>
      <stop offset="100%" stop-color="#4C8D2B"/>
    </linearGradient>
    <linearGradient id="s1Terrace3" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#589E34"/>
      <stop offset="100%" stop-color="#31631D"/>
    </linearGradient>
    <linearGradient id="s1DirtPath" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#E5C083"/>
      <stop offset="100%" stop-color="#B5894E"/>
    </linearGradient>
    <linearGradient id="s1MudJet" x1="0" y1="1" x2="0" y2="0">
      <stop offset="0%" stop-color="#2E2520"/>
      <stop offset="52%" stop-color="#5B4D43"/>
      <stop offset="100%" stop-color="#8D7C6E"/>
    </linearGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#2D74B8"/>

  <!-- Dynamic Camera Group -->
  <g transform="translate(560,1140) rotate({tilt_deg:.2}) scale({base_zoom:.4}) translate({tx:.2},{ty:.2})">
    <rect x="-80" y="-80" width="1240" height="1220" fill="url(#s1SkyRich)"/>

    <!-- Warm Morning Sun + Atmospheric God-Rays -->
    <g transform="translate(860,415)">
      <circle cx="0" cy="0" r="290" fill="url(#s1SunAura)"/>
      <polygon points="-25,10 -560,720 -380,740 15,20" fill="url(#s1GodRay)"/>
      <polygon points="10,20 -240,760 -40,770 40,25" fill="url(#s1GodRay)"/>
      <circle cx="0" cy="0" r="88" fill="#FFF2A6" stroke="#EFA83B" stroke-width="5"/>
      <circle cx="-18" cy="-18" r="34" fill="#FFFFFF" opacity="0.5"/>
    </g>

    <!-- Soft Layered Painterly Clouds -->
    <g transform="translate({cloud1_x:.2},230)" opacity="0.92">
      <path d="M 35 76 C 5 76 -4 52 18 36 C 28 8 76 0 105 18 C 138 -8 198 6 208 40 C 238 42 244 76 212 76 Z" fill="#FFFDF5" stroke="{INK}" stroke-width="5" stroke-linejoin="round"/>
      <path d="M 24 68 Q 120 58 214 68" fill="none" stroke="#F4D8B0" stroke-width="11" stroke-linecap="round"/>
    </g>
    <g transform="translate({cloud2_x:.2},395)" opacity="0.86">
      <path d="M 20 56 C 2 56 0 36 20 26 C 32 6 72 4 92 20 C 118 8 152 22 152 44 C 168 46 168 56 146 56 Z" fill="#FFFDF6" stroke="{INK}" stroke-width="4.5" stroke-linejoin="round"/>
    </g>

    <!-- Flying Morning Birds -->
    <g stroke="#294866" stroke-width="4.5" stroke-linecap="round" fill="none" opacity="0.72">
      <path d="M {b1:.1} 490 Q {b1a:.1} {bw1:.1} {b1b:.1} 492 Q {b1c:.1} {bw1:.1} {b1d:.1} 490"/>
      <path d="M {b2:.1} 525 Q {b2a:.1} {bw2:.1} {b2b:.1} 527 Q {b2c:.1} {bw2:.1} {b2d:.1} 525"/>
      <path d="M {b3:.1} 468 Q {b3a:.1} {bw3:.1} {b3b:.1} 470 Q {b3c:.1} {bw3:.1} {b3d:.1} 468"/>
    </g>

    <!-- Far Misty East Java Mountain Range -->
    <path d="M -80 940 L 145 730 Q 225 655 310 725 L 540 895 L 740 675 Q 830 595 920 670 L 1180 940 Z"
      fill="url(#s1MtnFar)" stroke="#3D596E" stroke-width="6" stroke-linejoin="round"/>
    <!-- Sunlit mountain ridge facet -->
    <path d="M 830 622 L 920 670 L 1045 805 L 895 795 L 840 715 Z" fill="#FBE1A8" opacity="0.32"/>

    <!-- Midground Forested Foothills -->
    <path d="M -80 980 Q 170 815 445 905 Q 720 800 1160 935 L 1160 1100 L -80 1100 Z"
      fill="url(#s1MtnMid)" stroke="{INK}" stroke-width="6"/>

    <!-- Soft Golden Morning Mist Band -->
    <rect x="-80" y="810" width="1240" height="170" fill="url(#s1Mist)"/>

    <!-- Rolling Lush Green Village Slope -->
    <path d="M -80 985 Q 290 915 620 965 Q 890 925 1160 980 L 1160 1140 L -80 1140 Z"
      fill="#599B44" stroke="{INK}" stroke-width="7"/>

    <!-- Lush Tree Clusters Behind Village -->
    <g fill="#3E7C36" stroke="{INK}" stroke-width="6">
      <circle cx="52" cy="915" r="56"/>
      <circle cx="105" cy="905" r="48"/>
      <circle cx="575" cy="925" r="52"/>
      <circle cx="628" cy="915" r="44"/>
      <circle cx="1035" cy="910" r="62"/>
    </g>

    <!-- Detailed Kampung House 1 (Left) -->
    <g transform="translate(88,835)">
      <ellipse cx="95" cy="176" rx="108" ry="16" fill="#2A5820" opacity="0.45"/>
      <rect x="20" y="76" width="152" height="98" rx="5" fill="#F7ECD4" stroke="{INK}" stroke-width="6.5"/>
      <rect x="132" y="76" width="40" height="98" fill="#DEC8A4"/>
      <!-- Timber foundation & porch beam -->
      <rect x="16" y="160" width="160" height="14" rx="3" fill="#784E2F" stroke="{INK}" stroke-width="5"/>
      <rect x="20" y="76" width="152" height="98" rx="5" fill="none" stroke="{INK}" stroke-width="6.5"/>
      <!-- Curved Javanese Terracotta Roof -->
      <path d="M -8 82 Q 46 42 96 6 Q 146 42 200 82 Z" fill="#D95936" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
      <path d="M 96 6 Q 146 42 200 82 L 146 82 Q 120 48 96 26 Z" fill="#AD3D21"/>
      <path d="M -8 82 Q 46 42 96 6 Q 146 42 200 82 Z" fill="none" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
      <!-- Door & Warm Glowing Window -->
      <rect x="44" y="106" width="38" height="58" rx="4" fill="#7D4C2B" stroke="{INK}" stroke-width="5.5"/>
      <circle cx="74" cy="136" r="3.5" fill="#FBC50F"/>
      <rect x="102" y="104" width="44" height="38" rx="4" fill="#FFE699" stroke="{INK}" stroke-width="5.5"/>
      <line x1="124" y1="104" x2="124" y2="142" stroke="{INK}" stroke-width="4"/>
      <line x1="102" y1="123" x2="146" y2="123" stroke="{INK}" stroke-width="4"/>
    </g>

    <!-- Detailed Kampung House 2 (Joglo Style, Right) -->
    <g transform="translate(625,810)">
      <ellipse cx="118" cy="196" rx="134" ry="18" fill="#2A5820" opacity="0.45"/>
      <rect x="24" y="88" width="188" height="106" rx="5" fill="#FAF0DA" stroke="{INK}" stroke-width="6.5"/>
      <rect x="164" y="88" width="48" height="106" fill="#E0CAA7"/>
      <rect x="18" y="182" width="200" height="14" rx="3" fill="#784E2F" stroke="{INK}" stroke-width="5"/>
      <rect x="24" y="88" width="188" height="106" rx="5" fill="none" stroke="{INK}" stroke-width="6.5"/>
      <path d="M -8 96 L 60 22 L 176 22 L 244 96 Z" fill="#E3673D" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
      <path d="M 176 22 L 244 96 L 182 96 L 154 22 Z" fill="#B54221"/>
      <path d="M -8 96 L 60 22 L 176 22 L 244 96 Z" fill="none" stroke="{INK}" stroke-width="7" stroke-linejoin="round"/>
      <line x1="56" y1="22" x2="180" y2="22" stroke="#FFE2A8" stroke-width="5" stroke-linecap="round"/>
      <rect x="54" y="120" width="42" height="66" rx="4" fill="#744627" stroke="{INK}" stroke-width="5.5"/>
      <rect x="116" y="116" width="48" height="40" rx="4" fill="#FFE699" stroke="{INK}" stroke-width="5.5"/>
      <line x1="140" y1="116" x2="140" y2="156" stroke="{INK}" stroke-width="4"/>
    </g>

    <!-- Swaying Coconut Palm Tree (Right) -->
    <g transform="translate(945,1035) rotate({pt:.2})">
      <path d="M 0 0 Q -28 -145 -10 -290" fill="none" stroke="{INK}" stroke-width="28" stroke-linecap="round"/>
      <path d="M 0 0 Q -28 -145 -10 -290" fill="none" stroke="#9E6E44" stroke-width="15" stroke-linecap="round"/>
      <g transform="translate(-10,-290) rotate({palm_sway:.2})">
        <path d="M 0 0 Q -76 -38 -130 14 Q -58 -4 0 0 Z" fill="#3F9338" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
        <path d="M 0 0 Q -54 -84 -122 -62 Q -50 -42 0 0 Z" fill="#5CC24C" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
        <path d="M 0 0 Q 68 -74 130 -32 Q 58 -26 0 0 Z" fill="#5CC24C" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
        <path d="M 0 0 Q 80 -14 126 44 Q 54 12 0 0 Z" fill="#388031" stroke="{INK}" stroke-width="6" stroke-linejoin="round"/>
        <circle cx="-12" cy="14" r="14" fill="#6E4A25" stroke="{INK}" stroke-width="5"/>
        <circle cx="11" cy="18" r="13" fill="#825A2E" stroke="{INK}" stroke-width="5"/>
      </g>
    </g>

    <!-- === ORGANIC CURVED TERRACED RICE PADDIES (No flat rigid grid!) === -->
    <!-- Upper Terrace -->
    <path d="M -80 1010 Q 320 970 680 1015 Q 920 1035 1160 1005 L 1160 1230 L -80 1230 Z"
      fill="url(#s1Terrace1)" stroke="{INK}" stroke-width="7"/>
    <!-- Shimmering water reflection bands in rice terrace -->
    <path d="M 60 1068 Q 340 1044 610 1072" fill="none" stroke="#D7F49A" stroke-width="8" stroke-linecap="round" opacity="0.55"/>
    <path d="M 730 1075 Q 900 1060 1030 1078" fill="none" stroke="#D7F49A" stroke-width="7" stroke-linecap="round" opacity="0.48"/>

    <!-- Mid Terrace -->
    <path d="M -80 1175 Q 290 1125 650 1185 Q 930 1225 1160 1170 L 1160 1520 L -80 1520 Z"
      fill="url(#s1Terrace2)" stroke="{INK}" stroke-width="7"/>
    <!-- Organic curved earthen terrace bund lip -->
    <path d="M -80 1175 Q 290 1125 650 1185 Q 930 1225 1160 1170"
      fill="none" stroke="#A8DF6A" stroke-width="6" opacity="0.7"/>

    <!-- Lower Foreground Terrace -->
    <path d="M -80 1440 Q 360 1375 740 1455 Q 960 1495 1160 1430 L 1160 1980 L -80 1980 Z"
      fill="url(#s1Terrace3)" stroke="{INK}" stroke-width="7"/>

    <!-- Curved Warm Dirt Village Path (where the Mochi Cats walk!) -->
    <path d="M -60 1290 Q 220 1215 470 1285 Q 620 1325 565 1440 Q 485 1595 250 1960 L -60 1960 Z"
      fill="url(#s1DirtPath)" stroke="{INK}" stroke-width="7"/>
    <path d="M -40 1315 Q 220 1245 455 1308" fill="none" stroke="#F5DCB0" stroke-width="9" stroke-linecap="round" opacity="0.65"/>

    <!-- Swaying Rice Grass Tufts & Wildflowers -->
    <g stroke="#29591A" stroke-width="5.5" stroke-linecap="round" fill="none">
      <path d="M 85 1125 Q {g1:.1} 1095 {g1b:.1} 1080 M 95 1125 Q {g1c:.1} 1098 {g1d:.1} 1088"/>
      <path d="M 845 1135 Q {g2:.1} 1105 {g2b:.1} 1090 M 858 1135 Q {g2c:.1} 1108 {g2d:.1} 1095"/>
      <path d="M 140 1545 Q {g3:.1} 1505 {g3b:.1} 1485 M 155 1545 Q {g3c:.1} 1510 {g3d:.1} 1492"/>
      <path d="M 870 1565 Q {g4:.1} 1525 {g4b:.1} 1505 M 885 1565 Q {g4c:.1} 1530 {g4d:.1} 1510"/>
    </g>
    <!-- Cute tiny meadow flowers along path -->
    <circle cx="110" cy="1365" r="7" fill="#FFF2A8" stroke="{INK}" stroke-width="3"/>
    <circle cx="195" cy="1395" r="6" fill="#FF9EB5" stroke="{INK}" stroke-width="3"/>
    <circle cx="465" cy="1380" r="7" fill="#FFF2A8" stroke="{INK}" stroke-width="3"/>

    <!-- === SIGNATURE MOCHI CAT HERO CAST (Male Farmer + Female Villager) === -->
    {male_cat}
    {female_cat}
"##,
        tx = -560.0 + pan_x + shake_x,
        ty = -1140.0 + shake_y,
        pt = palm_sway * 0.4,
        b1 = bird_x,
        b1a = bird_x + 12.0,
        b1b = bird_x + 24.0,
        b1c = bird_x + 36.0,
        b1d = bird_x + 48.0,
        bw1 = 480.0 + wing,
        b2 = bird_x - 70.0,
        b2a = bird_x - 58.0,
        b2b = bird_x - 46.0,
        b2c = bird_x - 34.0,
        b2d = bird_x - 22.0,
        bw2 = 516.0 - wing * 0.8,
        b3 = bird_x + 58.0,
        b3a = bird_x + 68.0,
        b3b = bird_x + 78.0,
        b3c = bird_x + 88.0,
        b3d = bird_x + 98.0,
        bw3 = 460.0 + wing * 0.7,
        g1 = 85.0 + grass_sway,
        g1b = 80.0 + grass_sway * 1.4,
        g1c = 98.0 + grass_sway,
        g1d = 104.0 + grass_sway * 1.3,
        g2 = 845.0 + grass_sway,
        g2b = 840.0 + grass_sway * 1.4,
        g2c = 862.0 + grass_sway,
        g2d = 870.0 + grass_sway * 1.3,
        g3 = 140.0 + grass_sway,
        g3b = 132.0 + grass_sway * 1.5,
        g3c = 160.0 + grass_sway,
        g3d = 168.0 + grass_sway * 1.4,
        g4 = 870.0 + grass_sway,
        g4b = 862.0 + grass_sway * 1.5,
        g4c = 890.0 + grass_sway,
        g4d = 898.0 + grass_sway * 1.4,
    );

    // Comic "!" Alert Burst above the two shocked cats
    if is_shocked {
        let _ = write!(
            out,
            r##"    <g transform="translate(362,1042) scale({shock_pop:.4})">
      <circle cx="0" cy="0" r="36" fill="{YELLOW}" stroke="{INK}" stroke-width="7"/>
      <rect x="-6.5" y="-21" width="13" height="25" rx="5" fill="{INK}"/>
      <circle cx="0" cy="15" r="6.5" fill="{INK}"/>
    </g>
"##
        );
    }

    // Ground Rupture Crack + Flying Dirt Clods (Right Paddy)
    if crack_progress > 0.0 {
        let _ = write!(
            out,
            r##"    <g transform="translate(720,1275)">
      <ellipse cx="0" cy="14" rx="{rx1:.2}" ry="{ry1:.2}" fill="#4A3B31" stroke="{INK}" stroke-width="8"/>
      <path d="M 0 0 L {c1x:.2} {c1y:.2} L {c2x:.2} {c2y:.2}" fill="none" stroke="{INK}" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M 0 0 L {c3x:.2} {c3y:.2} L {c4x:.2} {c4y:.2}" fill="none" stroke="{INK}" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"/>
      <path d="M -18 10 L {c5x:.2} {c5y:.2}" fill="none" stroke="{INK}" stroke-width="9" stroke-linecap="round"/>
      <ellipse cx="0" cy="14" rx="{rx2:.2}" ry="{ry2:.2}" fill="#1C1411"/>
    </g>
"##,
            rx1 = 172.0 * crack_progress,
            ry1 = 54.0 * crack_progress,
            c1x = -170.0 * crack_progress,
            c1y = 40.0 * crack_progress,
            c2x = -235.0 * crack_progress,
            c2y = 14.0 * crack_progress,
            c3x = 155.0 * crack_progress,
            c3y = -28.0 * crack_progress,
            c4x = 225.0 * crack_progress,
            c4y = 20.0 * crack_progress,
            c5x = -75.0 * crack_progress,
            c5y = 122.0 * crack_progress,
            rx2 = 122.0 * crack_progress,
            ry2 = 34.0 * crack_progress,
        );
    }

    // Volumetric Boiling Mud Geyser + Layered Steam Plumes
    if erupt_progress > 0.0 {
        let _ = write!(
            out,
            r##"    <g transform="translate(720,1282)">
      <!-- Volumetric Curling Hot Steam Plumes -->
      <g opacity="{sop:.3}" transform="translate(0,{sy:.2}) scale({ss:.4})">
        <circle cx="-78" cy="18" r="90" fill="#E3DFD8" stroke="{INK}" stroke-width="6.5"/>
        <circle cx="72" cy="-12" r="98" fill="#EFECE6" stroke="{INK}" stroke-width="6.5"/>
        <circle cx="0" cy="-84" r="84" fill="#FFFFFF" stroke="{INK}" stroke-width="6.5"/>
        <circle cx="-25" cy="-42" r="56" fill="#F9F7F2"/>
      </g>
      <!-- Mud Column Jet -->
      <path d="M -94 0 Q -54 {m1:.2} -82 {m2:.2} Q 0 {m3:.2} 84 {m4:.2} Q 54 {m5:.2} 94 0 Z" fill="url(#s1MudJet)" stroke="{INK}" stroke-width="9" stroke-linejoin="round"/>
      <path d="M -28 -22 Q -14 {h1:.2} -24 {h2:.2}" fill="none" stroke="#A69484" stroke-width="15" stroke-linecap="round"/>
      <!-- Flying Mud Splash Droplets & Clods -->
      <circle cx="{d1x:.2}" cy="{d1y:.2}" r="24" fill="#5A4B42" stroke="{INK}" stroke-width="6.5"/>
      <circle cx="{d2x:.2}" cy="{d2y:.2}" r="28" fill="#5A4B42" stroke="{INK}" stroke-width="6.5"/>
      <circle cx="{d3x:.2}" cy="{d3y:.2}" r="19" fill="#6F5F53" stroke="{INK}" stroke-width="6"/>
      <circle cx="{d4x:.2}" cy="{d4y:.2}" r="17" fill="#4B3E36" stroke="{INK}" stroke-width="6"/>
    </g>
"##,
            sop = erupt_progress * 0.92,
            sy = -405.0 * erupt_progress,
            ss = 0.58 + erupt_progress * 0.68,
            m1 = -225.0 * erupt_progress,
            m2 = -425.0 * erupt_progress,
            m3 = -505.0 * erupt_progress,
            m4 = -418.0 * erupt_progress,
            m5 = -220.0 * erupt_progress,
            h1 = -205.0 * erupt_progress,
            h2 = -375.0 * erupt_progress,
            d1x = -148.0 * erupt_progress,
            d1y = -325.0 * erupt_progress,
            d2x = 152.0 * erupt_progress,
            d2y = -295.0 * erupt_progress,
            d3x = -48.0 * erupt_progress,
            d3y = -530.0 * erupt_progress,
            d4x = 88.0 * erupt_progress,
            d4y = -492.0 * erupt_progress,
        );
    }

    let _ = write!(
        out,
        r##"    <rect x="-80" y="-80" width="1240" height="2080" fill="#2A1F18" opacity="{smoke_overlay:.3}"/>
  </g>

  <!-- Top Date & Location Storytelling Badge -->
  <g transform="translate(540,118) scale({badge_pop:.4})">
    <rect x="-360" y="-32" width="720" height="78" rx="24" fill="{INK}" opacity="0.82" transform="translate(0,10)"/>
    <rect x="-360" y="-42" width="720" height="78" rx="24" fill="{YELLOW}" stroke="{INK}" stroke-width="7"/>
    <text x="0" y="10" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="35" letter-spacing="1.5">29 MEI 2006 • PORONG, SIDOARJO</text>
  </g>
</g>"##
    );

    out
}
