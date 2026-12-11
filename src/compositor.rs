use crate::anim::{interpolate, spring, xml_escape};
use crate::cues::StoryCues;
use crate::scenes::{
    scene1_village_morning, scene2_mud_crater, scene3_geology_cross_section,
    scene4_sunken_village, CAPTION_INK, FONT_FAMILY, YELLOW,
};
use std::fmt::Write;

pub const WIDTH: u32 = 1080;
pub const HEIGHT: u32 = 1920;

/// Builds the full 1080×1920 SVG document for a single frame of `LumpurLapindoStory`.
pub fn build_frame_svg(cues: &StoryCues, frame: u32) -> String {
    let fps = cues.fps as f64;
    let f = frame as f64;
    let total = cues.duration_in_frames as f64;

    let s1_start = cues.scenes.get(1).map(|s| s.start_frame).unwrap_or(462);
    let s2_start = cues.scenes.get(2).map(|s| s.start_frame).unwrap_or(1047);
    let s3_start = cues.scenes.get(3).map(|s| s.start_frame).unwrap_or(1574);

    let scene_svg = if frame < s1_start {
        scene1_village_morning::render_svg(f, fps)
    } else if frame < s2_start {
        scene2_mud_crater::render_svg((frame - s1_start) as f64, fps)
    } else if frame < s3_start {
        scene3_geology_cross_section::render_svg((frame - s2_start) as f64, fps)
    } else {
        scene4_sunken_village::render_svg((frame - s3_start) as f64, fps)
    };

    // Smooth dip-to-dark flash at scene cuts + intro/outro fades
    let cut_boundaries = [s1_start as f64, s2_start as f64, s3_start as f64];
    let mut cut_darkness = 0.0_f64;
    for cut in cut_boundaries {
        let dist = (f - cut).abs();
        if dist < 10.0 {
            cut_darkness = cut_darkness.max(interpolate(dist, &[0.0, 10.0], &[0.85, 0.0]));
        }
    }
    let intro_dark = interpolate(f, &[0.0, 14.0], &[1.0, 0.0]);
    let outro_dark = interpolate(f, &[total - 22.0, total], &[0.0, 1.0]);
    let overlay_black = cut_darkness.max(intro_dark).max(outro_dark).clamp(0.0, 1.0);

    let progress_w = (f / total.max(1.0)) * (WIDTH as f64);

    let mut svg = String::with_capacity(scene_svg.len() + 2048);
    svg.push_str(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 1920" width="1080" height="1920">"##);
    svg.push_str(
        r##"
  <defs>
    <radialGradient id="globalVignette" cx="50%" cy="50%" r="72%">
      <stop offset="56%" stop-color="#100A0C" stop-opacity="0"/>
      <stop offset="100%" stop-color="#100A0C" stop-opacity="0.52"/>
    </radialGradient>
  </defs>
"##,
    );

    svg.push_str(&scene_svg);

    // Subtle Cinematic Vignette
    svg.push_str(r##"  <rect x="0" y="0" width="1080" height="1920" fill="url(#globalVignette)"/>"##);

    // 1-Word Viral Pop Caption (Reels Safe Zone, center-lower around y=1465)
    if let Some(word) = cues.active_word(frame) {
        let age = (frame - word.start_frame) as f64;
        let pop = spring(age, fps, 13.0, 320.0, 0.65);
        let scale = 0.76 + pop * 0.24;
        let dy = (1.0 - pop) * 14.0;
        let font_size = if word.word.chars().count() > 10 { 74 } else { 86 };
        let fill = if word.highlight { YELLOW } else { "#FFFFFF" };
        let escaped = xml_escape(&word.word);

        let _ = write!(
            svg,
            r##"
  <g transform="translate(540,{cy:.2}) scale({scale:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{CAPTION_INK}" opacity="0.85" font-family="{FONT_FAMILY}" font-weight="900" font-size="{font_size}" letter-spacing="1" stroke="{CAPTION_INK}" stroke-width="16" stroke-linejoin="round">{escaped}</text>
    <text x="0" y="0" text-anchor="middle" fill="{fill}" font-family="{FONT_FAMILY}" font-weight="900" font-size="{font_size}" letter-spacing="1" stroke="{CAPTION_INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">{escaped}</text>
  </g>
"##,
            cy = 1465.0 + dy,
        );
    }

    // Minimal Golden Top Progress Bar
    let _ = write!(
        svg,
        r##"  <rect x="0" y="0" width="{progress_w:.2}" height="8" fill="{YELLOW}"/>
"##
    );

    // Smooth Scene-Cut & Intro/Outro Fade Overlay
    if overlay_black > 0.001 {
        let _ = write!(
            svg,
            r##"  <rect x="0" y="0" width="1080" height="1920" fill="{CAPTION_INK}" opacity="{overlay_black:.3}"/>
"##
        );
    }

    svg.push_str("</svg>");
    svg
}
