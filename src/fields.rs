use crate::{CONTROL_HEIGHT, CONTROL_RADIUS, RESET_SIZE, tooltip};
use egui::{
    Align, Color32, Layout, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, vec2,
};
use std::ops::RangeInclusive;

pub fn chevron(ui: &Ui, rect: Rect, visuals: &egui::style::WidgetVisuals, open: bool) {
    arrow(ui, rect, visuals.text_color(), open);
}
fn arrow(ui: &Ui, rect: Rect, color: Color32, up: bool) {
    let c = rect.center();
    let y = if up { 2. } else { -2. };
    ui.painter().add(egui::Shape::line(
        vec![c + vec2(-4., y), c + vec2(0., -y), c + vec2(4., y)],
        Stroke::new(crate::FOCUS_WIDTH, color),
    ));
}

/// Draw a Lucide-style counterclockwise arrow without requiring an icon font.
pub fn reset(ui: &mut Ui, enabled: bool, default: &str) -> Response {
    let response = ui
        .scope(|ui| {
            ui.spacing_mut().button_padding = Vec2::ZERO;
            ui.visuals_mut().disabled_alpha = crate::DISABLED_ALPHA;
            ui.add_enabled_ui(enabled, |ui| {
                let r = ui.add(
                    egui::Button::new("")
                        .frame(false)
                        .min_size(Vec2::splat(RESET_SIZE)),
                );
                let c = r.rect.center();
                let stroke = Stroke::new(1.6_f32, ui.style().interact(&r).text_color());
                let points = (0..=25)
                    .map(|i| {
                        let t = -2.8 + i as f32 * 0.22;
                        c + vec2(t.cos(), t.sin()) * 6.5
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(points, stroke));
                ui.painter().add(egui::Shape::line(
                    vec![c + vec2(-7., -7.), c + vec2(-7., -2.), c + vec2(-2., -2.)],
                    stroke,
                ));
                crate::named_button(&r, &format!("Reset to {default}"));
                crate::focus_ring(ui, &r);
                r
            })
            .inner
        })
        .inner;
    tooltip(response, format!("Reset to {default}"))
}

/// Reserve the trailing reset target without changing the host field's layout.
pub fn reset_row<R>(
    ui: &mut Ui,
    enabled: bool,
    default: &str,
    draw: impl FnOnce(&mut Ui) -> R,
) -> (R, Response) {
    let width = (ui.available_width() - RESET_SIZE - 8.).max(1.);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        let value = ui
            .allocate_ui_with_layout(
                vec2(width, CONTROL_HEIGHT),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(width);
                    draw(ui)
                },
            )
            .inner;
        let reset = reset(ui, enabled, default);
        (value, reset)
    })
    .inner
}

pub struct NumberResponse {
    pub field: Response,
    pub increase: Response,
    pub decrease: Response,
    pub rect: Rect,
}
impl NumberResponse {
    pub fn response(&self) -> Response {
        self.field
            .clone()
            .union(self.increase.clone())
            .union(self.decrease.clone())
    }
}

fn wheel(ui: &Ui, field: &Response, rect: Rect) -> f64 {
    if !field.enabled() || !field.has_focus() || !ui.rect_contains_pointer(rect) {
        return 0.;
    }
    ui.input_mut(|i| {
        if !i.modifiers.is_none() {
            return 0.;
        }
        let mut delta = 0.;
        for event in &i.events {
            if let egui::Event::MouseWheel { delta: d, .. } = event {
                delta += d.y;
            }
        }
        i.smooth_scroll_delta.y = 0.;
        if delta == 0. {
            0.
        } else {
            f64::from(delta.signum())
        }
    })
}

