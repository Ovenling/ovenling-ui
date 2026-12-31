//! Shared settings surfaces and controls. The host owns windowing, edits and persistence.
pub mod tokens;
#[cfg(feature = "visual-tests")]
pub mod visual;
pub use tokens::*;
mod about;
pub use about::*;
mod accessibility;
pub use accessibility::*;
mod shortcut;
pub use shortcut::*;
mod colors;
pub use colors::*;
mod desktop;
mod session;
pub use desktop::*;
pub use session::*;
mod fields;
mod interaction;
pub use fields::*;
pub use interaction::*;
mod appearance;
pub use appearance::{Appearance, AppearanceWatcher};
use egui::{Color32, Rect, Response, Ui, Vec2};

/// Apply inside a scope so these action states do not change neighboring controls.
pub fn button_visuals(ui: &mut egui::Ui, primary: bool) {
    let dark = ui.visuals().dark_mode;
    controls(ui.visuals_mut(), dark, primary);
}

fn controls(visuals: &mut egui::Visuals, dark: bool, primary: bool) {
    let widgets = &mut visuals.widgets;
    for (index, (widget, fill, border)) in [
        (
            &mut widgets.inactive,
            if primary { ACCENT } else { crate::FIELD },
            if primary { ACCENT } else { crate::FIELD_BORDER },
        ),
        (
            &mut widgets.hovered,
            if primary {
                AMBER_HOVER
            } else {
                crate::FIELD_HOVER
            },
            if primary {
                crate::PRIMARY_BORDER
            } else {
                crate::HOVER_BORDER
            },
        ),
        (
            &mut widgets.active,
            if primary {
                AMBER_PRESSED
            } else {
                crate::FIELD_PRESSED
            },
            ACCENT,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let (fill, border) = if dark || primary {
            (fill, border)
        } else if index == 0 {
            (Color32::WHITE, crate::LIGHT_FIELD_BORDER)
        } else {
            (crate::LIGHT_FIELD_HOVER, crate::LIGHT_HOVER_BORDER)
        };
        widget.weak_bg_fill = fill;
        widget.bg_fill = fill;
        widget.bg_stroke = egui::Stroke::new(1.0_f32, border);
        widget.corner_radius = CONTROL_RADIUS.into();
    }
}

/// Settings motion follows egui's animation preference, including zero-duration motion.
pub fn motion(ui: &egui::Ui, id: egui::Id, active: bool) -> f32 {
    if motion_duration(ui) == 0. {
        return f32::from(active);
    }
    ui.ctx().animate_bool_with_time_and_easing(
        id,
        active,
        motion_duration(ui),
        egui::emath::easing::cubic_in_out,
    )
}

/// Pointer feedback and keyboard focus stay visible even for frameless navigation.
pub fn interaction(ui: &egui::Ui, response: &egui::Response, rect: Rect, selected: bool) {
    let fill = if response.is_pointer_button_down_on() {
        Some(crate::NAV_DOWN)
    } else if response.hovered() {
        Some(crate::NAV_HOVER)
    } else {
        None
    };
    if let Some(fill) = fill {
        let fill = if ui.visuals().dark_mode {
            fill
        } else {
            ui.visuals().widgets.hovered.bg_fill
        };
        ui.painter().rect_filled(rect, 4., fill);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(4.),
            4.,
            egui::Stroke::new(
                crate::FOCUS_WIDTH,
                if !ui.visuals().dark_mode {
                    CARAMEL
                } else if selected {
                    ACCENT
                } else {
                    AMBER_HOVER
                },
            ),
            egui::StrokeKind::Inside,
        );
    }
}

/// Keep fallback coverage from the host's proportional family.
pub fn register_section_font(
    fonts: &mut egui::FontDefinitions,
    face: impl Into<std::sync::Arc<egui::FontData>>,
) {
    let name = "Ovenling semibold";
    fonts.font_data.insert(name.into(), face.into());
    let mut family = fonts.families[&egui::FontFamily::Proportional].clone();
    family.insert(0, name.into());
    fonts.families.insert(section_family(), family);
}

