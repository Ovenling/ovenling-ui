use crate::{ACCENT, CONTROL_HEIGHT, CONTROL_RADIUS, Severity, muted, surface, tooltip};
use egui::{
    Align, Button, Color32, Context, Id, Key, Modifiers, Pos2, Rect, Response, RichText, Stroke,
    StrokeKind, Ui, Vec2, vec2,
};

const PANEL: Id = Id::NULL;
fn key(name: &str) -> Id {
    PANEL.with("ovenling-settings").with(name)
}

pub fn dirty_dot(ui: &Ui, center: Pos2) {
    ui.painter()
        .circle_filled(center, crate::BADGE_RADIUS, surface(ui, ACCENT));
}

pub fn tool_button(
    ui: &mut Ui,
    label: &str,
    enabled: bool,
    paint: impl FnOnce(&egui::Painter, Rect, Color32),
) -> Response {
    let r = ui
        .scope(|ui| {
            ui.visuals_mut().disabled_alpha = crate::DISABLED_ALPHA;
            ui.spacing_mut().button_padding = Vec2::ZERO;
            ui.add_enabled_ui(enabled, |ui| {
                let r = ui.add(
                    Button::new("")
                        .frame_when_inactive(false)
                        .min_size(Vec2::splat(CONTROL_HEIGHT)),
                );
                paint(
                    ui.painter(),
                    Rect::from_center_size(r.rect.center(), Vec2::splat(crate::TOOL_ICON_SIZE)),
                    ui.style().interact(&r).text_color(),
                );
                crate::named_button(&r, label);
                crate::focus_ring(ui, &r);
                r
            })
            .inner
        })
        .inner;
    tooltip(r, label)
}

pub fn history_buttons(ui: &mut Ui, undo: bool, redo: bool) -> Option<bool> {
    let mut result = None;
    for (forward, label, enabled) in [
        (false, "Undo (Ctrl+Z)", undo),
        (true, "Redo (Ctrl+Shift+Z)", redo),
    ] {
        if tool_button(ui, label, enabled, |p, r, c| {
            let s = Stroke::new(crate::ICON_STROKE, c);
            let pt = |x: f32, y: f32| r.center() + vec2(if forward { -x } else { x }, y);
            p.add(egui::Shape::line(
                vec![pt(-2., -7.), pt(-7., -2.), pt(-2., 3.)],
                s,
            ));
            p.add(egui::Shape::line(
                vec![
                    pt(-7., -2.),
                    pt(2., -2.),
                    pt(5., -1.),
                    pt(6.5, 1.),
                    pt(6.5, 4.),
                    pt(5., 6.),
                    pt(2., 7.),
                    pt(-1., 7.),
                ],
                s,
            ));
        })
        .clicked()
        {
            result = Some(forward);
        }
    }
    result
}

pub fn change_count(ui: &mut Ui, count: usize) {
    let text = match count {
        0 => "No unsaved changes".to_owned(),
        1 => "1 unsaved change".into(),
        n => format!("{n} unsaved changes"),
    };
    let width = ui.available_width() - 216.;
    if width >= 38. {
        let compact = width < 150.;
        let label = if compact {
            if count == 0 {
                String::new()
            } else {
                format!("{count}")
            }
        } else {
            text.clone()
        };
        let response = ui.add(
            egui::Label::new(RichText::new(label).size(crate::BODY_SIZE).color(muted(ui)))
                .truncate(),
        );
        response.on_hover_text(text);
    }
}

#[derive(Clone, Default)]
enum Panel {
    #[default]
    Closed,
    About,
    Search(String),
}
pub fn tools_open(ctx: &Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<Panel>(key("panel"))
            .is_some_and(|v| !matches!(v, Panel::Closed))
    })
}
fn open(ctx: &Context, panel: Panel) {
    ctx.data_mut(|d| {
        d.insert_temp(key("panel"), panel);
        d.insert_temp(key("focus"), true);
    });
    ctx.request_repaint();
}
pub fn open_search(ctx: &Context) {
    open(ctx, Panel::Search(String::new()));
}
pub fn open_about(ctx: &Context) {
    open(ctx, Panel::About);
}
pub fn tools(ui: &mut Ui) {
    if tool_button(ui, "Search settings (Ctrl+F)", true, |p, r, c| {
        let stroke = Stroke::new(crate::ICON_STROKE, c);
        p.circle_stroke(r.center() - vec2(2., 2.), 5.6, stroke);
        p.line_segment(
            [r.center() + vec2(2., 2.), r.center() + vec2(7., 7.)],
            stroke,
        );
    })
    .clicked()
    {
        open(ui.ctx(), Panel::Search(String::new()));
    }
    if crate::about_button(ui).clicked() {
        open_about(ui.ctx());
    }
}

