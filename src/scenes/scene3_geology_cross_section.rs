use crate::anim::{interpolate, spring};
use crate::cats::{render_cat, CatAccessory, CatEmotion, CatGender, CatSpec};
use crate::scenes::{CameraTransform, SceneFrame, FONT_FAMILY, INK, YELLOW};
use std::fmt::Write;

/// Act 3 (local 0..959): Fakta Ilmiah, SP3 Hukum & Drama Utang Dana Talangan (2007–2019)
/// Overcast submerged Tol Surabaya-Gempol & factory backdrop + 3 sequential documentary fact cards + Mochi Cats
pub fn build_scene(local_frame: f64, fps: f64) -> SceneFrame {
    // Key spoken local frames inside Act 3 (DP-aligned to real waveform):
    // 215: Nature Geoscience (kesalahan teknis pengeboran)
    // 458..567: Agustus 2009 -> SP3 dihentikan
    // 697..846: dana talangan Rp773 miliar -> membengkak >Rp2 triliun, belum dilunasi

    let cam_zoom = interpolate(local_frame, &[0.0, 480.0, 959.0], &[1.02, 1.08, 1.13]);
    let cam_pan_x = interpolate(local_frame, &[0.0, 959.0], &[16.0, -18.0]);
    let cam_pan_y = interpolate(local_frame, &[0.0, 959.0], &[8.0, -14.0]);

    let science_pop = spring((local_frame - 205.0).max(0.0), fps, 13.0, 190.0, 1.0);
    let sp3_pop = spring((local_frame - 470.0).max(0.0), fps, 12.0, 210.0, 1.0);
    let debt_pop = spring((local_frame - 685.0).max(0.0), fps, 12.0, 200.0, 1.0);

    // Somber Male & Female Mochi Cats standing on the cracked weathered foreground road shoulder
    let male_cat = render_cat(&CatSpec {
        x: 195.0,
        y: 1655.0,
        scale: 1.06,
        flip_x: false,
        back_view: false,
        gender: CatGender::Male,
        emotion: CatEmotion::Worried,
        accessory: CatAccessory::PeciAndScarf,
        frame: local_frame,
        phase: 8.0,
        walking: false,
        rim_light: Some("#D6DEE6"),
    });
    let female_cat = render_cat(&CatSpec {
        x: 885.0,
        y: 1665.0,
        scale: 1.00,
        flip_x: true,
        back_view: false,
        gender: CatGender::Female,
        emotion: CatEmotion::Emotional,
        accessory: CatAccessory::Selendang,
        frame: local_frame,
        phase: 29.0,
        walking: false,
        rim_light: Some("#DCE3EB"),
    });

    // Subtle atmospheric overcast mist drifting & gentle water reflection ripples
    let mist_x = (local_frame * 0.45) % 1200.0 - 100.0;
    let ripple_shift = (local_frame * 0.05).sin() * 14.0;

    let mut world = String::with_capacity(6_000);
    let _ = write!(
        world,
        r##"<g>
  <defs>
    <radialGradient id="s3Mist" cx="50%" cy="50%" r="50%">
      <stop offset="0%" stop-color="#E6EBF0" stop-opacity="0.32"/>
      <stop offset="100%" stop-color="#C9D2DC" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="s3CloudRay" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color="#FFF5DE" stop-opacity="0.16"/>
      <stop offset="100%" stop-color="#FFF5DE" stop-opacity="0"/>
    </linearGradient>
  </defs>

  <!-- Subtle Muted Shafts of Overcast Light -->
  <polygon points="780,320 560,1040 730,1040 920,340" fill="url(#s3CloudRay)"/>
  <polygon points="360,360 220,980 370,980 490,380" fill="url(#s3CloudRay)"/>

  <!-- Drifting Overcast Haze Over Distant Embankment -->
  <ellipse cx="{mist_x:.1}" cy="760" rx="340" ry="95" fill="url(#s3Mist)"/>

  <!-- Gentle Ripples in the Submerged Highway Water -->
  <g stroke="#CFD4D9" stroke-linecap="round" fill="none" opacity="0.28">
    <path d="M {r1:.1} 1230 Q 430 1225 {r1b:.1} 1230" stroke-width="4"/>
    <path d="M {r2:.1} 1355 Q 520 1350 {r2b:.1} 1355" stroke-width="3.5"/>
  </g>

  <!-- Grounded Somber Mochi Cats on Foreground Cracked Road Shoulder -->
  {male_cat}
  {female_cat}
</g>"##,
        r1 = 290.0 + ripple_shift,
        r1b = 570.0 + ripple_shift,
        r2 = 380.0 - ripple_shift * 0.8,
        r2b = 670.0 - ripple_shift * 0.8,
    );

    // HUD Layer: 3 Crisp Sequential Documentary Evidence Cards (one clean card at a time!)
    let mut hud = String::with_capacity(3200);
    hud.push_str("<g>");

    // Card 1 (local 205..480): Nature Geoscience — Kesalahan Teknis Pengeboran
    if (205.0..480.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[445.0, 480.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,260) scale({science_pop:.4})" opacity="{op:.3}">
    <rect x="-430" y="-82" width="860" height="174" rx="22" fill="#0E1117" opacity="0.84" stroke="{YELLOW}" stroke-width="5"/>
    <rect x="-430" y="-82" width="860" height="48" rx="18" fill="{YELLOW}"/>
    <text x="0" y="-49" text-anchor="middle" fill="{INK}" font-family="{FONT_FAMILY}" font-weight="900" font-size="25" letter-spacing="1.6">FAKTA ILMIAH • JURNAL NATURE GEOSCIENCE</text>
    <text x="0" y="18" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="42">KESALAHAN TEKNIS PENGEBORAN</text>
    <text x="0" y="64" text-anchor="middle" fill="#D4DCE6" font-family="{FONT_FAMILY}" font-weight="700" font-size="25">Disimpulkan mayoritas ahli geologi internasional</text>
  </g>
"##
        );
    }

    // Card 2 (local 470..695): SP3 Pidana — Dihentikan Agustus 2009
    if (470.0..695.0).contains(&local_frame) {
        let op = interpolate(local_frame, &[660.0, 695.0], &[1.0, 0.0]);
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,275) rotate(-1.5) scale({sp3_pop:.4})" opacity="{op:.3}">
    <rect x="-410" y="-86" width="820" height="182" rx="22" fill="#1A0E10" opacity="0.88" stroke="#E04334" stroke-width="6"/>
    <text x="0" y="-22" text-anchor="middle" fill="#FF6154" font-family="{FONT_FAMILY}" font-weight="900" font-size="78" letter-spacing="3">SP3 PIDANA</text>
    <rect x="-320" y="8" width="640" height="52" rx="14" fill="#D93B2B"/>
    <text x="0" y="43" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="27" letter-spacing="1.4">KASUS DIHENTIKAN • AGUSTUS 2009</text>
  </g>