fn stepper(
    ui: &mut Ui,
    width: f32,
    title: &str,
    can_up: bool,
    can_down: bool,
    draw: impl FnOnce(&mut Ui, Vec2) -> Response,
) -> (NumberResponse, f64) {
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(50.), CONTROL_HEIGHT), Sense::hover());
    let border = ui.visuals().widgets.inactive.bg_stroke;
    let (input, buttons) = rect.split_left_right_at_x(rect.right() - 24.);
    let (up, down) = buttons.split_top_bottom_at_y(buttons.center().y);
    ui.painter()
        .rect_filled(rect, CONTROL_RADIUS, ui.visuals().widgets.inactive.bg_fill);
    let mut inner = ui.new_child(
        UiBuilder::new()
            .max_rect(input)
            .layout(Layout::left_to_right(Align::Center)),
    );
    inner.spacing_mut().interact_size = vec2(1., CONTROL_HEIGHT);
    inner.spacing_mut().button_padding = vec2(4., 2.);
    let field = draw(&mut inner, input.size());
    let mut button = |area: Rect, up: bool, enabled: bool| {
        let mut child = ui.new_child(UiBuilder::new().max_rect(area));
        child.spacing_mut().interact_size = area.size();
        child.spacing_mut().button_padding = Vec2::ZERO;
        let r = child
            .add_enabled_ui(enabled, |ui| {
                let r = ui.add_sized(area.size(), egui::Button::new("").frame(false));
                arrow(ui, area, ui.style().interact(&r).text_color(), up);
                r
            })
            .inner;
        let verb = if up { "Increase" } else { "Decrease" };
        let name = format!("{verb} {title}");
        crate::named_button(&r, &name);
        crate::focus_ring(ui, &r);
        tooltip(r, name)
    };
    let increase = button(up, true, can_up);
    let decrease = button(down, false, can_down);
    let delta = if increase.clicked() {
        1.
    } else if decrease.clicked() {
        -1.
    } else {
        wheel(ui, &field, rect)
    };
    let active = [&field, &increase, &decrease]
        .iter()
        .any(|r| r.has_focus() || r.hovered());
    ui.painter().vline(buttons.left(), rect.y_range(), border);
    ui.painter()
        .hline(buttons.x_range(), buttons.center().y, border);
    ui.painter().rect_stroke(
        rect,
        CONTROL_RADIUS,
        if active {
            ui.visuals().selection.stroke
        } else {
            border
        },
        StrokeKind::Inside,
    );
    (
        NumberResponse {
            field,
            increase,
            decrease,
            rect,
        },
        delta,
    )
}

pub fn number<N: egui::emath::Numeric>(
    ui: &mut Ui,
    width: f32,
    title: &str,
    value: &mut N,
    range: RangeInclusive<N>,
    step: f64,
    unit: &str,
) -> NumberResponse {
    let (lo, hi) = (range.start().to_f64(), range.end().to_f64());
    let before = value.to_f64();
    let (mut result, delta) = stepper(ui, width, title, before < hi, before > lo, |ui, size| {
        let widgets = &mut ui.visuals_mut().widgets;
        for w in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
        ] {
            w.bg_fill = Color32::TRANSPARENT;
            w.weak_bg_fill = Color32::TRANSPARENT;
            w.bg_stroke = Stroke::NONE;
        }
        ui.add_sized(
            size,
            egui::DragValue::new(&mut *value)
                .range(range)
                .clamp_existing_to_range(false)
                .speed(step)
                .suffix(unit.to_owned()),
        )
    });
    if delta != 0. {
        *value = N::from_f64((value.to_f64() + delta * step).clamp(lo, hi));
    }
    result.field.widget_info(|| {
        let mut info = egui::WidgetInfo::drag_value(result.field.enabled(), value.to_f64());
        info.label = Some(title.into());
        info
    });
    if before != value.to_f64() {
        result.field.mark_changed();
    }
    result
}

/// Preserve partial numeric text so validation and inherited settings stay with the host.
pub fn number_text(
    ui: &mut Ui,
    width: f32,
    title: &str,
    value: &mut String,
    range: RangeInclusive<f32>,
    draw: impl FnOnce(&mut Ui, Vec2, &mut String) -> Response,
) -> NumberResponse {
    let current = value.parse::<f32>().ok().filter(|x| x.is_finite());
    let (mut result, delta) = stepper(
        ui,
        width,
        title,
        current.is_some_and(|n| n < *range.end()),
        current.is_some_and(|n| n > *range.start()),
        |ui, size| draw(ui, size, value),
    );
    if !value.parse::<f32>().is_ok_and(|v| range.contains(&v)) {
        invalid(
            ui,
            &result.field,
            result.rect,
            &format!("Enter a number from {} to {}", range.start(), range.end()),
        );
    }
    if let Some(n) = current
        && delta != 0.
    {
        *value = (n + delta as f32)
            .clamp(*range.start(), *range.end())
            .to_string();
        result.field.mark_changed();
    }
    result
}

/// Preserve incomplete input while indicating a validation error.
pub fn invalid(ui: &Ui, field: &Response, rect: Rect, reason: &str) {
    ui.painter().rect_stroke(
        rect,
        CONTROL_RADIUS,
        Stroke::new(crate::FOCUS_WIDTH, ui.visuals().error_fg_color),
        StrokeKind::Inside,
    );
    tooltip(field.clone(), reason);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn drawing_a_number_preserves_existing_out_of_range_values() {
        egui::__run_test_ui(|ui| {
            let mut n = 400;
            let r = number(ui, 120., "Width", &mut n, 64..=256, 1., " px");
            assert_eq!(n, 400);
            assert!(!r.increase.enabled() && r.decrease.enabled());
            assert_eq!(r.rect.height(), CONTROL_HEIGHT);
            let mut input = String::from("-");
            let r = number_text(
                ui,
                100.,
                "Width",
                &mut input,
                64.0..=256.0,
                |ui, size, v| ui.add_sized(size, crate::text(v, "")),
            );
            assert_eq!(input, "-");
            assert!(!r.increase.enabled() && !r.decrease.enabled());
        });
    }
}
