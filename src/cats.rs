use std::fmt::Write;

/// Distinct, expressive Mochi Cat actors inspired by the signature chubby black cat style.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatGender {
    /// Sleek charcoal-black mochi cat with golden-rimmed eyes, white whiskers & masculine accessories
    Male,
    /// Warm cream-peach mochi cat with delicate eyelashes, rosy blush, pastel ribbon/selendang
    Female,
    /// Tiny chubby mochi kitten with extra-big sparkling eyes
    Kitten,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatEmotion {
    Peaceful,
    Shocked,
    Worried,
    Emotional,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CatAccessory {
    None,
    CapingAndSarong, // Male farmer
    RibbonAndBasket, // Female villager
    HardHat,         // Male rig worker
    PeciAndScarf,    // Male villager at dusk embankment
    Selendang,       // Female villager at dusk embankment
}

pub struct CatSpec {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub flip_x: bool,
    pub back_view: bool,
    pub gender: CatGender,
    pub emotion: CatEmotion,
    pub accessory: CatAccessory,
    pub frame: f64,
    pub phase: f64,
    pub walking: bool,
    pub rim_light: Option<&'static str>,
}

/// Renders an animated, squishy mochi cat actor with blinking, ear twitch, tail sway,
/// squash-and-stretch motion, gender-accurate design, and emotion states.
pub fn render_cat(spec: &CatSpec) -> String {
    let f = spec.frame + spec.phase;
    let ink = "#1A1311";

    // Squash & stretch bouncy walk/idle breathing
    let (hop_y, sx, sy) = if spec.emotion == CatEmotion::Shocked {
        let bounce = ((f * 0.55).sin()).abs();
        (-28.0 * bounce - 10.0, 0.92 + bounce * 0.06, 1.12 - bounce * 0.08)
    } else if spec.walking {
        let step = (f * 0.24).sin();
        let lift = step.abs();
        (-11.0 * lift, 1.0 + (1.0 - lift) * 0.055, 1.0 - (1.0 - lift) * 0.055)
    } else {
        // Gentle alive breathing
        let breath = (f * 0.08).sin();
        (0.0, 1.0 + breath * 0.022, 1.0 - breath * 0.022)
    };

    // Tail sway animation
    let tail_speed = match spec.emotion {
        CatEmotion::Shocked => 0.45,
        CatEmotion::Worried => 0.16,
        _ => 0.11,
    };
    let tail_rot = (f * tail_speed).sin() * if spec.emotion == CatEmotion::Shocked { 22.0 } else { 12.0 };

    // Natural blink every ~95 frames (3.1s)
    let blink_cycle = (f as u64) % 96;
    let is_blinking = spec.emotion != CatEmotion::Shocked && (blink_cycle == 90 || blink_cycle == 91 || blink_cycle == 92);

    // Subtle ear twitch
    let ear_twitch = if ((f as u64) % 130) < 6 {
        ((f * 1.6).sin()) * 6.0
    } else {
        0.0
    };

    let (body_fill, body_shade, ear_inner, whisker_color, nose_color) = match spec.gender {
        CatGender::Male => ("#151417", "#2A2830", "#3D2B2C", "#F6F3EC", "#7A5238"),
        CatGender::Female => ("#FFF5E8", "#F0DEC9", "#F7A6A6", "#6D564B", "#E07A82"),
        CatGender::Kitten => ("#222026", "#383440", "#F2A0A0", "#F6F3EC", "#D8897E"),
    };

    let dir_x = if spec.flip_x { -spec.scale } else { spec.scale };
    let scale_y = spec.scale;

    let mut out = String::with_capacity(4096);

    // Ground contact shadow (shrinks slightly when cat jumps)
    let shadow_rx = (58.0 * spec.scale * (1.0 + hop_y / 140.0).clamp(0.65, 1.05)).abs();
    let shadow_ry = (15.0 * spec.scale * (1.0 + hop_y / 140.0).clamp(0.65, 1.05)).abs();
    let _ = write!(
        out,
        r##"<g transform="translate({x:.2},{y:.2})">
  <ellipse cx="0" cy="{sy_off:.1}" rx="{shadow_rx:.1}" ry="{shadow_ry:.1}" fill="#17110E" opacity="0.34"/>
  <g transform="translate(0,{hop_y:.2}) scale({dx:.4},{dy:.4})">
    <!-- Animated Curved Tail -->
    <g transform="translate(46,24) rotate({tail_rot:.2})">
      <path d="M 0 0 C 24 -2 38 -22 30 -40 C 25 -50 12 -46 15 -34 C 18 -24 10 -12 -4 -10 Z"
        fill="{body_fill}" stroke="{ink}" stroke-width="5.5" stroke-linejoin="round"/>
    </g>

    <!-- Plump Squishy Mochi Cat Body Silhouette (faithful to reference!) -->
    <path d="M -56 26 C -64 4 -54 -36 -38 -56 L -34 -80 C -33 -86 -26 -87 -21 -83 L -4 -68 C 4 -70 12 -70 20 -68 L 36 -82 C 41 -86 48 -84 48 -78 L 50 -52 C 62 -32 66 6 56 28 C 46 44 -46 44 -56 26 Z"
      fill="{body_fill}" stroke="{ink}" stroke-width="6.5" stroke-linejoin="round"/>

    <!-- Soft Cel-Shading Highlight Crescent on Crown/Back -->
    <path d="M -38 -42 C -26 -62 20 -64 38 -46 C 22 -54 -18 -54 -38 -42 Z"
      fill="{body_shade}" opacity="0.7"/>
"##,
        x = spec.x,
        y = spec.y,
        sy_off = 36.0 * spec.scale,
        dx = dir_x * sx,
        dy = scale_y * sy,
    );

    // Optional warm sunset rim-light outline
    if let Some(rim) = spec.rim_light {
        let _ = write!(
            out,
            r##"    <path d="M 36 -82 C 41 -86 48 -84 48 -78 L 50 -52 C 62 -32 66 6 56 28"
      fill="none" stroke="{rim}" stroke-width="5.5" stroke-linecap="round" opacity="0.85"/>
"##
        );
    }

    // Little rounded paws at bottom
    let _ = write!(
        out,
        r##"    <ellipse cx="-24" cy="36" rx="13" ry="8" fill="{body_fill}" stroke="{ink}" stroke-width="5"/>
    <ellipse cx="22" cy="36" rx="13" ry="8" fill="{body_fill}" stroke="{ink}" stroke-width="5"/>
"##
    );

    // Calico/Tabby cute forehead markings for Female / Kitten
    if spec.gender == CatGender::Female {
        let _ = write!(
            out,
            r##"    <!-- Soft peach calico forehead & cheek spots (Female) -->
    <path d="M -34 -74 L -20 -65 L -33 -55 Z" fill="{ear_inner}"/>
    <path d="M 43 -73 L 31 -64 L 44 -54 Z" fill="{ear_inner}"/>
    <path d="M -4 -66 Q 4 -54 12 -66" fill="none" stroke="#DFB190" stroke-width="4.5" stroke-linecap="round"/>
"##
        );
    } else if spec.gender == CatGender::Kitten {
        if !spec.back_view {
            let _ = write!(
                out,
                r##"    <!-- Cute white belly patch & ear tufts (Kitten front) -->
    <ellipse cx="2" cy="18" rx="22" ry="15" fill="#FBF5EC" opacity="0.92"/>
    <path d="M -32 -74 L -21 -66 L -31 -58 Z" fill="{ear_inner}"/>
    <path d="M 42 -73 L 32 -65 L 43 -57 Z" fill="{ear_inner}"/>
"##
            );
        }
    } else {
        // Male black cat subtle ear twitch highlight
        let _ = write!(
            out,
            r##"    <g transform="rotate({ear_twitch:.1}, -28, -72)">
      <path d="M -31 -74 L -22 -66 L -30 -58 Z" fill="{ear_inner}" opacity="0.75"/>
    </g>
    <path d="M 42 -73 L 33 -65 L 42 -58 Z" fill="{ear_inner}" opacity="0.75"/>
"##
        );
    }

    // Front-facing facial expressions (big signature golden-ringed mochi eyes!)
    if !spec.back_view {
        let eye_lx = -18.0;
        let eye_rx = 22.0;
        let eye_y = -18.0;

        if is_blinking {
            let _ = write!(
                out,
                r##"    <!-- Happy/natural blink arcs -->
    <path d="M -29 -17 Q -18 -24 -7 -17" fill="none" stroke="#F8C63D" stroke-width="4.5" stroke-linecap="round"/>
    <path d="M 11 -17 Q 22 -24 33 -17" fill="none" stroke="#F8C63D" stroke-width="4.5" stroke-linecap="round"/>
"##
            );
        } else {
            let (eye_r, pupil_r) = match spec.emotion {
                CatEmotion::Shocked => (16.5, 4.5),
                CatEmotion::Worried => (14.5, 10.5),
                CatEmotion::Emotional => (14.5, 11.0),
                CatEmotion::Peaceful => (14.0, 11.2),
            };
            let eye_bg = if spec.gender == CatGender::Female {
                "#261B18"
            } else {
                "#080709"
            };
            let rim_color = match spec.gender {
                CatGender::Male => "#F5BE32",   // iconic golden ring from reference image!
                CatGender::Female => "#F2A83B", // warm amber-gold
                CatGender::Kitten => "#FFD14A",
            };

            let _ = write!(
                out,
                r##"    <!-- Signature Big Expressive Golden-Rimmed Mochi Cat Eyes -->
    <circle cx="{eye_lx}" cy="{eye_y}" r="{eye_r:.1}" fill="{eye_bg}" stroke="{rim_color}" stroke-width="3.4"/>
    <circle cx="{eye_rx}" cy="{eye_y}" r="{eye_r:.1}" fill="{eye_bg}" stroke="{rim_color}" stroke-width="3.4"/>
    <circle cx="{eye_lx}" cy="{eye_y}" r="{pupil_r:.1}" fill="#050507"/>
    <circle cx="{eye_rx}" cy="{eye_y}" r="{pupil_r:.1}" fill="#050507"/>
    <!-- Golden lower iris crescent glow (faithful to reference!) -->
    <path d="M {gl1:.1} {gy:.1} A {gr:.1} {gr:.1} 0 0 0 {gl2:.1} {gy:.1}" fill="none" stroke="{rim_color}" stroke-width="3.2" stroke-linecap="round"/>
    <path d="M {gr1:.1} {gy:.1} A {gr:.1} {gr:.1} 0 0 0 {gr2:.1} {gy:.1}" fill="none" stroke="{rim_color}" stroke-width="3.2" stroke-linecap="round"/>
    <!-- Catchlight sparkles -->
    <circle cx="{sp1x:.1}" cy="{spy:.1}" r="3.4" fill="#FFFFFF"/>
    <circle cx="{sp2x:.1}" cy="{spy:.1}" r="3.4" fill="#FFFFFF"/>
"##,
                gl1 = eye_lx - eye_r * 0.68,
                gl2 = eye_lx + eye_r * 0.68,
                gr1 = eye_rx - eye_r * 0.68,
                gr2 = eye_rx + eye_r * 0.68,
                gy = eye_y + eye_r * 0.45,
                gr = eye_r * 0.85,
                sp1x = eye_lx - 4.5,
                sp2x = eye_rx - 4.5,
                spy = eye_y - 5.2,
            );

            // Female delicate curved eyelashes + rosy cheeks
            if spec.gender == CatGender::Female {
                let _ = write!(
                    out,
                    r##"    <!-- Delicate Female Eyelashes & Rosy Blush -->
    <path d="M -31 -25 L -38 -31 M -28 -29 L -33 -36" stroke="{ink}" stroke-width="3.5" stroke-linecap="round"/>
    <path d="M 35 -25 L 42 -31 M 32 -29 L 37 -36" stroke="{ink}" stroke-width="3.5" stroke-linecap="round"/>
    <ellipse cx="-32" cy="-3" rx="9" ry="5" fill="#F7949E" opacity="0.65"/>
    <ellipse cx="36" cy="-3" rx="9" ry="5" fill="#F7949E" opacity="0.65"/>
"##
                );
            }

            // Worried / Emotional eyebrows or glistening tear sparkle
            if spec.emotion == CatEmotion::Worried || spec.emotion == CatEmotion::Emotional {
                let brow_c = if spec.gender == CatGender::Male { "#D9CBB8" } else { ink };
                let _ = write!(
                    out,
                    r##"    <path d="M -30 -35 L -11 -40 M 15 -40 L 34 -35" stroke="{brow_c}" stroke-width="3.5" stroke-linecap="round"/>
    <circle cx="-11" cy="-9" r="2.6" fill="#DDF3FF" opacity="0.85"/>
    <circle cx="29" cy="-9" r="2.6" fill="#DDF3FF" opacity="0.85"/>
"##
                );
            }
        }

        // Cute oval nose + expressive cat mouth
        let _ = write!(
            out,
            r##"    <!-- Tiny Oval Nose -->
    <ellipse cx="2" cy="-9" rx="6.2" ry="3.8" fill="{nose_color}"/>
"##
        );

        match spec.emotion {
            CatEmotion::Shocked => {
                let _ = write!(
                    out,
                    r##"    <ellipse cx="2" cy="4" rx="8.5" ry="10.5" fill="#A83232" stroke="{ink}" stroke-width="3.5"/>
"##
                );
            }
            CatEmotion::Worried | CatEmotion::Emotional => {
                let mc = if spec.gender == CatGender::Male { "#C4B4A2" } else { ink };
                let _ = write!(
                    out,
                    r##"    <path d="M -5 3 Q 2 -2 9 3" fill="none" stroke="{mc}" stroke-width="3.2" stroke-linecap="round"/>
"##
                );
            }
            CatEmotion::Peaceful => {
                let mc = if spec.gender == CatGender::Male { "#C4B4A2" } else { ink };
                let _ = write!(
                    out,
                    r##"    <path d="M -6 -1 Q -2 4 2 -1 Q 6 4 10 -1" fill="none" stroke="{mc}" stroke-width="3" stroke-linecap="round"/>
"##
                );
            }
        }

        // 3 Delicate Curved Whiskers per Cheek (faithful to reference image!)
        let _ = write!(
            out,
            r##"    <!-- Signature 3 Curved Whiskers Per Cheek -->
    <g stroke="{whisker_color}" stroke-width="2.6" stroke-linecap="round" fill="none" opacity="0.92">
      <path d="M -32 -12 Q -44 -14 -52 -11"/>
      <path d="M -32 -6 Q -45 -6 -53 -1"/>
      <path d="M -31 0 Q -42 2 -49 8"/>
      <path d="M 36 -12 Q 48 -14 56 -11"/>
      <path d="M 36 -6 Q 49 -6 57 -1"/>
      <path d="M 35 0 Q 46 2 53 8"/>
    </g>
"##
        );
    }

    // === ROLE & GENDER ACCURATE ACCESSORIES ===
    match spec.accessory {
        CatAccessory::CapingAndSarong => {
            // Woven bamboo caping hat + blue Javanese farmer sarong sash (Male)
            let _ = write!(
                out,
                r##"    <!-- Blue Farmer Sarong Sash -->
    <path d="M -46 6 Q 0 18 48 6 L 44 26 Q 0 36 -44 26 Z" fill="#2D6A8E" stroke="{ink}" stroke-width="4.5"/>
    <path d="M -32 14 L -26 28 M -6 17 L -4 31 M 22 15 L 26 28" stroke="#5398BE" stroke-width="3.5" stroke-linecap="round"/>
    <!-- Woven Caping Bamboo Hat (tilted slightly back so ears peek!) -->
    <g transform="translate(2,-68) rotate(-3)">
      <path d="M -68 6 L 0 -46 L 68 6 Q 0 20 -68 6 Z" fill="#E8BE67" stroke="{ink}" stroke-width="6" stroke-linejoin="round"/>
      <path d="M 0 -46 L 68 6 Q 22 14 0 12 Z" fill="#C99941"/>
      <path d="M -68 6 L 0 -46 L 68 6 Q 0 20 -68 6 Z" fill="none" stroke="{ink}" stroke-width="6" stroke-linejoin="round"/>
      <path d="M -36 -14 Q 0 -6 36 -14" fill="none" stroke="#9C7128" stroke-width="3.5"/>
    </g>
"##
            );
        }
        CatAccessory::RibbonAndBasket => {
            // Cute pastel terracotta bow on ear + floral neck scarf + woven bakul basket (Female)
            let _ = write!(
                out,
                r##"    <!-- Pastel Village Selendang Neck Scarf -->
    <path d="M -42 10 Q 2 22 44 10 L 38 25 Q 2 34 -36 25 Z" fill="#E66A73" stroke="{ink}" stroke-width="4.5"/>
    <!-- Cute Bow Ribbon by Right Ear -->
    <g transform="translate(36,-66) rotate(18)">
      <path d="M 0 0 L -18 -11 L -15 9 Z" fill="#E65A69" stroke="{ink}" stroke-width="4" stroke-linejoin="round"/>
      <path d="M 0 0 L 18 -11 L 15 9 Z" fill="#F27986" stroke="{ink}" stroke-width="4" stroke-linejoin="round"/>
      <circle cx="0" cy="0" r="6" fill="#FFD166" stroke="{ink}" stroke-width="3.5"/>
    </g>
    <!-- Small Woven Bamboo Basket (Bakul) carried beside paw -->
    <g transform="translate(46,18)">
      <path d="M -18 -6 L 18 -6 L 13 18 L -13 18 Z" fill="#D9A75A" stroke="{ink}" stroke-width="4.5" stroke-linejoin="round"/>
      <path d="M -14 -6 Q 0 -22 14 -6" fill="none" stroke="{ink}" stroke-width="4"/>
      <line x1="-15" y1="6" x2="15" y2="6" stroke="#9E7132" stroke-width="3"/>
    </g>
"##
            );
        }
        CatAccessory::HardHat => {
            // Yellow industrial safety helmet (Male rig worker)
            let _ = write!(
                out,
                r##"    <g transform="translate(2,-64)">
      <path d="M -48 6 C -48 -30 48 -30 48 6 Z" fill="#FBC50F" stroke="{ink}" stroke-width="5.5"/>
      <rect x="-56" y="2" width="112" height="11" rx="5" fill="#E0A800" stroke="{ink}" stroke-width="5"/>
      <rect x="-8" y="-22" width="16" height="22" rx="4" fill="#FFF1A8" stroke="{ink}" stroke-width="3.5"/>
    </g>
"##
            );
        }
        CatAccessory::PeciAndScarf => {
            // Traditional black velvet peci + gently fluttering crimson dusk scarf (Male)
            let flutter = (f * 0.14).sin() * 9.0;
            let _ = write!(
                out,
                r##"    <!-- Fluttering Crimson Dusk Scarf -->
    <path d="M -42 6 Q 0 18 44 6 L 40 20 Q 0 28 -38 20 Z" fill="#C94B38" stroke="{ink}" stroke-width="4.5"/>
    <path d="M 32 8 Q 76 {f1:.1} 102 {f2:.1} Q 72 {f3:.1} 30 20 Z" fill="#D95B43" stroke="{ink}" stroke-width="4.5" stroke-linejoin="round"/>
    <!-- Traditional Velvet Peci Cap -->
    <g transform="translate(2,-68)">
      <path d="M -36 4 Q 0 -6 36 4 L 32 -22 Q 0 -28 -32 -22 Z" fill="#231E20" stroke="{ink}" stroke-width="5.5" stroke-linejoin="round"/>
      <path d="M -28 -12 Q 0 -17 28 -12" fill="none" stroke="#4A4145" stroke-width="3.5"/>
    </g>
"##,
                f1 = 2.0 + flutter,
                f2 = 18.0 + flutter * 1.4,
                f3 = 24.0 + flutter,
            );
        }
        CatAccessory::Selendang => {
            // Warm rose-coral evening shawl / selendang fluttering softly + ribbon (Female)
            let flutter = (f * 0.13 + 1.2).sin() * 7.0;
            let _ = write!(
                out,
                r##"    <!-- Soft Rose-Coral Evening Selendang Shawl -->
    <path d="M -46 4 Q 0 18 46 4 L 42 26 Q 0 36 -42 26 Z" fill="#E87A82" stroke="{ink}" stroke-width="4.5"/>
    <path d="M 34 6 Q 68 {f1:.1} 88 {f2:.1} Q 64 {f3:.1} 32 22 Z" fill="#F2949B" stroke="{ink}" stroke-width="4.5" stroke-linejoin="round"/>
    <!-- Ribbon visible from front or back -->
    <g transform="translate(36,-66) rotate(18)">
      <path d="M 0 0 L -16 -10 L -14 8 Z" fill="#E65A69" stroke="{ink}" stroke-width="4" stroke-linejoin="round"/>
      <path d="M 0 0 L 16 -10 L 14 8 Z" fill="#F27986" stroke="{ink}" stroke-width="4" stroke-linejoin="round"/>
      <circle cx="0" cy="0" r="5.5" fill="#FFD166" stroke="{ink}" stroke-width="3.5"/>
    </g>
"##,
                f1 = 4.0 + flutter,
                f2 = 16.0 + flutter * 1.3,
                f3 = 22.0 + flutter,
            );
        }
        CatAccessory::None => {}
    }

    // Comic Shock Effects (flying sweat drops + exclamation starburst!)
    if spec.emotion == CatEmotion::Shocked {
        let _ = write!(
            out,
            r##"    <!-- Comic Shock Lines & Sweat Drop -->
    <g stroke="#FBC50F" stroke-width="5.5" stroke-linecap="round">
      <line x1="-68" y1="-64" x2="-86" y2="-80"/>
      <line x1="-74" y1="-44" x2="-94" y2="-48"/>
      <line x1="68" y1="-64" x2="86" y2="-80"/>
    </g>
    <path d="M -56 -40 Q -66 -28 -56 -22 Q -46 -28 -56 -40 Z" fill="#8EE3FF" stroke="{ink}" stroke-width="3.5"/>
"##
        );
    }

    out.push_str("  </g>\n</g>");
    out
}
