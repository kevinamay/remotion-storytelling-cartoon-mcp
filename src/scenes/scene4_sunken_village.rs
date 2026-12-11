use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{FONT_FAMILY, INK, YELLOW};
use std::f64::consts::PI;
use std::fmt::Write;

/// Act 4: Breathtaking Dusk Sunset Finale + Mochi Cat Family (Male + Female + Kitten) on Tanggul
pub fn render_svg(local_frame: f64, fps: f64) -> String {
    let camera_scale = interpolate(local_frame, &[0.0, 815.0], &[1.15, 1.0]);
    let mud_rise = interpolate(local_frame, &[0.0, 260.0], &[0.0, 26.0]);

    let desa_pop = spring((local_frame - 18.0).max(0.0), fps, 13.0, 180.0, 1.0);
    let years_pop = spring((local_frame - 405.0).max(0.0), fps, 13.0, 180.0, 1.0);
    let closing_opacity = interpolate(local_frame, &[595.0, 650.0], &[0.0, 1.0]);

    let ripple_shift = (local_frame * 0.05).sin() * 14.0;
    let grass_sway = (local_frame * 0.06).sin() * 5.0;

    let horizon_steam: [(f64, f64, f64); 3] = [(540.0, 0.0, 1.0), (615.0, 45.0, 0.8), (480.0, 85.0, 0.9)];
    let fireflies: [(f64, f64, f64); 7] = [
        (140.0, 620.0, 0.55),
        (350.0, 490.0, 0.42),
        (760.0, 540.0, 0.50),
        (920.0, 690.0, 0.38),
        (615.0, 380.0, 0.48),
        (260.0, 1210.0, 0.32),
        (820.0, 1320.0, 0.35),
    ];

    // Heartwarming Mochi Cat Family standing together on the tanggul embankment gazing over the sunset!
    // Male Cat (Dad, black mochi with peci & fluttering crimson scarf)
    let dad_cat = render_cat(&CatSpec {
        x: 158.0,
        y: 1272.0,
        scale: 1.06,
        flip_x: false,
        back_view: true,
        gender: CatGender::Male,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::PeciAndScarf,
        frame: local_frame,
        phase: 0.0,
        walking: false,
        rim_light: Some("#FFD485"),
    });
    // Tiny Kitten nestled right between Mom and Dad!
    let kitten_cat = render_cat(&CatSpec {
        x: 248.0,
        y: 1304.0,
        scale: 0.58,
        flip_x: false,
        back_view: true,
        gender: CatGender::Kitten,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::None,
        frame: local_frame,
        phase: 22.0,
        walking: false,
        rim_light: Some("#FFE4A8"),
    });
    // Female Cat (Mom, cream-peach mochi with rose selendang & ribbon)
    let mom_cat = render_cat(&CatSpec {
        x: 336.0,
        y: 1294.0,
        scale: 0.94,
        flip_x: false,
        back_view: true,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: local_frame,
        phase: 11.0,
        walking: false,
        rim_light: Some("#FFD485"),
    });

    let mut out = String::with_capacity(15_000);
    let _ = write!(
        out,
        r##"<g>
  <defs>
    <linearGradient id="s4DuskSky" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#1E1938"/>
      <stop offset="32%" stop-color="#61334E"/>
      <stop offset="68%" stop-color="#D66846"/>
      <stop offset="100%" stop-color="#F8C26D"/>
    </linearGradient>
    <radialGradient id="s4SunGlow" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#FFF5C4" stop-opacity="0.98"/>
      <stop offset="40%" stop-color="#FF9E4F" stop-opacity="0.56"/>
      <stop offset="100%" stop-color="#FF7D3B" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s4MudLake" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#947B6A"/>
      <stop offset="38%" stop-color="#625249"/>
      <stop offset="100%" stop-color="#362D29"/>
    </linearGradient>
    <linearGradient id="s4Tanggul" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#684E3D"/>
      <stop offset="45%" stop-color="#3F2E25"/>
      <stop offset="100%" stop-color="#211713"/>
    </linearGradient>
  </defs>

  <rect x="0" y="0" width="1080" height="1920" fill="#1E1938"/>

  <g transform="translate(540,921.6) scale({camera_scale:.4}) translate(-540,-921.6)">
    <!-- Breathtaking Twilight Sky -->
    <rect x="-60" y="-60" width="1200" height="980" fill="url(#s4DuskSky)"/>

    <!-- Setting Sun & Warm Golden Horizon Aura -->
    <circle cx="555" cy="835" r="330" fill="url(#s4SunGlow)"/>
    <circle cx="555" cy="845" r="115" fill="#FFEDB3" stroke="#E89D46" stroke-width="5" opacity="0.96"/>

    <!-- Backlit Painterly Sunset Clouds -->
    <g opacity="0.68">
      <path d="M 45 485 Q 160 432 285 462 Q 385 428 455 485 Z" fill="#8C4252"/>
      <path d="M 65 485 Q 250 470 435 485" fill="none" stroke="#FFBC75" stroke-width="6" stroke-linecap="round"/>
      <path d="M 635 415 Q 785 362 915 395 Q 1005 372 1065 418 Z" fill="#7A3A50"/>
      <path d="M 655 416 Q 855 402 1045 416" fill="none" stroke="#FFB670" stroke-width="5.5" stroke-linecap="round"/>
    </g>
"##
    );

    // Distant persistent steam wisps rising across the sunset horizon
    for (idx, (sx, delay, s)) in horizon_steam.iter().enumerate() {
        let cycle = ((local_frame + delay) % 150.0) / 150.0;
        let y = interpolate(cycle, &[0.0, 1.0], &[855.0, 505.0]);
        let x = sx + (cycle * PI * 2.0 + idx as f64).sin() * 28.0;
        let sc = interpolate(cycle, &[0.0, 0.35, 1.0], &[0.35, 0.92, 1.48]) * s;
        let op = interpolate(cycle, &[0.0, 0.25, 0.8, 1.0], &[0.0, 0.46, 0.3, 0.0]);
        let _ = write!(
            out,
            r##"    <g transform="translate({x:.2},{y:.2}) scale({sc:.4})" opacity="{op:.3}">
      <circle cx="-18" cy="10" r="36" fill="#F2D7BD"/>
      <circle cx="18" cy="2" r="42" fill="#FCE6CF"/>
      <circle cx="0" cy="-22" r="34" fill="#FFF2E0"/>
    </g>
"##
        );
    }

    let _ = write!(
        out,
        r##"    <!-- Vast Sea of Rippling Mud -->
    <rect x="-60" y="{mud_y:.2}" width="1200" height="1120" fill="url(#s4MudLake)" stroke="{INK}" stroke-width="7.5"/>

    <!-- Shimmering Liquid-Gold Sunset Reflections on Mud Surface -->
    <ellipse cx="555" cy="905" rx="275" ry="24" fill="#F2AA6B" opacity="0.44"/>
    <ellipse cx="555" cy="958" rx="195" ry="17" fill="#E6985C" opacity="0.34"/>
    <ellipse cx="555" cy="1012" rx="125" ry="12" fill="#D98B55" opacity="0.26"/>

    <!-- Tilted Electric Poles + Sagging Wire + Perched Tiny Bird Silhouettes -->
    <g stroke="{INK}" stroke-width="8.5" stroke-linecap="round">
      <line x1="185" y1="812" x2="152" y2="1045"/>
      <line x1="145" y1="846" x2="218" y2="856"/>
      <line x1="875" y1="828" x2="902" y2="1055"/>
      <line x1="842" y1="860" x2="915" y2="852"/>
    </g>
    <path d="M 185 850 Q 520 960 875 856" fill="none" stroke="{INK}" stroke-width="4" opacity="0.68"/>
    <!-- Two tiny birds perched quietly on the sagging power line -->
    <circle cx="670" cy="898" r="6.5" fill="{INK}"/>
    <circle cx="686" cy="895" r="5.5" fill="{INK}"/>

    <!-- Submerged Mosque Dome with Golden Rim Light -->
    <g transform="translate(365,{mosque_y:.2})">
      <path d="M -38 45 Q -38 -15 0 -38 Q 38 -15 38 45 Z" fill="#466B62" stroke="{INK}" stroke-width="6.5"/>
      <path d="M 4 -34 Q 32 -12 34 40" fill="none" stroke="#F8C87A" stroke-width="4" opacity="0.7"/>
      <line x1="0" y1="-38" x2="0" y2="-66" stroke="{INK}" stroke-width="6"/>
      <circle cx="0" cy="-70" r="8" fill="{YELLOW}" stroke="{INK}" stroke-width="4"/>
    </g>

    <!-- Half-Submerged Kampung Rooftops ("kini tinggal atap") -->
    <g transform="translate(168,{r1_y:.2})">
      <path d="M 0 85 L 95 0 L 195 85 Z" fill="#B84B30" stroke="{INK}" stroke-width="7.5" stroke-linejoin="round"/>
      <path d="M 95 0 L 195 85 L 145 85 L 95 28 Z" fill="#8C331E"/>
      <path d="M 0 85 L 95 0 L 195 85 Z" fill="none" stroke="{INK}" stroke-width="7.5" stroke-linejoin="round"/>
      <line x1="95" y1="4" x2="188" y2="82" stroke="#F5B867" stroke-width="4" opacity="0.55"/>
      <ellipse cx="98" cy="86" rx="115" ry="18" fill="#544840" stroke="{INK}" stroke-width="5.5"/>
    </g>

    <g transform="translate(660,{r2_y:.2}) rotate(6)">
      <path d="M 0 92 L 60 12 L 190 12 L 250 92 Z" fill="#C75436" stroke="{INK}" stroke-width="7.5" stroke-linejoin="round"/>
      <path d="M 190 12 L 250 92 L 195 92 L 165 12 Z" fill="#91351E"/>
      <path d="M 0 92 L 60 12 L 190 12 L 250 92 Z" fill="none" stroke="{INK}" stroke-width="7.5" stroke-linejoin="round"/>
      <line x1="60" y1="12" x2="190" y2="12" stroke="#F8C87A" stroke-width="4.5" opacity="0.65"/>
      <ellipse cx="125" cy="94" rx="145" ry="20" fill="#4E423B" stroke="{INK}" stroke-width="5.5"/>
    </g>

    <!-- Subtle Mud Ripples -->
    <g stroke="#857467" stroke-width="5.5" stroke-linecap="round" fill="none" opacity="0.6">
      <path d="M {w1:.2} 1210 Q 250 1192 410 1210"/>
      <path d="M {w2:.2} 1255 Q 760 1238 940 1255"/>
      <path d="M {w3:.2} 1055 Q 485 1040 625 1055"/>
    </g>

    <!-- === FOREGROUND EARTHEN EMBANKMENT (TANGGUL PENAHAN) === -->
    <path d="M -60 1350 Q 270 1272 540 1392 Q 810 1485 1140 1405 L 1140 1980 L -60 1980 Z"
      fill="url(#s4Tanggul)" stroke="{INK}" stroke-width="9"/>
    <!-- Golden sunset rim along embankment ridge -->
    <path d="M -50 1358 Q 270 1280 540 1398 Q 810 1492 1130 1412"
      fill="none" stroke="#C99A6B" stroke-width="10" stroke-linecap="round"/>

    <!-- Swaying Evening Grass Blades on Embankment -->
    <g stroke="#29201B" stroke-width="5" stroke-linecap="round" fill="none">
      <path d="M 65 1352 Q {eg1:.1} 1318 {eg1b:.1} 1300 M 82 1350 Q {eg2:.1} 1322 {eg2b:.1} 1308"/>
      <path d="M 945 1428 Q {eg3:.1} 1392 {eg3b:.1} 1375 M 962 1425 Q {eg4:.1} 1395 {eg4b:.1} 1380"/>
    </g>
    <ellipse cx="95" cy="1445" rx="34" ry="18" fill="#47362C" stroke="{INK}" stroke-width="5.5"/>
    <ellipse cx="475" cy="1465" rx="28" ry="14" fill="#47362C" stroke="{INK}" stroke-width="5.5"/>
    <ellipse cx="890" cy="1515" rx="42" ry="20" fill="#3B2D25" stroke="{INK}" stroke-width="5.5"/>

    <!-- === HEARTWARMING MOCHI CAT FAMILY ON THE TANGGUL (Dad + Kitten + Mom) === -->
    {dad_cat}
    {mom_cat}
    {kitten_cat}
"##,
        mud_y = 860.0 - mud_rise * 0.4,
        mosque_y = 875.0 + mud_rise * 0.35,
        r1_y = 1020.0 + mud_rise * 0.6,
        r2_y = 1060.0 + mud_rise * 0.7,
        w1 = 90.0 + ripple_shift,
        w2 = 580.0 - ripple_shift,
        w3 = 340.0 + ripple_shift * 0.7,
        eg1 = 65.0 + grass_sway,
        eg1b = 58.0 + grass_sway * 1.4,
        eg2 = 84.0 + grass_sway,
        eg2b = 90.0 + grass_sway * 1.3,
        eg3 = 945.0 + grass_sway,
        eg3b = 938.0 + grass_sway * 1.4,
        eg4 = 964.0 + grass_sway,
        eg4b = 970.0 + grass_sway * 1.3,
    );

    // Glowing Evening Fireflies & Warm Sunset Dust Motes
    for (idx, (mx, my, speed)) in fireflies.iter().enumerate() {
        let x = (mx + local_frame * speed) % 1080.0;
        let y = my + (local_frame * 0.05 + idx as f64).sin() * 18.0;
        let op = 0.45 + (local_frame * 0.09 + idx as f64).sin() * 0.35;
        let _ = write!(
            out,
            r##"    <circle cx="{x:.2}" cy="{y:.2}" r="11" fill="#FFE699" opacity="{gop:.3}"/>
    <circle cx="{x:.2}" cy="{y:.2}" r="4.5" fill="#FFFDF0" opacity="{op:.3}"/>
"##,
            gop = op * 0.28,
        );
    }

    out.push_str("  </g>\n");

    // Stat Callout 1: 16 DESA
    if (18.0..400.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[360.0, 400.0], &[1.0, 0.0]);
        let _ = write!(
            out,
            r##"  <g transform="translate(58,295) scale({desa_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="start" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round">16 DESA</text>
    <text x="0" y="0" text-anchor="start" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="108" stroke="{INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">16 DESA</text>
    <rect x="0" y="20" width="352" height="52" rx="14" fill="{INK}" stroke="{YELLOW}" stroke-width="5"/>
    <text x="176" y="56" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="29" letter-spacing="1.5">TERENDAM LUMPUR</text>
  </g>
"##
        );
    }

    // Stat Callout 2: ~20 TAHUN
    if (405.0..610.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[575.0, 610.0], &[1.0, 0.0]);
        let _ = write!(
            out,
            r##"  <g transform="translate(1022,305) scale({years_pop:.4})" opacity="{op:.3}">
    <text x="0" y="10" text-anchor="end" fill="{INK}" opacity="0.78" font-family="{FONT_FAMILY}" font-weight="900" font-size="96" stroke="{INK}" stroke-width="15" stroke-linejoin="round">~20 TAHUN</text>
    <text x="0" y="0" text-anchor="end" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="96" stroke="{INK}" stroke-width="15" stroke-linejoin="round" paint-order="stroke fill">~20 TAHUN</text>
    <rect x="-395" y="20" width="395" height="52" rx="14" fill="#D93B2B" stroke="{INK}" stroke-width="5"/>
    <text x="-198" y="55" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.4">MASIH TERUS MENGALIR</text>
  </g>
"##
        );
    }

    // Closing Documentary Title Card
    if local_frame >= 595.0 {
        let _ = write!(
            out,
            r##"  <g transform="translate(540,262)" opacity="{closing_opacity:.3}">
    <text x="0" y="8" text-anchor="middle" fill="{INK}" opacity="0.65" font-family="{FONT_FAMILY}" font-weight="900" font-size="54" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round">LUMPUR LAPINDO</text>
    <text x="0" y="0" text-anchor="middle" fill="#FFF8E8" font-family="{FONT_FAMILY}" font-weight="900" font-size="54" letter-spacing="2" stroke="{INK}" stroke-width="10" stroke-linejoin="round" paint-order="stroke fill">LUMPUR LAPINDO</text>
    <rect x="-335" y="24" width="670" height="54" rx="16" fill="{INK}" opacity="0.82" stroke="{YELLOW}" stroke-width="4"/>
    <text x="0" y="61" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="800" font-size="27" letter-spacing="2">PORONG, SIDOARJO • 2006 – SEKARANG</text>
  </g>
"##
        );
    }

    out.push_str("</g>");
    out
}
