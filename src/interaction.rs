//! Shared input policy. The host decides what can be edited or persisted.
use crate::{ACCENT, CONTROL_HEIGHT, CONTROL_RADIUS, button_visuals, muted, surface};
use egui::{Button, Color32, Context, Key, Modifiers, Response, RichText, Ui, vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Apply,
    Undo,
    Redo,
    Close,
}

/// Call only on the active settings surface. Give popups, recorders and
/// text editors first refusal. Enter is handled by the focused widget/form.
pub fn command(ctx: &Context, blocked: bool) -> Option<Command> {
    keyboard(ctx, blocked, true)
}
/// Embedded settings keep Escape with their host modal.
pub fn embedded_command(ctx: &Context, blocked: bool) -> Option<Command> {
    keyboard(ctx, blocked, false)
}
fn keyboard(ctx: &Context, blocked: bool, close: bool) -> Option<Command> {
    if blocked || crate::tools_open(ctx) || egui::Popup::is_any_open(ctx) {
        return None;
    }
    let focused = ctx.memory(|m| m.focused());
    let typing = focused.is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some());
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::CTRL, Key::S) {
            Some(Command::Apply)
        } else if typing {
            None
        } else if i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Z)
            || i.consume_key(Modifiers::CTRL, Key::Y)
        {
            Some(Command::Redo)
        } else if i.consume_key(Modifiers::CTRL, Key::Z) {
            Some(Command::Undo)
        } else if close && i.consume_key(Modifiers::NONE, Key::Escape) {
            Some(Command::Close)
        } else {
            None
        }
    })
}