/// Fixed-height list headers can use the same typography without changing row geometry.
pub fn section_title(ui: &Ui, text: &str) -> egui::RichText {
    let family = section_family();
    let title = egui::RichText::new(text).size(SECTION_SIZE);
    if ui.fonts_mut(|fonts| fonts.definitions().families.contains_key(&family)) {
        title.family(family)
    } else {
        title.text_style(egui::TextStyle::Heading).strong()
    }
}

pub fn section(ui: &mut Ui, title: egui::RichText) -> Rect {
    let rect = ui
        .horizontal_top(|ui| {
            ui.spacing_mut().interact_size.y = 20.;
            ui.label(title.size(SECTION_SIZE)).rect
        })
        .inner;
    ui.add_space((SECTION_GAP - ui.spacing().item_spacing.y).max(0.));
    rect
}

pub fn heading(ui: &mut Ui, text: &str) -> Rect {
    section(ui, section_title(ui, text))
}

/// Respect host applications that follow the desktop's light theme.
pub fn surface(ui: &Ui, dark: Color32) -> Color32 {
    if ui.visuals().dark_mode {
        dark
    } else {
        tone(false, dark)
    }
}

pub fn footer_frame(ui: &Ui) -> egui::Frame {
    footer_surface(ui.visuals().dark_mode)
}

pub fn footer_surface(dark: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(tone(dark, RIBBON))
        .inner_margin(crate::FOOTER_MARGIN)
}

/// Paint a navigation row before the host draws its icon, label and any badges.
pub fn navigation_background(ui: &Ui, response: &Response, selected: bool) -> Color32 {
    let rect = response.rect;
    let selection = motion(ui, response.id.with("selected"), selected);
    let dark = ui.visuals().dark_mode;
    let (base, fill, text, accent) = if dark {
        (SIDEBAR, selected_fill(true), crate::TEXT, ACCENT)
    } else {
        (
            tone(false, SIDEBAR),
            selected_fill(false),
            ui.visuals().text_color(),
            CARAMEL,
        )
    };
    if selection > 0. {
        ui.painter()
            .rect_filled(rect, 0., base.lerp_to_gamma(fill, selection));
    }
    interaction(ui, response, rect, selected);
    text.lerp_to_gamma(accent, selection)
}

pub fn marker(ui: &Ui, id: egui::Id, rect: Rect) {
    let duration = motion_duration(ui);
    let position = ui.ctx().animate_value_with_time(id, rect.top(), duration);
    let top = if duration <= 0. { rect.top() } else { position };
    ui.painter().vline(
        rect.left() + 2.,
        top..=top + rect.height(),
        egui::Stroke::new(4.0_f32, surface(ui, ACCENT)),
    );
}

pub struct Buttons {
    pub apply: Response,
    pub discard: Response,
}

/// The parent provides a horizontal row, optionally with history and status on the left.
pub fn actions(ui: &mut Ui, can_apply: bool, can_discard: bool, busy: bool) -> Buttons {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        button_visuals(ui, false);
        let apply = ui.add_enabled(
            can_apply && !busy,
            egui::Button::new(
                egui::RichText::new(if busy { "Applying…" } else { "Apply" }).color(Color32::BLACK),
            )
            .fill(ACCENT)
            .min_size(Vec2::new(98., CONTROL_HEIGHT)),
        );
        let discard = ui.add_enabled(
            can_discard && !busy,
            egui::Button::new("Discard").min_size(Vec2::new(94., CONTROL_HEIGHT)),
        );
        focus_ring(ui, &apply);
        focus_ring(ui, &discard);
        Buttons { apply, discard }
    })
    .inner
}

