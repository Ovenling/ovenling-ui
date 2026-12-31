//! Design tokens are in logical points. Durations use seconds.
use egui::{Color32, Ui, Vec2};
pub const GAP_XS: f32 = 4.;
pub const GAP_SM: f32 = 8.;
pub const GAP_MD: f32 = 12.;
pub const GAP_LG: f32 = 16.;
pub const GAP_XL: f32 = 24.;
pub const ICON_SIZE: f32 = 16.;
pub const TOOL_ICON_SIZE: f32 = 18.;
pub const PAGE_SIZE: f32 = 19.;
pub const SMALL_SIZE: f32 = 13.;
pub const FOCUS_WIDTH: f32 = 1.5;
pub const DISABLED_ALPHA: f32 = 0.5;
pub const WINDOW_RADIUS: u8 = 8;
pub const MOTION_TIME: f32 = 0.14;
pub const SUMMARY_HEIGHT: f32 = 42.;
pub const DIALOG_BUTTON_HEIGHT: f32 = 36.;
pub const TOOLTIP_DELAY: f32 = 0.45;
pub const TOOLTIP_GRACE: f32 = 0.15;
pub const TOAST_SECONDS: f64 = 3.5;
pub const LOADING_DELAY: f64 = 0.18;
pub const TARGET_SECONDS: f64 = 1.8;
pub const SCROLLBAR_WIDTH: f32 = 10.;
pub const DIALOG_WIDTH: f32 = 480.;
pub const SECONDARY_RADIUS: u8 = 4;
pub const BADGE_RADIUS: f32 = 3.5;
pub const ICON_STROKE: f32 = 1.7;
pub const BODY: Color32 = Color32::from_rgb(31, 33, 34);
pub const SIDEBAR: Color32 = Color32::from_rgb(26, 30, 30);
pub const RIBBON: Color32 = Color32::from_rgb(27, 29, 30);
pub const TITLE: Color32 = Color32::from_rgb(32, 35, 35);
pub const PREVIEW: Color32 = Color32::from_rgb(26, 28, 29);
/// Ovenling icon amber for filled controls with dark labels.
pub const ACCENT: Color32 = Color32::from_rgb(247, 190, 84);
/// Darker caramel for text and focus indicators on light surfaces.
pub const CARAMEL: Color32 = Color32::from_rgb(128, 71, 8);
pub const AMBER_HOVER: Color32 = Color32::from_rgb(255, 210, 132);
pub const AMBER_PRESSED: Color32 = Color32::from_rgb(224, 157, 47);
pub const CONTROL_HEIGHT: f32 = 32.;

pub const DIVIDER: Color32 = Color32::from_rgb(56, 59, 59);

pub const SECTION_SIZE: f32 = 17.;
pub const SECTION_GAP: f32 = GAP_MD;

pub(crate) fn section_family() -> egui::FontFamily {
    egui::FontFamily::Name("Ovenling section".into())
}

pub fn sidebar_width(window: f32) -> f32 {
    (window * 0.184).clamp(162., 216.)
}

pub const TITLE_HEIGHT: f32 = 40.;
pub const FOOTER_HEIGHT: f32 = 48.;
pub const INSET: i8 = 20;
pub const ROW_HEIGHT: f32 = 40.;
pub const RESET_GAP: f32 = GAP_SM;
/// Label column for full-width two-column settings forms.
pub fn label_width(available: f32) -> f32 {
    (available * 0.43).clamp(116., 280.)
}
pub const RESET_SIZE: f32 = CONTROL_HEIGHT;
pub const CONTROL_RADIUS: u8 = 6;

pub const NAV_TOP: f32 = 16.;
pub const BODY_SIZE: f32 = 14.;
pub fn selected_fill(dark: bool) -> Color32 {
    if dark {
        Color32::from_rgb(60, 49, 32)
    } else {
        Color32::from_rgb(255, 234, 197)
    }
}

