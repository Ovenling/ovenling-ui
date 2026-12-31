//! Interactive examples and the exact scenes used by the gallery's PNG tests.
use egui::{
    Align, Button, Color32, Context, Frame, Id, Layout, Margin, Rect, RichText, Stroke, StrokeKind,
    Ui, Vec2, vec2,
};
use o::Severity;
use ovenling_ui as o;

pub const PAGES: [&str; 6] = [
    "Controls",
    "Inputs",
    "Navigation",
    "Feedback",
    "Dialogs",
    "Foundations",
];
const DESCRIPTIONS: [&str; 6] = [
    "Try the controls, then apply or discard your changes.",
    "Edit values directly, step through a range or pick a color.",
    "Browse actions with a mouse or keyboard.",
    "Compare messages, progress and drop targets.",
    "Open a dialog to check its focus and dismissal behavior.",
    "Inspect the palette, typography and layout scale.",
];

pub fn configure(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::empty();
    fonts.font_data.insert(
        "Inter".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/Inter-Regular.ttf"
        ))),
    );
    for f in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts.families.insert(f, vec!["Inter".into()]);
    }
    o::register_section_font(
        &mut fonts,
        egui::FontData::from_static(include_bytes!("../assets/Inter-SemiBold.ttf")),
    );
    ctx.set_fonts(fonts);
}

#[derive(Clone, PartialEq)]
struct Draft {
    preview: bool,
    labels: bool,
    layout: usize,
    size: i32,
    name: String,
    color: [u8; 4],
}
impl Default for Draft {
    fn default() -> Self {
        Self {
            preview: true,
            labels: false,
            layout: 0,
            size: 128,
            name: "Main Shelf".into(),
            color: o::ACCENT.to_array(),
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Dialog {
    Changes,
    Shortcut,
    Delete,
}
pub struct Gallery {
    pub page: usize,
    pub dark: bool,
    pub reduced: bool,
    disabled: bool,
    busy: bool,
    draft: Draft,
    saved: Draft,
    history: o::History<Draft>,
    popup: Option<Dialog>,
    recording: bool,
    keys: Vec<String>,
    query: String,
    validation: String,
    progress: bool,
    error: bool,
    selected: usize,
    items: bool,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            page: 0,
            dark: true,
            reduced: false,
            disabled: false,
            busy: false,
            draft: Draft {
                size: 160,
                ..Draft::default()
            },
            saved: Draft::default(),
            history: o::History::default(),
            popup: None,
            recording: false,
            keys: vec!["Ctrl+Shift+K".into()],
            query: String::new(),
            validation: "12x".into(),
            progress: true,
            error: true,
            selected: 0,
            items: false,
        }
    }
}
fn label(ui: &Ui, text: &str) -> RichText {
    o::section_title(ui, text).size(o::BODY_SIZE)
}
fn hint(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).color(o::muted(ui)));
}
fn box_frame(ui: &Ui) -> Frame {
    Frame::new()
        .fill(o::surface(ui, o::SIDEBAR))
        .stroke(Stroke::new(1., o::surface(ui, o::DIVIDER)))
        .corner_radius(o::WINDOW_RADIUS)
        .inner_margin(16)
}
fn card(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    box_frame(ui).show(ui, |ui| {
        ui.set_width(ui.available_width());
        o::heading(ui, title);
        body(ui);
    });
    ui.add_space(o::GAP_XS);
}
fn row(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [
                o::label_width(ui.available_width()).min(154.),
                o::CONTROL_HEIGHT,
            ],
            egui::Label::new(title).halign(Align::Min),
        );
        add(ui);
    });
}
fn line_icon(p: &egui::Painter, r: Rect, c: Color32, index: usize) {
    let stroke = Stroke::new(1.6, c);
    let at = |x: f32, y: f32| r.center() + vec2(x, y);
    let line = |a, b| {
        p.line_segment([a, b], stroke);
    };
    let frame = |x, y, w, h| {
        p.rect_stroke(
            Rect::from_min_size(at(x, y), vec2(w, h)),
            2.,
            stroke,
            StrokeKind::Inside,
        );
    };
    match index {
        0 => {
            for (y, x) in [(-5., -3.), (0., 3.), (5., -1.)] {
                line(at(-8., y), at(8., y));
                p.circle_filled(at(x, y), 2.3, c);
            }
        }
        1 => {
            frame(-8., -6., 16., 12.);
            line(at(-3., -2.), at(-3., 2.));
        }
        2 => {
            frame(-8., -7., 16., 14.);
            line(at(-2., -6.), at(-2., 6.));
        }
        3 => {
            frame(-8., -7., 16., 12.);
            line(at(-5., 5.), at(-5., 8.));
            line(at(-5., 8.), at(-2., 5.));
            line(at(-4., -1.), at(4., -1.));
        }
        4 => {
            frame(-8., -7., 16., 14.);
            line(at(-7., -2.), at(7., -2.));
            p.circle_filled(at(-4., -4.5), 1., c);
        }
        _ => {
            for x in [-7., 1.] {
                for y in [-7., 1.] {
                    frame(x, y, 6., 6.);
                }
            }
        }
    }
}
fn brand(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(30., 30.), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(r, 8., o::ACCENT);
        let ink = o::BODY;
        let inset = r.shrink(6.);
        p.rect_stroke(inset, 3., Stroke::new(2., ink), StrokeKind::Inside);
        p.hline(inset.x_range(), inset.top() + 6., Stroke::new(1.7, ink));
        for x in [10., 14., 18.] {
            p.circle_filled(r.min + vec2(x, 9.5), 1., ink);
        }
        p.hline(
            inset.shrink(5.).x_range(),
            r.top() + 18.,
            Stroke::new(1.7, ink),
        );
        ui.label(o::section_title(ui, "Ovenling").size(18.));
    });
}