/// Keep only reversible settings drafts, never credentials or live services.
pub struct History<T> {
    undo: std::collections::VecDeque<T>,
    redo: Vec<T>,
    group: Option<egui::Id>,
}
impl<T> Default for History<T> {
    fn default() -> Self {
        Self {
            undo: Default::default(),
            redo: Vec::new(),
            group: None,
        }
    }
}
impl<T> History<T> {
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn record(&mut self, before: T, group: Option<egui::Id>) {
        if group.is_none() || self.group != group {
            if self.undo.len() >= 64 {
                self.undo.pop_front();
            }
            self.undo.push_back(before);
        }
        self.group = group;
        self.redo.clear();
    }
    pub fn end_group(&mut self) {
        self.group = None;
    }
    pub fn step(&mut self, current: &mut T, redo: bool) -> bool {
        self.group = None;
        if redo {
            let Some(next) = self.redo.pop() else {
                return false;
            };
            self.undo.push_back(std::mem::replace(current, next));
        } else {
            let Some(previous) = self.undo.pop_back() else {
                return false;
            };
            self.redo.push(std::mem::replace(current, previous));
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Apply,
    Discard,
    KeepEditing,
}

pub struct Confirmation {
    pub choice: Option<Decision>,
    pub discard: Response,
    pub keep: Response,
    pub apply: Response,
}

/// Body for an egui Modal. Hosts retain native window ownership and save jobs.
pub fn unsaved(
    ui: &mut Ui,
    validation: Option<&str>,
    busy: bool,
    focus_keep: bool,
) -> Confirmation {
    let width = (ui.ctx().content_rect().width() - 88.).clamp(160., crate::DIALOG_WIDTH);
    ui.set_width(width);
    ui.spacing_mut().item_spacing = crate::ITEM_SPACING;
    ui.vertical_centered(|ui| {
        ui.heading("Unsaved changes");
        ui.label(if busy {
            "Applying changes…"
        } else {
            "Apply your changes before closing?"
        });
    });
    if let Some(error) = validation {
        banner(ui, Severity::Error, error);
    }
    ui.separator();
    let stacked = width < 418.;
    let size = vec2(
        if stacked { width } else { (width - 16.) / 3. },
        crate::DIALOG_BUTTON_HEIGHT,
    );
    let layout = if stacked {
        egui::Layout::top_down(egui::Align::Min)
    } else {
        egui::Layout::left_to_right(egui::Align::Center)
    };
    ui.allocate_ui_with_layout(
        vec2(width, if stacked { 128. } else { 36. }),
        layout,
        |ui| {
            button_visuals(ui, false);
            let discard = ui.add_enabled(
                !busy,
                Button::new(RichText::new("Discard changes").color(ui.visuals().error_fg_color))
                    .min_size(size),
            );
            let keep = ui.add_enabled(!busy, Button::new("Keep editing").min_size(size));
            if !busy && focus_keep {
                keep.request_focus();
            }
            if keep.has_focus() {
                ui.painter().rect_stroke(
                    keep.rect,
                    CONTROL_RADIUS,
                    ui.visuals().selection.stroke,
                    egui::StrokeKind::Outside,
                );
            }
            let apply = ui.add_enabled(
                !busy && validation.is_none(),
                Button::new(RichText::new("Apply changes").color(Color32::BLACK))
                    .fill(ACCENT)
                    .min_size(size),
            );
            crate::focus_ring(ui, &discard);
            crate::focus_ring(ui, &apply);
            let enter = !busy
                && validation.is_none()
                && !focus_keep
                && ui.memory(|m| m.focused().is_none())
                && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            let choice = if keep.clicked() {
                Some(Decision::KeepEditing)
            } else if discard.clicked() {
                Some(Decision::Discard)
            } else if apply.clicked() || enter {
                Some(Decision::Apply)
            } else {
                None
            };
            Confirmation {
                choice,
                discard,
                keep,
                apply,
            }
        },
    )
    .inner
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Info,
    Success,
    Warning,
    Error,
}
pub fn banner(ui: &mut Ui, severity: Severity, message: &str) -> Response {
    let dark = ui.visuals().dark_mode;
    let color = match severity {
        Severity::Error => ui.visuals().error_fg_color,
        Severity::Warning => surface(ui, ACCENT),
        Severity::Info => muted(ui),
        Severity::Success => {
            if dark {
                crate::SUCCESS
            } else {
                crate::LIGHT_SUCCESS
            }
        }
    };
    egui::Frame::new()
        .fill(color.gamma_multiply(if dark { 0.13 } else { 0.08 }))
        .inner_margin(crate::BANNER_MARGIN)
        .corner_radius(CONTROL_RADIUS)
        .show(ui, |ui| {
            ui.set_width(ui.available_width().max(1.));
            ui.add(egui::Label::new(RichText::new(message).color(color)).wrap());
        })
        .response
}

/// Optional actions for detailed errors. Retry stays with the application.
pub fn error_actions(ui: &mut Ui, message: &str, can_retry: bool) -> bool {
    ui.horizontal_wrapped(|ui| {
        let retry = can_retry && ui.button("Retry").clicked();
        if ui.button("Copy error").clicked() {
            ui.ctx().copy_text(message.to_owned());
        }
        retry
    })
    .inner
}

pub fn text<'a>(value: &'a mut String, hint: &str) -> egui::TextEdit<'a> {
    egui::TextEdit::singleline(value)
        .hint_text(hint.to_owned())
        .margin(crate::FIELD_MARGIN)
        .min_size(vec2(0., CONTROL_HEIGHT))
}

/// Render just the search field. Filtering never resets a hidden draft.
pub fn search(ui: &mut Ui, query: &mut String) -> Response {
    let id = ui.make_persistent_id("settings-search");
    let cancel = ui.memory(|m| m.has_focus(id))
        && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
    if cancel {
        query.clear();
    }
    let response = ui.add(
        text(query, "Search settings")
            .id(id)
            .desired_width(ui.available_width()),
    );
    if cancel {
        response.surrender_focus();
    }
    response
}

/// Collapsed by default so the full sidebar remains reachable on small screens.
pub fn find(ui: &mut Ui) -> String {
    let id = ui.make_persistent_id("settings-query");
    let open = ui.is_enabled()
        && !egui::Popup::is_any_open(ui.ctx())
        && ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F));
    let saved = ui.data(|d| d.get_temp::<String>(id));
    if !open && saved.is_none() {
        return String::new();
    }
    let mut query = saved.unwrap_or_default();
    let r = egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| search(ui, &mut query))
        .inner;
    if open {
        r.request_focus();
        r.scroll_to_me(None);
    }
    if !open && query.is_empty() && !r.has_focus() {
        ui.data_mut(|d| d.remove::<String>(id));
    } else {
        ui.data_mut(|d| d.insert_temp(id, query.clone()));
    }
    query
}
pub fn matches(query: &str, label: &str, keywords: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let text = format!("{label} {keywords}").to_lowercase();
    query
        .split_whitespace()
        .all(|term| text.contains(&term.to_lowercase()))
}