/// Draw a category label and delegate the glyph to the host's icon renderer.
pub fn category(
    ui: &Ui,
    response: &Response,
    selected: bool,
    name: &str,
    icon: impl FnOnce(&egui::Painter, Rect, Color32),
) {
    let rect = response.rect;
    #[allow(deprecated)]
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, response.enabled(), selected, name)
    });
    let color = navigation_background(ui, response, selected);
    icon(
        ui.painter(),
        Rect::from_center_size(rect.left_center() + egui::vec2(28., 0.), Vec2::splat(19.)),
        color,
    );
    ui.painter().text(
        rect.left_center() + egui::vec2(51., 0.),
        egui::Align2::LEFT_CENTER,
        name,
        egui::FontId::proportional(15.),
        color,
    );
}

/// Wayland exposes who draws a frame, but not whether the frame contains a
/// caption. Do not mistake a tiler's border or winit's button strip for one.
fn captioned_desktop(session: &str) -> bool {
    session
        .split([':', ';'])
        .map(str::trim)
        .find(|s| !s.is_empty())
        .is_some_and(|s| {
            matches!(
                s.to_ascii_lowercase().as_str(),
                "kde" | "plasma" | "plasmawayland" | "plasma-wayland" | "labwc" | "wayfire"
            )
        })
}

static CAPTIONED_DESKTOP: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
    [
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_DESKTOP",
        "DESKTOP_SESSION",
    ]
    .into_iter()
    .filter_map(|key| std::env::var(key).ok())
    .find(|s| !s.trim().is_empty())
    .is_some_and(|s| captioned_desktop(&s))
});

/// Pass false for fullscreen, undecorated and known client-decorated windows.
/// Where available, actual frame insets take precedence over session hints.
pub fn show_identity(ctx: &egui::Context, server_frame: bool) -> bool {
    if cfg!(windows) {
        return false;
    }
    if !server_frame {
        return true;
    }
    ctx.input(|input| {
        let viewport = input.viewport();
        if viewport.fullscreen == Some(true) {
            return true;
        }
        if let (Some(inner), Some(outer)) = (viewport.inner_rect, viewport.outer_rect) {
            let top = inner.top() - outer.top();
            let bottom = (outer.bottom() - inner.bottom()).max(0.);
            return top - bottom < 12.;
        }
        !*CAPTIONED_DESKTOP
    })
}

/// Preserve the host icon and its accessibility metadata while sharing the hit target.
pub fn reset_button(ui: &mut Ui, enabled: bool, icon: impl egui::Widget) -> Response {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::ZERO;
        ui.spacing_mut().interact_size = Vec2::splat(RESET_SIZE);
        // Let egui fade the disabled image exactly once, regardless of the host theme.
        ui.visuals_mut().disabled_alpha = DISABLED_ALPHA;
        ui.add_enabled(enabled, icon)
    })
    .inner
}

/// Scope to the settings view. The menu canvas and the document editor keep their own styles.
pub fn settings_style(style: &mut egui::Style, dark: bool) {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = tone(dark, BODY);
    v.window_fill = v.panel_fill;
    v.extreme_bg_color = if dark { crate::FIELD } else { Color32::WHITE };
    let text = if dark { crate::TEXT } else { crate::LIGHT_TEXT };
    v.widgets.noninteractive.fg_stroke.color = text;
    v.widgets.noninteractive.bg_stroke.color = tone(dark, DIVIDER);
    v.selection.bg_fill = selected_fill(dark);
    v.selection.stroke = egui::Stroke::new(1.0_f32, tone(dark, ACCENT));
    v.hyperlink_color = tone(dark, ACCENT);
    v.text_cursor.stroke.color = tone(dark, ACCENT);
    v.slider_trailing_fill = true;
    v.error_fg_color = error_color(dark);
    v.warn_fg_color = tone(dark, ACCENT);
    controls(&mut v, dark, false);
    style.visuals = v;
    style.interaction.tooltip_delay = TOOLTIP_DELAY;
    style.interaction.tooltip_grace_time = TOOLTIP_GRACE;
    reduce_motion(style);
    style.spacing.item_spacing = crate::ITEM_SPACING;
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.spacing.button_padding = crate::BUTTON_PADDING;
    style.spacing.scroll = egui::style::ScrollStyle {
        bar_width: SCROLLBAR_WIDTH,
        bar_inner_margin: 0.,
        bar_outer_margin: 0.,
        foreground_color: true,
        ..egui::style::ScrollStyle::solid()
    };
    for (role, size) in [
        (egui::TextStyle::Body, BODY_SIZE),
        (egui::TextStyle::Button, BODY_SIZE),
        (egui::TextStyle::Small, SMALL_SIZE),
        (egui::TextStyle::Heading, PAGE_SIZE),
    ] {
        style
            .text_styles
            .insert(role, egui::FontId::proportional(size));
    }
}

