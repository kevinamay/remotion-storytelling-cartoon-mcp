use crate::anim::{interpolate, spring, xml_escape};
use crate::cues::StoryCues;
use crate::scenes::{
    aceh_act1_morning_quake, aceh_act2_black_wave, aceh_act3_aid_and_peace,
    aceh_act4_rise_and_remember, scene1_village_morning, scene2_mud_crater,
    scene3_geology_cross_section, scene4_sunken_village, CameraTransform, CAPTION_INK, FONT_FAMILY,
    YELLOW,
};
use std::fmt::Write;

pub const WIDTH: u32 = 1080;
pub const HEIGHT: u32 = 1920;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryId {
    Lapindo,
    TsunamiAceh,
}

impl StoryId {
    pub fn from_str_loose(s: &str) -> Self {
        let low = s.trim().to_lowercase();
        if low.contains("aceh") || low.contains("tsunami") {
            StoryId::TsunamiAceh
        } else {
            StoryId::Lapindo
        }
    }

    pub fn composition_id(self) -> &'static str {
        match self {
            StoryId::Lapindo => "LumpurLapindoStory",
            StoryId::TsunamiAceh => "TsunamiAcehStory",
        }
    }

    pub fn cues_rel_path(self) -> &'static str {
        match self {
            StoryId::Lapindo => "data/lapindo-cues.json",
            StoryId::TsunamiAceh => "data/aceh-cues.json",
        }
    }

    pub fn default_out_rel_path(self) -> &'static str {
        match self {
            StoryId::Lapindo => "out/lumpur-lapindo.mp4",
            StoryId::TsunamiAceh => "out/tsunami-aceh-2004.mp4",
        }
    }
}

pub struct FrameLayers {
    pub bg_index: usize,
    pub camera: CameraTransform,
    pub world_svg_doc: String,
    pub hud_svg_doc: String,
}