pub fn menu_style(style: &mut egui::Style) {
    style.spacing.item_spacing = crate::MENU_SPACING;
    style.spacing.button_padding = crate::MENU_PADDING;
    style.spacing.icon_spacing = 8.;
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.spacing.menu_margin = egui::Margin::same(4);
    for w in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
    ] {
        w.corner_radius = CONTROL_RADIUS.into();
    }
}
pub fn menu_icon(
    ui: &mut Ui,
    icon: egui::TextureId,
    label: &str,
    shortcut: &str,
    danger: bool,
    enabled: bool,
) -> Response {
    let color = if danger {
        ui.visuals().error_fg_color
    } else {
        ui.visuals().text_color()
    };
    ui.add_enabled(
        enabled,
        Button::image_and_text(
            egui::Image::from_texture((icon, egui::Vec2::splat(crate::ICON_SIZE))).tint(color),
            RichText::new(label).color(color),
        )
        .shortcut_text(shortcut)
        .frame_when_inactive(false)
        .min_size(vec2(ui.available_width(), CONTROL_HEIGHT)),
    )
}
pub fn menu_separator(ui: &mut Ui) {
    ui.add(egui::Separator::default().spacing(9.));
}
/// Use egui's nested menu management for arrow navigation and dismissal.
pub fn submenu<R>(ui: &mut Ui, label: &str, content: impl FnOnce(&mut Ui) -> R) -> Option<R> {
    ui.menu_button(label, |ui| {
        menu_style(ui.style_mut());
        content(ui)
    })
    .inner
}
pub fn menu_item(ui: &mut Ui, label: &str, shortcut: &str, danger: bool) -> Response {
    let mut label = RichText::new(label);
    if danger {
        label = label.color(ui.visuals().error_fg_color);
    }
    ui.add(
        Button::new(label)
            .shortcut_text(shortcut)
            .frame_when_inactive(false)
            .min_size(vec2(ui.available_width(), CONTROL_HEIGHT)),
    )
}
pub fn tooltip(response: Response, text: impl Into<String>) -> Response {
    let text = text.into();
    if response.enabled() {
        response.on_hover_text(text)
    } else {
        response.on_disabled_hover_text(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nested_surfaces_and_recorders_own_their_keys() {
        egui::__run_test_ui(|ui| {
            let ctx = ui.ctx();
            let press = |key, modifiers| {
                ctx.input_mut(|i| {
                    i.events.push(egui::Event::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers,
                    })
                })
            };
            press(Key::Escape, Modifiers::NONE);
            assert_eq!(embedded_command(ctx, false), None);
            assert_eq!(command(ctx, false), Some(Command::Close));
            press(Key::S, Modifiers::CTRL);
            assert_eq!(command(ctx, true), None);
            assert_eq!(command(ctx, false), Some(Command::Apply));
            press(Key::Z, Modifiers::CTRL | Modifiers::SHIFT);
            assert_eq!(command(ctx, false), Some(Command::Redo));
        });
    }
    #[test]
    fn disabled_motion_and_invalid_drafts_stay_disabled() {
        egui::__run_test_ui(|ui| {
            ui.style_mut().animation_time = 0.;
            crate::settings_style(ui.style_mut(), false);
            assert_eq!(ui.style().animation_time, 0.);
            let dialog = unsaved(ui, Some("Invalid"), false, false);
            assert!(!dialog.apply.enabled() && dialog.keep.enabled() && dialog.discard.enabled());
        });
    }
    #[test]
    fn history_groups_edits_and_forgets_abandoned_redo() {
        let mut history = History::default();
        history.record(0, Some(egui::Id::NULL));
        history.record(1, Some(egui::Id::NULL));
        let mut value = 2;
        assert!(history.step(&mut value, false));
        assert_eq!(value, 0);
        assert!(history.step(&mut value, true));
        assert_eq!(value, 2);
        history.step(&mut value, false);
        history.record(0, None);
        assert!(!history.step(&mut value, true));
    }
    #[test]
    fn search_matches_all_words_in_any_order() {
        assert!(matches(
            "KEYS   pin",
            "Pin from clipboard",
            "Global hotkeys"
        ));
        assert!(!matches("pin size", "Pin from clipboard", "Global hotkeys"));
    }
}