impl Gallery {
    fn nav(&mut self, ui: &mut Ui) {
        ui.add_space(20.);
        Frame::new()
            .inner_margin(Margin::symmetric(16, 0))
            .show(ui, |ui| {
                brand(ui);
                ui.add_space(24.);
                ui.label(label(ui, "Components").color(o::muted(ui)).size(13.));
            });
        ui.add_space(6.);
        ui.spacing_mut().item_spacing.y = 0.;
        for (index, title) in PAGES.iter().enumerate() {
            let (rect, r) = ui.allocate_exact_size(
                vec2(ui.available_width(), o::ROW_HEIGHT),
                egui::Sense::click(),
            );
            if r.clicked() {
                self.page = index;
            }
            o::category(ui, &r, self.page == index, title, |p, rect, c| {
                line_icon(p, rect, c, index)
            });
            if self.page == index {
                o::marker(ui, Id::unique("nav-marker"), rect);
            }
        }
        ui.add_space(24.);
        Frame::new()
            .inner_margin(Margin::symmetric(16, 0))
            .show(ui, |ui| {
                ui.label(label(ui, "Preview").color(o::muted(ui)).size(13.));
                ui.add_space(8.);
                for (flag, title) in [
                    (&mut self.disabled, "Disabled"),
                    (&mut self.busy, "Busy"),
                    (&mut self.reduced, "Reduce motion"),
                ] {
                    switch(ui, flag, title);
                }
            });
    }
    fn apply(&mut self, ctx: &Context) {
        if !self.busy && !self.disabled {
            self.saved = self.draft.clone();
            self.history = Default::default();
            o::toast(ctx, "Preview settings applied", Severity::Success);
        }
    }
    fn footer(&mut self, ui: &mut Ui) {
        let count = [
            self.draft.preview != self.saved.preview,
            self.draft.labels != self.saved.labels,
            self.draft.layout != self.saved.layout,
            self.draft.size != self.saved.size,
            self.draft.name != self.saved.name,
            self.draft.color != self.saved.color,
        ]
        .into_iter()
        .filter(|v| *v)
        .count();
        ui.horizontal_centered(|ui| {
            let active = !self.busy && !self.disabled;
            if let Some(redo) = o::history_buttons(
                ui,
                active && self.history.can_undo(),
                active && self.history.can_redo(),
            ) {
                self.history.step(&mut self.draft, redo);
            }
            o::change_count(ui, count);
            let buttons = o::actions(ui, active && count > 0, active && count > 0, self.busy);
            if buttons.apply.clicked() {
                self.apply(ui.ctx());
            }
            if buttons.discard.clicked() {
                self.draft = self.saved.clone();
                self.history = Default::default();
            }
        });
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let mut style = egui::Style::default();
        o::settings_style(&mut style, self.dark);
        if self.reduced {
            style.animation_time = 0.;
            o::reduce_motion(&mut style);
        }
        ui.set_style(style.clone());
        if ctx.global_style().as_ref() != &style {
            ctx.set_global_style(style);
        }
        let blocked = self.popup.is_some();
        let step = o::category_step(&ctx, blocked);
        if step != 0 {
            self.page = (self.page as i32 + step).rem_euclid(PAGES.len() as i32) as usize;
        }
        match o::command(&ctx, blocked || self.busy || self.disabled) {
            Some(o::Command::Apply) => self.apply(&ctx),
            Some(command @ (o::Command::Undo | o::Command::Redo)) => {
                self.history
                    .step(&mut self.draft, command == o::Command::Redo);
            }
            _ => {}
        }
        egui::Panel::bottom("footer")
            .exact_size(o::FOOTER_HEIGHT)
            .frame(o::footer_surface(self.dark))
            .show(ui, |ui| self.footer(ui));
        egui::Panel::left("rail")
            .exact_size(205.)
            .resizable(false)
            .frame(Frame::new().fill(o::surface(ui, o::SIDEBAR)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.nav(ui));
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(o::surface(ui, o::BODY)))
            .show(ui, |ui| {
                Frame::new()
                    .inner_margin(Margin::symmetric(24, 16))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(o::section_title(ui, PAGES[self.page]).size(24.));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.selectable_label(self.dark, "Dark").clicked() {
                                    self.dark = true;
                                }
                                if ui.selectable_label(!self.dark, "Light").clicked() {
                                    self.dark = false;
                                }
                                ui.separator();
                                o::tools(ui);
                            });
                        });
                        hint(ui, DESCRIPTIONS[self.page]);
                    });
                let before = self.draft.clone();
                egui::ScrollArea::vertical()
                    .id_salt(("page", self.page))
                    .auto_shrink([false, false])
                    .content_margin(Margin {
                        left: 24,
                        right: 24,
                        bottom: 20,
                        top: 4,
                    })
                    .show(ui, |ui| {
                        let disabled = self.disabled;
                        ui.add_enabled_ui(!disabled, |ui| match self.page {
                            0 => self.controls(ui),
                            1 => self.inputs(ui),
                            2 => self.navigation(ui),
                            3 => self.feedback(ui),
                            4 => self.dialogs(ui),
                            _ => self.foundations(ui),
                        });
                    });
                if self.draft != before {
                    self.history.record(
                        before,
                        ui.memory(|m| m.focused())
                            .filter(|id| egui::TextEdit::load_state(&ctx, *id).is_some()),
                    );
                }
            });
        self.modal(&ctx);
        if let Some(index) = o::settings_overlay(
            &ctx,
            "Ovenling UI",
            env!("CARGO_PKG_VERSION"),
            "Component gallery",
            None,
            self.popup.is_some(),
            || {
                PAGES
                    .iter()
                    .enumerate()
                    .map(|(i, t)| {
                        o::SearchEntry::new(i.to_string(), "Components", *t, DESCRIPTIONS[i])
                    })
                    .collect()
            },
        ) && let Ok(index) = index.parse()
        {
            self.page = index;
        }
    }
    fn controls(&mut self, ui: &mut Ui) {
        card(ui, "Display", |ui| {
            row(ui, "Layout", |ui| {
                for (index, title) in ["Spacious", "Compact"].iter().enumerate() {
                    ui.selectable_value(&mut self.draft.layout, index, *title);
                }
            });
            ui.separator();
            row(ui, "Square size", |ui| {
                let default = 128;
                let changed = self.draft.size != self.saved.size;
                o::number(
                    ui,
                    124.,
                    "Square size",
                    &mut self.draft.size,
                    64..=256,
                    1.,
                    " px",
                );
                if o::reset(ui, self.draft.size != default, "128 px").clicked() {
                    self.draft.size = default;
                }
                if changed {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(10.), egui::Sense::hover());
                    o::dirty_dot(ui, r.center());
                }
            });
            ui.separator();
            row(ui, "Accent color", |ui| {
                o::color(ui, &mut self.draft.color);
                let [r, g, b, _] = self.draft.color;
                hint(ui, &format!("#{r:02X}{g:02X}{b:02X}"));
            });
        });
        ui.columns(2, |cols| {
            card(&mut cols[0], "Switches", |ui| {
                switch(ui, &mut self.draft.preview, "Show previews");
                switch(ui, &mut self.draft.labels, "Show labels");
                ui.add_enabled_ui(false, |ui| {
                    switch(ui, &mut true, "Managed setting");
                });
            });
            card(&mut cols[1], "Shortcuts", |ui| {
                hint(ui, "Open the editor to record a key.");
                if o::keycap(
                    ui,
                    self.keys.first().map_or("Unbound", String::as_str),
                    false,
                )
                .clicked()
                {
                    self.popup = Some(Dialog::Shortcut);
                }
                ui.add_space(2.);
                ui.horizontal(|ui| {
                    o::keycap(ui, "Esc", false);
                    hint(ui, "Cancel");
                });
            });
        });
        card(ui, "Actions", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Show notification").clicked() {
                    o::toast(ui.ctx(), "Changes saved", Severity::Success);
                }
                if ui.button("Open dialog…").clicked() {
                    self.popup = Some(Dialog::Changes);
                }
                ui.add_enabled(false, Button::new("Unavailable"));
            });
        });
    }
    fn inputs(&mut self, ui: &mut Ui) {
        card(ui, "Text fields", |ui| {
            row(ui, "Shelf name", |ui| {
                ui.add(o::text(&mut self.draft.name, "Shelf name").desired_width(185.));
            });
            row(ui, "Search", |ui| {
                o::search(ui, &mut self.query);
            });
            row(ui, "Validation", |ui| {
                let r = ui.add(o::text(&mut self.validation, "Number").desired_width(100.));
                if self.validation.parse::<u32>().is_err() {
                    o::invalid(ui, &r, r.rect, "Enter a positive integer");
                    ui.colored_label(ui.visuals().error_fg_color, "Digits only");
                }
            });
        });
        card(ui, "Values", |ui| {
            row(ui, "Layout", |ui| {
                egui::ComboBox::from_id_salt("layout")
                    .icon(o::chevron)
                    .width(150.)
                    .selected_text(["Spacious", "Compact"][self.draft.layout])
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.draft.layout, 0, "Spacious");
                        ui.selectable_value(&mut self.draft.layout, 1, "Compact");
                    });
            });
            row(ui, "Square size", |ui| {
                o::number(
                    ui,
                    140.,
                    "Square size",
                    &mut self.draft.size,
                    64..=256,
                    1.,
                    " px",
                );
            });
            row(ui, "Custom color", |ui| {
                o::color(ui, &mut self.draft.color);
                if o::reset(
                    ui,
                    self.draft.color != o::ACCENT.to_array(),
                    "Ovenling amber",
                )
                .clicked()
                {
                    self.draft.color = o::ACCENT.to_array();
                }
            });
        });
    }
    fn navigation(&mut self, ui: &mut Ui) {
        card(ui, "Toolbar", |ui| {
            ui.horizontal_wrapped(|ui| {
                o::tools(ui);
                ui.separator();
                for (i, title) in PAGES.iter().take(4).enumerate() {
                    if o::tool_button(ui, title, true, |p, r, c| line_icon(p, r, c, i)).clicked() {
                        self.page = i;
                    }
                }
            });
        });
        card(ui, "Menu", |ui| {
            ui.scope(|ui| {
                o::menu_style(ui.style_mut());
                if o::menu_item(ui, "Search settings", "Ctrl+F", false).clicked() {
                    o::open_search(ui.ctx());
                }
                o::submenu(ui, "Layout", |ui| {
                    for i in 0..2 {
                        ui.selectable_value(&mut self.draft.layout, i, ["Spacious", "Compact"][i]);
                    }
                });
                o::menu_separator(ui);
                if o::menu_item(ui, "Delete shelf…", "Del", true).clicked() {
                    self.popup = Some(Dialog::Delete);
                }
            });
        });
        card(ui, "Navigation rows", |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            for (i, title) in ["Capture", "Editor", "Tools"].iter().enumerate() {
                let (r, response) = ui.allocate_exact_size(
                    vec2(ui.available_width(), o::ROW_HEIGHT),
                    egui::Sense::click(),
                );
                if response.clicked() {
                    self.selected = i;
                }
                o::category(ui, &response, self.selected == i, title, |p, r, c| {
                    line_icon(p, r, c, i)
                });
                if self.selected == i {
                    o::marker(ui, Id::unique("sample"), r);
                }
            }
        });
    }
    fn feedback(&mut self, ui: &mut Ui) {
        card(ui, "Messages", |ui| {
            for (kind, message) in [
                (
                    Severity::Info,
                    "Changes take effect when you reopen the editor.",
                ),
                (Severity::Success, "Settings saved."),
                (Severity::Warning, "A keyboard shortcut is already in use."),
                (Severity::Error, "Couldn’t read the selected folder."),
            ] {
                if kind != Severity::Error || self.error {
                    o::banner(ui, kind, message);
                }
            }
            if self.error && o::error_actions(ui, "Couldn’t read the selected folder.", true) {
                self.error = false;
                o::toast(ui.ctx(), "Folder loaded", Severity::Success);
            }
        });
        card(ui, "Progress", |ui| {
            if self.progress {
                if o::progress(ui, "Importing files…", Some(0.62), true) {
                    self.progress = false;
                }
            } else if ui.button("Restart import").clicked() {
                self.progress = true;
            }
            if ui.button("Show toast").clicked() {
                o::toast(ui.ctx(), "Import complete", Severity::Success);
            }
        });
        card(ui, "Drop targets", |ui| {
            ui.columns(2, |cols| {
                for (i, col) in cols.iter_mut().enumerate() {
                    let (r, _) = col.allocate_exact_size(
                        vec2(col.available_width(), 56.),
                        egui::Sense::hover(),
                    );
                    col.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        if i == 0 { "Drop files" } else { "Unavailable" },
                        egui::FontId::proportional(14.),
                        col.visuals().text_color(),
                    );
                    o::drop_target(col, r, 3, i == 0);
                }
            });
        });
    }
    fn dialogs(&mut self, ui: &mut Ui) {
        card(ui, "Confirmations", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (dialog, title) in [
                    (Dialog::Changes, "Unsaved changes…"),
                    (Dialog::Delete, "Delete shelf…"),
                    (Dialog::Shortcut, "Record shortcut…"),
                ] {
                    if ui.button(title).clicked() {
                        self.popup = Some(dialog);
                    }
                }
                if ui.button("About…").clicked() {
                    o::open_about(ui.ctx());
                }
            });
        });
        card(ui, "Empty state", |ui| {
            if self.items {
                if ui.button("Remove example item").clicked() {
                    self.items = false;
                }
            } else if o::empty(
                ui,
                "No items yet",
                "Add an example to populate this shelf.",
                Some("Add item"),
            ) {
                self.items = true;
            }
        });
        card(ui, "Unsaved changes", |ui| {
            hint(ui, "Toggle Busy in the sidebar to inspect pending actions.");
            let buttons = o::actions(ui, true, true, self.busy);
            if buttons.apply.clicked() {
                self.apply(ui.ctx());
            }
            if buttons.discard.clicked() {
                self.draft = self.saved.clone();
                self.history = Default::default();
            }
        });
    }
    fn foundations(&self, ui: &mut Ui) {
        card(ui, "Palette", |ui| {
            let dark = self.dark;
            for (name, color) in [
                ("Accent", o::ACCENT),
                ("Focus", o::tone(dark, o::ACCENT)),
                ("Body", o::tone(dark, o::BODY)),
                ("Sidebar", o::tone(dark, o::SIDEBAR)),
                ("Text", o::text_color(dark)),
                ("Success", o::success_color(dark)),
                ("Error", o::error_color(dark)),
            ] {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(38., 24.), egui::Sense::hover());
                    ui.painter().rect_filled(rect, 4., color);
                    ui.painter().rect_stroke(
                        rect,
                        4.,
                        ui.visuals().widgets.inactive.bg_stroke,
                        StrokeKind::Inside,
                    );
                    ui.add_sized([130., 24.], egui::Label::new(name).halign(Align::Min));
                    hint(
                        ui,
                        &format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b()),
                    );
                });
            }
        });
        card(ui, "Typography", |ui| {
            for (name, size) in [
                ("Page title", o::PAGE_SIZE),
                ("Section heading", o::SECTION_SIZE),
                ("Body text", o::BODY_SIZE),
                ("Secondary text", o::SMALL_SIZE),
            ] {
                ui.label(RichText::new(format!("{name}   ·   {size} pt")).size(size));
            }
        });
        card(ui, "Spacing", |ui| {
            ui.horizontal(|ui| {
                for size in [o::GAP_XS, o::GAP_SM, o::GAP_MD, o::GAP_LG, o::GAP_XL] {
                    let (r, _) = ui.allocate_exact_size(vec2(size, 18.), egui::Sense::hover());
                    ui.painter().rect_filled(r, 2., o::ACCENT);
                    ui.label(size.to_string());
                    ui.add_space(12.);
                }
            });
        });
    }
    fn modal(&mut self, ctx: &Context) {
        let Some(dialog) = self.popup else { return };
        let mut close = false;
        if self.recording {
            ctx.input_mut(|i| {
                i.events.retain(|event| {
                    if let egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } = event
                    {
                        if *key != egui::Key::Escape {
                            let mut chord = String::new();
                            for (on, title) in [
                                (modifiers.ctrl, "Ctrl+"),
                                (modifiers.alt, "Alt+"),
                                (modifiers.shift, "Shift+"),
                                (modifiers.mac_cmd, "Super+"),
                            ] {
                                if on {
                                    chord.push_str(title);
                                }
                            }
                            chord.push_str(key.name());
                            self.keys = vec![chord];
                        }
                        self.recording = false;
                        return false;
                    }
                    true
                })
            });
        }
        let modal = egui::Modal::new(Id::unique("dialog")).show(ctx, |ui| {
            ui.set_width(340.);
            match dialog {
                Dialog::Changes => {
                    if let Some(choice) = o::unsaved(ui, None, self.busy, false).choice {
                        match choice {
                            o::Decision::Apply => self.apply(ctx),
                            o::Decision::Discard => self.draft = self.saved.clone(),
                            o::Decision::KeepEditing => {}
                        }
                        close = true;
                    }
                }
                Dialog::Shortcut => {
                    if let Some(choice) =
                        o::shortcut_form(ui, "Open gallery", &self.keys, self.recording, None)
                    {
                        match choice {
                            o::ShortcutAction::Record => self.recording = true,
                            o::ShortcutAction::Cancel => self.recording = false,
                            o::ShortcutAction::Unbind | o::ShortcutAction::Remove(_) => {
                                self.keys.clear()
                            }
                            o::ShortcutAction::Restore => self.keys = vec!["Ctrl+Shift+K".into()],
                            o::ShortcutAction::Done => close = true,
                        }
                    }
                }
                Dialog::Delete => {
                    o::dialog_heading(
                        ui,
                        "Delete shelf?",
                        "Only the example shelf will be removed.",
                    );
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            close = true;
                        }
                        if ui
                            .button(
                                RichText::new("Delete shelf").color(ui.visuals().error_fg_color),
                            )
                            .clicked()
                        {
                            self.items = false;
                            close = true;
                        }
                    });
                }
            }
        });
        if close || modal.should_close() {
            self.popup = None;
            self.recording = false;
        }
    }
}

fn switch(ui: &mut Ui, value: &mut bool, label: &str) {
    let (response, ..) = o::switch_row(ui, value, label);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, response.enabled(), *value, label)
    });
}