/// Builds the synchronized World SVG (camera-locked to the painted background) and HUD SVG
/// (badges, stat callouts, 1-word viral pop captions, vignette, and scene transitions).
pub fn build_frame_layers(story: StoryId, cues: &StoryCues, frame: u32) -> FrameLayers {
    let fps = cues.fps as f64;
    let f = frame as f64;
    let total = cues.duration_in_frames as f64;

    let s1_start = cues.scenes.get(1).map(|s| s.start_frame).unwrap_or(462);
    let s2_start = cues.scenes.get(2).map(|s| s.start_frame).unwrap_or(1047);
    let s3_start = cues.scenes.get(3).map(|s| s.start_frame).unwrap_or(1574);

    let (scene, sub_shot_cuts): (crate::scenes::SceneFrame, Vec<f64>) = match story {
        StoryId::Lapindo => {
            let sc = if frame < s1_start {
                scene1_village_morning::build_scene(f, fps)
            } else if frame < s2_start {
                scene2_mud_crater::build_scene((frame - s1_start) as f64, fps)
            } else if frame < s3_start {
                scene3_geology_cross_section::build_scene((frame - s2_start) as f64, fps)
            } else {
                scene4_sunken_village::build_scene((frame - s3_start) as f64, fps)
            };
            let cuts = vec![
                213.0,
                668.0,
                s1_start as f64 + 217.0,
                s1_start as f64 + 383.0,
                s2_start as f64 + 388.0,
                s2_start as f64 + 553.0,
                s3_start as f64 + 205.0,
                s3_start as f64 + 432.0,
                s3_start as f64 + 576.0,
            ];
            (sc, cuts)
        }
        StoryId::TsunamiAceh => {
            let len0 = (s1_start as f64).max(180.0);
            let len1 = ((s2_start.saturating_sub(s1_start)) as f64).max(200.0);
            let len2 = ((s3_start.saturating_sub(s2_start)) as f64).max(180.0);
            let len3 = ((cues.duration_in_frames.saturating_sub(s3_start)) as f64).max(200.0);

            let sc = if frame < s1_start {
                aceh_act1_morning_quake::build_scene(f, len0, fps)
            } else if frame < s2_start {
                aceh_act2_black_wave::build_scene((frame - s1_start) as f64, len1, fps)
            } else if frame < s3_start {
                aceh_act3_aid_and_peace::build_scene((frame - s2_start) as f64, len2, fps)
            } else {
                aceh_act4_rise_and_remember::build_scene((frame - s3_start) as f64, len3, fps)
            };
            let cuts = vec![
                (len0 * 0.576).max(180.0),
                s1_start as f64 + (len1 * 0.613).max(200.0),
                s2_start as f64 + (len2 * 0.471).max(180.0),
                s3_start as f64 + (len3 * 0.438).max(180.0),
            ];
            (sc, cuts)
        }
    };

    // Smooth dip-to-dark transitions at act & sub-shot boundaries + intro/outro fades
    let act_cuts = [s1_start as f64, s2_start as f64, s3_start as f64];
    let mut cut_darkness = 0.0_f64;
    for cut in act_cuts {
        let dist = (f - cut).abs();
        if dist < 10.0 {
            cut_darkness = cut_darkness.max(interpolate(dist, &[0.0, 10.0], &[0.88, 0.0]));
        }
    }
    for cut in sub_shot_cuts {
        let dist = (f - cut).abs();
        if dist < 7.0 {
            cut_darkness = cut_darkness.max(interpolate(dist, &[0.0, 7.0], &[0.76, 0.0]));
        }
    }
    let intro_dark = interpolate(f, &[0.0, 14.0], &[1.0, 0.0]);
    let outro_dark = interpolate(f, &[total - 24.0, total], &[0.0, 1.0]);
    let overlay_black = cut_darkness.max(intro_dark).max(outro_dark).clamp(0.0, 1.0);

    let progress_w = (f / total.max(1.0)) * (WIDTH as f64);

    // 1. World SVG document (rendered with exact synchronized camera matrix!)
    let world_svg_doc = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 1920" width="1080" height="1920">{}</svg>"##,
        scene.world_svg
    );

    // 2. HUD SVG document (un-transformed screen space: vignette + badges + 1-word pop captions + transitions)
    let mut hud_svg_doc = String::with_capacity(scene.hud_svg.len() + 2048);
    hud_svg_doc.push_str(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 1920" width="1080" height="1920">
  <defs>
    <radialGradient id="globalVignette" cx="50%" cy="50%" r="74%">
      <stop offset="58%" stop-color="#120B0D" stop-opacity="0"/>
      <stop offset="100%" stop-color="#120B0D" stop-opacity="0.50"/>
    </radialGradient>
  </defs>
  <rect x="0" y="0" width="1080" height="1920" fill="url(#globalVignette)"/>
"##,
    );
    hud_svg_doc.push_str(&scene.hud_svg);

    // 1-Word Viral Pop Caption positioned cleanly in Reels Safe Zone (zero collision with cats/props!)
    let caption_base_y = match (story, scene.bg_index) {
        (StoryId::Lapindo, 1) => 1635.0,
        (StoryId::Lapindo, 10) => 1530.0,
        (StoryId::TsunamiAceh, usize::MAX) => 1485.0,
        _ => 1455.0,
    };
    if let Some(word) = cues.active_word(frame) {
        let age = (frame - word.start_frame) as f64;
        let pop = spring(age, fps, 13.0, 320.0, 0.65);
        let scale = 0.76 + pop * 0.24;
        let dy = (1.0 - pop) * 14.0;
        let font_size = if word.word.chars().count() > 10 { 72 } else { 86 };
        let fill = if word.highlight { YELLOW } else { "#FFFFFF" };
        let escaped = xml_escape(&word.word);

        let _ = write!(
            hud_svg_doc,
            r##"
  <g transform="translate(540,{cy:.2}) scale({scale:.4})">
    <text x="0" y="10" text-anchor="middle" fill="{CAPTION_INK}" opacity="0.88" font-family="{FONT_FAMILY}" font-weight="900" font-size="{font_size}" letter-spacing="1" stroke="{CAPTION_INK}" stroke-width="16" stroke-linejoin="round">{escaped}</text>
    <text x="0" y="0" text-anchor="middle" fill="{fill}" font-family="{FONT_FAMILY}" font-weight="900" font-size="{font_size}" letter-spacing="1" stroke="{CAPTION_INK}" stroke-width="16" stroke-linejoin="round" paint-order="stroke fill">{escaped}</text>
  </g>
"##,
            cy = caption_base_y + dy,
        );
    }

    // Minimal Golden Top Progress Bar
    let _ = write!(
        hud_svg_doc,
        r##"  <rect x="0" y="0" width="{progress_w:.2}" height="8" fill="{YELLOW}"/>
"##
    );

    if overlay_black > 0.001 {
        let _ = write!(
            hud_svg_doc,
            r##"  <rect x="0" y="0" width="1080" height="1920" fill="{CAPTION_INK}" opacity="{overlay_black:.3}"/>
"##
        );
    }
    hud_svg_doc.push_str("</svg>");

    FrameLayers {
        bg_index: scene.bg_index,
        camera: scene.camera,
        world_svg_doc,
        hud_svg_doc,
    }
}
