use egui::{Response, Ui, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutAction {
    Record,
    Cancel,
    Remove(usize),
    Unbind,
    Restore,
    Done,
}

pub fn record_button(ui: &mut Ui, label: &str) -> Response {
    ui.horizontal(|ui| {
        crate::button_visuals(ui, false);
        ui.add_sized(vec2(ui.available_width(), 40.), egui::Button::new(label))
    })
    .inner
}

/// Place shortcut controls against the trailing edge, wrapping as needed.
/// Draw bindings in reverse order to keep their left-to-right reading order.
pub fn shortcut_controls(ui: &mut Ui, draw: impl FnOnce(&mut Ui)) -> Response {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), crate::CONTROL_HEIGHT),
        egui::Layout::right_to_left(egui::Align::Center).with_main_wrap(true),
        |ui| {
            ui.spacing_mut().item_spacing = egui::Vec2::splat(crate::GAP_SM);
            ui.spacing_mut().interact_size.y = crate::CONTROL_HEIGHT;
            draw(ui);
        },
    )
    .response
}

pub fn shortcut_form(
    ui: &mut Ui,
    title: &str,
    keys: &[String],
    recording: bool,
    error: Option<&str>,
) -> Option<ShortcutAction> {
    let mut action = None;
    crate::dialog_heading(ui, title, "");
    shortcut_controls(ui, |ui| {
        if keys.is_empty() {
            ui.weak("No shortcuts assigned");
        }
        for (i, k) in keys.iter().enumerate().rev() {
            if crate::keycap(ui, &format!("{k}  ×"), false)
                .on_hover_text("Remove shortcut")
                .clicked()
            {
                action = Some(ShortcutAction::Remove(i));
            }
        }
    });
    if recording {
        ui.horizontal_wrapped(|ui| {
            ui.label("Press a shortcut…\nEsc to cancel");
            if ui.button("Cancel").clicked() {
                action = Some(ShortcutAction::Cancel);
            }
        });
    } else if record_button(ui, "Record shortcut").clicked() {
        action = Some(ShortcutAction::Record);
    }
    if let Some(reason) = error {
        crate::banner(ui, crate::Severity::Error, reason);
    }
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        if ui
            .button("Unbind")
            .on_hover_text("Disable all shortcuts for this action")
            .clicked()
        {
            action = Some(ShortcutAction::Unbind);
        }
        if ui
            .button("Restore")
            .on_hover_text("Use inherited shortcuts")
            .clicked()
        {
            action = Some(ShortcutAction::Restore);
        }
        if ui
            .add(
                egui::Button::new("Done")
                    .selected(true)
                    .min_size(vec2(64., 32.)),
            )
            .clicked()
        {
            action = Some(ShortcutAction::Done);
        }
    });
    action
}

#[test]
fn shortcut_controls_align_each_line_to_the_right() {
    egui::__run_test_ui(|ui| {
        ui.set_width(150.);
        let right = ui.max_rect().right();
        shortcut_controls(ui, |ui| {
            for index in 0..3 {
                let (rect, _) = ui.allocate_exact_size(vec2(60., 32.), egui::Sense::click());
                let offset = if index == 1 { 60. + crate::GAP_SM } else { 0. };
                assert!((rect.right() - right + offset).abs() < 1., "{rect:?}");
            }
        });
    });
}