pub struct SearchEntry {
    key: String,
    group: String,
    label: String,
    keywords: String,
}
impl SearchEntry {
    pub fn new(
        key: impl Into<String>,
        group: impl Into<String>,
        label: impl Into<String>,
        keywords: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            group: group.into(),
            label: label.into(),
            keywords: keywords.into(),
        }
    }
}

fn highlighted(ui: &Ui, label: &str, query: &str) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let mut spans = Vec::new();
    let lower = label.to_ascii_lowercase();
    for term in query.split_whitespace() {
        for (i, v) in lower.match_indices(&term.to_ascii_lowercase()) {
            spans.push(i..i + v.len());
        }
    }
    spans.sort_by_key(|r| r.start);
    let mut pos = 0;
    let mut add = |s: &str, highlight: bool| {
        job.append(
            s,
            0.,
            egui::TextFormat {
                font_id: egui::TextStyle::Body.resolve(ui.style()),
                color: if highlight {
                    Color32::BLACK
                } else {
                    ui.visuals().text_color()
                },
                background: if highlight {
                    ACCENT
                } else {
                    Color32::TRANSPARENT
                },
                ..Default::default()
            },
        );
    };
    for r in spans {
        if r.start < pos {
            continue;
        }
        add(&label[pos..r.start], false);
        add(&label[r.clone()], true);
        pos = r.end;
    }
    add(&label[pos..], false);
    job
}

/// Present the app's index only while searching. Hosts own routing and validation.
pub fn settings_overlay(
    ctx: &Context,
    app: &str,
    version: &str,
    revision: &str,
    icon: Option<egui::TextureId>,
    blocked: bool,
    entries: impl FnOnce() -> Vec<SearchEntry>,
) -> Option<String> {
    show_toast(ctx);
    if blocked {
        return None;
    }
    if !ctx.data(|d| d.get_temp::<bool>(key("init")).unwrap_or(false)) {
        ctx.data_mut(|d| d.insert_temp(key("init"), true));
        if std::env::var_os("OVENLING_SHOW_ABOUT").as_deref() == Some(std::ffi::OsStr::new("1")) {
            open_about(ctx);
        }
    }
    if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F)) {
        open(ctx, Panel::Search(String::new()));
    }
    let mut panel = ctx
        .data(|d| d.get_temp::<Panel>(key("panel")))
        .unwrap_or_default();
    if matches!(panel, Panel::Closed) {
        return None;
    }
    let mut choice = None;
    let mut close = false;
    if matches!(panel, Panel::About) {
        if crate::about_dialog(ctx, app, version, revision, icon, true) {
            open(ctx, Panel::Closed);
        }
        return None;
    }
    let modal = egui::Modal::new(key("search")).show(ctx, |ui| {
        ui.set_width((ctx.content_rect().width() - 70.).clamp(180., 440.));
        ui.spacing_mut().item_spacing = vec2(8., 8.);
        let height = (ctx.content_rect().height() - 145.).clamp(70., 390.);
        match &mut panel {
            Panel::Search(query) => {
                ui.heading("Search settings");
                let focus = ctx.data_mut(|d| d.remove_temp::<bool>(key("focus")).unwrap_or(false));
                let cancel = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
                let enter = ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
                let arrow = ui.input_mut(|i| {
                    if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                        1
                    } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                        -1
                    } else {
                        0
                    }
                });
                let field = crate::search(ui, query);
                if focus {
                    field.request_focus();
                }
                if cancel {
                    close = true;
                }
                let mut results = entries();
                results.retain(|e| {
                    crate::matches(query, &e.label, &format!("{} {}", e.group, e.keywords))
                });
                results.sort_by(|a, b| a.group.cmp(&b.group));
                let mut selected = ctx
                    .data(|d| d.get_temp::<usize>(key("selection")))
                    .unwrap_or(0);
                if focus || field.changed() {
                    selected = 0;
                }
                selected = selected
                    .saturating_add_signed(arrow)
                    .min(results.len().saturating_sub(1));
                ctx.data_mut(|d| d.insert_temp(key("selection"), selected));
                egui::ScrollArea::vertical()
                    .max_height(height)
                    .show(ui, |ui| {
                        if results.is_empty()
                            && empty(
                                ui,
                                "No matching settings",
                                "Try a different search.",
                                Some("Clear search"),
                            )
                        {
                            query.clear();
                            field.request_focus();
                        }
                        let mut group = None;
                        for (index, e) in results.iter().enumerate() {
                            if group != Some(e.group.as_str()) {
                                ui.add_space(6.);
                                ui.label(highlighted(ui, &e.group, query));
                                group = Some(e.group.as_str());
                            }
                            let row = ui.add(
                                Button::new(highlighted(ui, &e.label, query))
                                    .selected(index == selected)
                                    .frame_when_inactive(false)
                                    .min_size(vec2(ui.available_width(), CONTROL_HEIGHT)),
                            );
                            if (arrow != 0 || field.changed()) && index == selected {
                                row.scroll_to_me(None);
                            }
                            if row.clicked() || (enter && index == selected) {
                                choice = Some(e.key.clone());
                            }
                        }
                    });
            }
            Panel::Closed | Panel::About => {}
        }
    });
    if let Some(hit) = &choice {
        let until = ctx.input(|i| i.time) + crate::TARGET_SECONDS;
        ctx.data_mut(|d| d.insert_temp(key("target"), (hit.clone(), until)));
        close = true;
    }
    if close || modal.should_close() {
        open(ctx, Panel::Closed);
    } else {
        ctx.data_mut(|d| d.insert_temp(key("panel"), panel));
    }
    choice
}

