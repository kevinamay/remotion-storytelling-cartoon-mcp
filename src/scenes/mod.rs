pub mod aceh_act1_morning_quake;
pub mod aceh_act2_black_wave;
pub mod aceh_act3_aid_and_peace;
pub mod aceh_act4_rise_and_remember;
pub mod scene1_village_morning;
pub mod scene2_mud_crater;
pub mod scene3_geology_cross_section;
pub mod scene4_sunken_village;

pub const INK: &str = "#1B1410";
pub const CAPTION_INK: &str = "#141016";
pub const YELLOW: &str = "#FBC50F";
pub const FONT_FAMILY: &str = "Trebuchet MS, Segoe UI, Arial, sans-serif";

#[derive(Clone, Copy)]
pub struct CameraTransform {
    pub pivot_x: f32,
    pub pivot_y: f32,
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub tilt_deg: f32,
}

impl Default for CameraTransform {
    fn default() -> Self {
        Self {
            pivot_x: 540.0,
            pivot_y: 960.0,
            zoom: 1.04,
            pan_x: 0.0,
            pan_y: 0.0,
            tilt_deg: 0.0,
        }
    }
}

pub struct SceneFrame {
    pub bg_index: usize,
    pub camera: CameraTransform,
    pub world_svg: String,
    pub hud_svg: String,
}