pub fn title_frame(dark: bool) -> egui::Frame {
    egui::Frame::new()
        .fill(tone(dark, TITLE))
        .inner_margin(crate::TITLE_MARGIN)
}

pub fn identity(ui: &mut Ui, icon: egui::TextureId, app: &str) -> Response {
    let image = ui.image((icon, Vec2::splat(22.)));
    ui.label(
        egui::RichText::new(format!("{app} Settings"))
            .size(15.)
            .strong(),
    );
    image
}

pub fn page_title(ui: &mut Ui, text: impl Into<String>) -> Response {
    ui.label(egui::RichText::new(text).size(crate::PAGE_SIZE).strong())
}

/// Hosts supply the accessible label and can extend the click target over the row.
pub fn paint_switch(ui: &Ui, response: &Response, rect: Rect, enabled: bool) {
    let t = motion(ui, response.id.with("switch"), enabled);
    let dark = ui.visuals().dark_mode;
    let track = Rect::from_center_size(rect.center(), SWITCH_SIZE);
    let off = if dark {
        crate::SWITCH_TRACK
    } else {
        crate::LIGHT_SWITCH_TRACK
    };
    ui.painter()
        .rect_filled(track, 12., off.lerp_to_gamma(ACCENT, t));
    if !dark && t > 0. {
        ui.painter().rect_stroke(
            track,
            12.,
            egui::Stroke::new(1.0_f32, CARAMEL.gamma_multiply(t)),
            egui::StrokeKind::Inside,
        );
    }
    let knob = if dark {
        crate::SWITCH_THUMB
    } else {
        crate::LIGHT_SWITCH_THUMB
    };
    ui.painter().circle_filled(
        track.left_center() + egui::vec2(12. + 18. * t, 0.),
        9.,
        knob.lerp_to_gamma(Color32::BLACK, t),
    );
    if response.has_focus() || response.hovered() {
        ui.painter().rect_stroke(
            track.expand(2.),
            14.,
            egui::Stroke::new(1.0_f32, tone(dark, ACCENT)),
            egui::StrokeKind::Outside,
        );
    }
}

/// Return the hit target and painted bounds for native accessibility and geometry checks.
pub fn switch_row(ui: &mut Ui, value: &mut bool, title: &str) -> (Response, Rect, Rect) {
    let width = ui.available_width();
    let label = ui.painter().layout(
        title.to_owned(),
        egui::FontId::proportional(BODY_SIZE),
        ui.visuals().text_color(),
        (width - 52.).max(1.),
    );
    let (_, row) = ui.allocate_space(Vec2::new(width, CONTROL_HEIGHT.max(label.size().y + 8.)));
    let rect = Rect::from_center_size(
        egui::Pos2::new(row.left() + 21., row.center().y),
        SWITCH_SIZE,
    );
    let label_rect = Rect::from_min_size(
        egui::Pos2::new(row.left() + 52., row.center().y - label.size().y / 2.),
        label.size(),
    );
    let id = ui.make_persistent_id(("settings-toggle", title));
    let mut response = ui
        .interact(row, id, egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    // Hosts supply checkbox metadata using their egui version's checkbox role.
    paint_switch(ui, &response, rect, *value);
    ui.painter().galley(
        label_rect.min,
        label,
        ui.style().interact(&response).text_color(),
    );
    (response, rect, label_rect)
}

/// Custom window controls are rendered only when the host has no native caption.
pub fn close_control(ui: &mut Ui) -> Response {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::splat(CONTROL_HEIGHT), egui::Sense::click());
        interaction(ui, &response, rect, false);
        let icon = rect.shrink(11.);
        let stroke = egui::Stroke::new(crate::FOCUS_WIDTH, ui.visuals().text_color());
        ui.painter()
            .line_segment([icon.left_top(), icon.right_bottom()], stroke);
        ui.painter()
            .line_segment([icon.right_top(), icon.left_bottom()], stroke);
        named_button(&response, "Close settings");
        response.on_hover_text("Close settings")
    })
    .inner
}