pub fn reveal(ctx: &Context, name: &str) {
    let until = ctx.input(|i| i.time) + crate::TARGET_SECONDS;
    ctx.data_mut(|d| d.insert_temp(key("target"), (name.to_owned(), until)));
    ctx.request_repaint();
}
pub fn target(ui: &Ui, name: &str, rect: Rect) {
    if let Some((id, until)) = ui.data(|d| d.get_temp::<(String, f64)>(key("target")))
        && id == name
    {
        let left = until - ui.input(|i| i.time);
        if left > 0. {
            if left > 1.5 {
                ui.scroll_to_rect(rect, Some(Align::Center));
            }
            ui.painter().rect_stroke(
                rect.expand(2.),
                CONTROL_RADIUS,
                Stroke::new(crate::FOCUS_WIDTH, surface(ui, ACCENT)),
                StrokeKind::Inside,
            );
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
    }
}

pub fn dialog_heading(ui: &mut Ui, title: &str, description: &str) {
    ui.heading(title);
    if !description.is_empty() {
        ui.add(egui::Label::new(description).wrap());
    }
    ui.add_space(6.);
}
pub fn keycap(ui: &mut Ui, label: &str, active: bool) -> Response {
    ui.add(
        Button::new(label)
            .selected(active)
            .min_size(vec2(52., CONTROL_HEIGHT)),
    )
}

pub fn empty(ui: &mut Ui, title: &str, hint: &str, action: Option<&str>) -> bool {
    ui.vertical_centered(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(32.), egui::Sense::hover());
        let stroke = Stroke::new(1.8_f32, muted(ui));
        ui.painter()
            .rect_stroke(r.shrink(4.), 5., stroke, StrokeKind::Inside);
        ui.painter().line_segment(
            [r.center() - vec2(5., 0.), r.center() + vec2(5., 0.)],
            stroke,
        );
        ui.strong(title);
        ui.label(RichText::new(hint).color(muted(ui)));
        action.is_some_and(|a| ui.button(a).clicked())
    })
    .inner
}
pub fn drop_target(ui: &Ui, rect: Rect, count: usize, valid: bool) {
    let color = if valid {
        surface(ui, ACCENT)
    } else {
        ui.visuals().error_fg_color
    };
    let p = ui.painter();
    if rect.height() <= 5. || rect.width() <= 5. {
        p.rect_filled(rect, 2., color);
    } else {
        p.rect_stroke(
            rect,
            CONTROL_RADIUS,
            Stroke::new(2.0_f32, color),
            StrokeKind::Inside,
        );
    }
    if count > 1 || !valid {
        let text = if valid {
            format!("{count}")
        } else {
            "×".into()
        };
        let badge = Rect::from_center_size(rect.right_center() - vec2(16., 0.), vec2(30., 22.));
        p.rect_filled(badge, 11., color);
        p.text(
            badge.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(13.),
            if ui.visuals().dark_mode {
                Color32::BLACK
            } else {
                Color32::WHITE
            },
        );
    }
}