pub fn tone(dark: bool, token: Color32) -> Color32 {
    if dark {
        return token;
    }
    if token == BODY {
        Color32::from_rgb(250, 250, 251)
    } else if token == SIDEBAR {
        Color32::from_rgb(242, 244, 247)
    } else if token == PREVIEW {
        Color32::from_rgb(236, 239, 241)
    } else if token == TITLE || token == RIBBON {
        Color32::from_rgb(245, 246, 248)
    } else if token == ACCENT {
        CARAMEL
    } else {
        Color32::from_gray(200)
    }
}

pub fn muted(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_gray(188)
    } else {
        Color32::from_gray(88)
    }
}

pub const SWITCH_SIZE: Vec2 = Vec2::new(42., 24.);

pub const FIELD: Color32 = Color32::from_rgb(36, 38, 38);
pub const FIELD_BORDER: Color32 = Color32::from_gray(76);
pub const FIELD_HOVER: Color32 = Color32::from_rgb(53, 46, 36);
pub const FIELD_PRESSED: Color32 = Color32::from_rgb(76, 58, 33);
pub const HOVER_BORDER: Color32 = Color32::from_rgb(168, 126, 65);
pub const PRIMARY_BORDER: Color32 = Color32::from_rgb(255, 226, 173);
pub const LIGHT_FIELD_BORDER: Color32 = Color32::from_gray(184);
pub const LIGHT_FIELD_HOVER: Color32 = Color32::from_rgb(255, 240, 211);
pub const LIGHT_HOVER_BORDER: Color32 = Color32::from_rgb(146, 87, 14);
pub const NAV_DOWN: Color32 = Color32::from_rgb(68, 53, 31);
pub const NAV_HOVER: Color32 = Color32::from_rgb(49, 42, 32);
pub const TEXT: Color32 = Color32::from_rgb(232, 234, 235);
pub const LIGHT_TEXT: Color32 = Color32::from_rgb(34, 40, 43);
pub const SWITCH_TRACK: Color32 = Color32::from_gray(66);
pub const LIGHT_SWITCH_TRACK: Color32 = Color32::from_gray(222);
pub const SWITCH_THUMB: Color32 = Color32::from_gray(200);
pub const LIGHT_SWITCH_THUMB: Color32 = Color32::from_gray(84);
pub const SUCCESS: Color32 = Color32::from_rgb(116, 213, 164);
pub const LIGHT_SUCCESS: Color32 = Color32::from_rgb(17, 105, 66);

pub const ITEM_SPACING: Vec2 = egui::vec2(GAP_SM, 10.);
pub const BUTTON_PADDING: Vec2 = egui::vec2(GAP_SM, GAP_XS);
pub const FOOTER_MARGIN: egui::Margin = egui::Margin::symmetric(16, 8);
pub const TITLE_MARGIN: egui::Margin = egui::Margin::symmetric(14, 2);
pub const FIELD_MARGIN: egui::Margin = egui::Margin::symmetric(8, 6);
pub const BANNER_MARGIN: egui::Margin = egui::Margin::symmetric(10, 7);
pub const MENU_PADDING: Vec2 = egui::vec2(10., 6.);
pub const MENU_SPACING: Vec2 = egui::vec2(6., 2.);
pub const ON_ACCENT: Color32 = Color32::BLACK;
pub const ERROR: Color32 = Color32::from_rgb(255, 139, 133);
pub const LIGHT_ERROR: Color32 = Color32::from_rgb(166, 36, 39);
pub fn text_color(dark: bool) -> Color32 {
    if dark { TEXT } else { LIGHT_TEXT }
}
pub fn error_color(dark: bool) -> Color32 {
    if dark { ERROR } else { LIGHT_ERROR }
}
pub fn success_color(dark: bool) -> Color32 {
    if dark { SUCCESS } else { LIGHT_SUCCESS }
}