"##
        );
    }

    // Card 3 (local 685..959): Utang Dana Talangan Negara Rp773 M -> >Rp2 Triliun
    if local_frame >= 685.0 {
        let _ = write!(
            hud,
            r##"  <g transform="translate(540,265) scale({debt_pop:.4})">
    <rect x="-445" y="-92" width="890" height="196" rx="22" fill="#121014" opacity="0.88" stroke="{YELLOW}" stroke-width="5.5"/>
    <text x="0" y="-44" text-anchor="middle" fill="#FFD97D" font-family="{FONT_FAMILY}" font-weight="800" font-size="26" letter-spacing="1.8">UTANG DANA TALANGAN NEGARA (2015)</text>
    <text x="0" y="26" text-anchor="middle" fill="{YELLOW}" font-family="{FONT_FAMILY}" font-weight="900" font-size="68">Rp773 M → &gt;Rp2 T</text>
    <rect x="-345" y="44" width="690" height="44" rx="12" fill="#D93B2B"/>
    <text x="0" y="74" text-anchor="middle" fill="#FFFFFF" font-family="{FONT_FAMILY}" font-weight="900" font-size="24" letter-spacing="1.2">MEMBENGKAK + BUNGA &amp; DENDA • BELUM LUNAS</text>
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
            pan_x: cam_pan_x as f32,
            pan_y: cam_pan_y as f32,
            tilt_deg: 0.0,
        },
        world_svg: world,
        hud_svg: hud,
    }
}