/// A slow operation is visible after 180 ms. Rendering stops with the host job.
pub fn progress(ui: &mut Ui, label: &str, fraction: Option<f32>, cancel: bool) -> bool {
    let id = ui.make_persistent_id(("loading", label));
    let frame = ui.ctx().cumulative_pass_nr();
    let now = ui.input(|i| i.time);
    let start = ui
        .data(|d| d.get_temp::<(u64, f64)>(id))
        .filter(|(last, _)| frame <= last + 1)
        .map_or(now, |(_, start)| start);
    ui.data_mut(|d| d.insert_temp(id, (frame, start)));
    if now - start < crate::LOADING_DELAY {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(
                (crate::LOADING_DELAY - (now - start)).max(0.001),
            ));
        ui.allocate_space(vec2(1., CONTROL_HEIGHT));
        return false;
    }
    ui.horizontal_wrapped(|ui| {
        if let Some(n) = fraction {
            ui.add(egui::ProgressBar::new(n.clamp(0., 1.)).desired_width(88.));
        } else if crate::motion_duration(ui) > 0. {
            ui.spinner();
        }
        ui.label(label);
        cancel && ui.button("Cancel").clicked()
    })
    .inner
}
pub fn loading(ui: &mut Ui, label: &str) {
    progress(ui, label, None, false);
}
/// Hosts pass the editable revision to prevent undoing a newer action.
pub fn undo_toast(ctx: &Context, text: &str, revision: u64) {
    toast(ctx, text, Severity::Success);
    ctx.data_mut(|d| d.insert_temp(key("undo"), revision));
}
pub fn take_undo(ctx: &Context, current: u64) -> bool {
    ctx.data_mut(|d| {
        if d.get_temp::<u64>(key("undo")) != Some(current) {
            d.remove::<u64>(key("undo"));
        }
        d.remove_temp::<u64>(key("undo-click")) == Some(current)
    })
}
pub fn toast(ctx: &Context, text: &str, kind: Severity) {
    ctx.data_mut(|d| d.remove::<u64>(key("undo")));
    let end = ctx.input(|i| i.time) + crate::TOAST_SECONDS;
    ctx.data_mut(|d| d.insert_temp(key("toast"), (text.to_owned(), kind, end)));
    ctx.request_repaint();
}
pub fn show_toast(ctx: &Context) {
    let Some((message, kind, end)) =
        ctx.data(|d| d.get_temp::<(String, Severity, f64)>(key("toast")))
    else {
        return;
    };
    let remaining = end - ctx.input(|i| i.time);
    if remaining <= 0. {
        ctx.data_mut(|d| d.remove::<(String, Severity, f64)>(key("toast")));
        return;
    }
    egui::Area::new(key("notification"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-18., -62.))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_width((ctx.content_rect().width() - 74.).clamp(100., 300.));
                crate::banner(ui, kind, &message);
                if let Some(rev) = ctx.data(|d| d.get_temp::<u64>(key("undo")))
                    && ui.button("Undo").clicked()
                {
                    ctx.data_mut(|d| {
                        d.insert_temp(key("undo-click"), rev);
                        d.remove::<(String, Severity, f64)>(key("toast"));
                    });
                    ctx.request_repaint();
                }
                if crate::motion_duration(ui) > 0. {
                    ui.add(
                        egui::ProgressBar::new((remaining / crate::TOAST_SECONDS) as f32)
                            .desired_height(2.),
                    );
                }
            });
        });
    ctx.request_repaint_after(std::time::Duration::from_millis(60));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delayed_action_never_undoes_an_unrelated_revision() {
        let ctx = Context::default();
        undo_toast(&ctx, "Removed", 2);
        ctx.data_mut(|d| d.insert_temp(key("undo-click"), 2_u64));
        assert!(!take_undo(&ctx, 3));
        assert!(ctx.data(|d| d.get_temp::<u64>(key("undo"))).is_none());
    }
    #[test]
    fn unicode_search_highlights_matching_terms_without_damaging_labels() {
        egui::__run_test_ui(|ui| {
            let job = highlighted(ui, "Schön · Shelf size", "SHELF size");
            assert_eq!(job.text, "Schön · Shelf size");
            assert_eq!(
                job.sections
                    .iter()
                    .filter(|s| s.format.background == ACCENT)
                    .count(),
                2
            );
        });
    }
}
