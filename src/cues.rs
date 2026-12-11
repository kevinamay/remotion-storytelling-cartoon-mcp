use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneCue {
    pub index: usize,
    pub id: String,
    pub title: String,
    pub start_sec: f64,
    pub end_sec: f64,
    pub start_frame: u32,
    pub end_frame: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordCue {
    pub word: String,
    pub scene_index: usize,
    pub start_sec: f64,
    pub end_sec: f64,
    pub start_frame: u32,
    pub end_frame: u32,
    pub highlight: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryCues {
    pub voice: String,
    pub fps: u32,
    pub duration_sec: f64,
    pub duration_in_frames: u32,
    pub audio_file: String,
    pub bgm_file: String,
    pub sfx_file: String,
    pub speech_islands_count: usize,
    pub scenes: Vec<SceneCue>,
    pub words: Vec<WordCue>,
}

impl StoryCues {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("Failed to read cues JSON: {}", path.display()))?;
        let parsed: Self = serde_json::from_str(&raw)
            .with_context(|| format!("Failed to parse cues JSON: {}", path.display()))?;
        Ok(parsed)
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let pretty = serde_json::to_string_pretty(self)?;
        fs::write(path, pretty)?;
        Ok(())
    }

    pub fn active_word(&self, frame: u32) -> Option<&WordCue> {
        self.words
            .iter()
            .find(|w| frame >= w.start_frame && frame < w.end_frame)
    }
}