pub fn status(ui: &mut Ui, dirty: bool) {
    if ui.available_width() > 370. {
        ui.label(
            egui::RichText::new(if dirty {
                "Unsaved changes"
            } else {
                "No unsaved changes"
            })
            .size(BODY_SIZE)
            .color(muted(ui)),
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_detection_does_not_confuse_tilers_with_kde() {
        for name in ["KDE", "plasma-wayland", "Plasma:KDE", "labwc", "Wayfire"] {
            assert!(captioned_desktop(name));
        }
        for name in ["", "Hyprland:KDE", "niri", "sway", "GNOME"] {
            assert!(!captioned_desktop(name));
        }
    }

    #[test]
    fn section_spacing_is_independent_of_row_spacing() {
        egui::__run_test_ui(|ui| {
            for spacing in [0., 2., 8., 10., 12.] {
                ui.spacing_mut().item_spacing.y = spacing;
                let title = heading(ui, "Global shortcuts");
                let (_, row) = ui.allocate_space(egui::vec2(100., 32.));
                assert!((row.top() - title.bottom() - SECTION_GAP).abs() < 1.);
            }
        });
    }

    #[test]
    fn sidebar_leaves_space_for_the_form() {
        assert_eq!(sidebar_width(640.), 162.);
        assert!((sidebar_width(1100.) - 202.4).abs() < 0.01);
        assert_eq!(sidebar_width(2000.), 216.);
    }

    #[test]
    fn busy_blocks_both_actions_and_invalid_edits_can_be_discarded() {
        egui::__run_test_ui(|ui| {
            for (valid, dirty, busy) in [
                (true, true, true),
                (false, true, false),
                (true, true, false),
                (false, false, false),
            ] {
                ui.horizontal(|ui| {
                    let buttons = actions(ui, valid, dirty, busy);
                    assert_eq!(buttons.apply.enabled(), valid && !busy);
                    assert_eq!(buttons.discard.enabled(), dirty && !busy);
                    assert!(buttons.discard.rect.right() <= buttons.apply.rect.left());
                });
            }
        });
    }
}

#[cfg(test)]
mod style_tests {
    use super::*;
    #[test]
    fn accent_foregrounds_contrast_with_both_themes() {
        fn luminance(c: Color32) -> f32 {
            let [r, g, b, _] = egui::Rgba::from(c).to_array();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        }
        let contrast = |a, b| {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for dark in [true, false] {
            let ink = tone(dark, ACCENT);
            for surface in [tone(dark, BODY), tone(dark, SIDEBAR), selected_fill(dark)] {
                assert!(contrast(ink, surface) >= 4.5);
            }
        }
        for fill in [ACCENT, AMBER_HOVER, AMBER_PRESSED] {
            assert!(contrast(Color32::BLACK, fill) >= 4.5);
        }
    }

    #[test]
    fn settings_style_is_reversible_and_reserves_a_visible_scrollbar() {
        let mut style = egui::Style::default();
        for dark in [true, false, true] {
            settings_style(&mut style, dark);
            assert_eq!(style.visuals.panel_fill, tone(dark, BODY));
            assert_eq!(style.visuals.dark_mode, dark);
            assert!(style.spacing.scroll.foreground_color && !style.spacing.scroll.floating);
            assert_eq!(style.spacing.scroll.bar_outer_margin, 0.);
            assert_ne!(
                style.visuals.widgets.inactive.weak_bg_fill,
                style.visuals.text_color()
            );
        }
    }
}
