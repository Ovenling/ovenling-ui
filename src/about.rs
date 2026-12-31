use egui::{Align, Button, Context, Frame, Layout, RichText, Stroke, Ui, Vec2, vec2};

/// A standalone About action for hosts that manage their own settings tools.
pub fn about_button(ui: &mut Ui) -> egui::Response {
    crate::tool_button(ui, "About", true, |p, r, c| {
        let stroke = Stroke::new(1.6, c);
        p.circle_stroke(r.center(), 7.6, stroke);
        p.circle_filled(r.center() - vec2(0., 3.), 1., c);
        p.line_segment([r.center(), r.center() + vec2(0., 4.)], stroke);
    })
}

/// Returns true when dismissed. Escape and backdrop clicks work with either footer.
pub fn about_dialog(
    ctx: &Context,
    app: &str,
    version: &str,
    revision: &str,
    icon: Option<egui::TextureId>,
    show_close: bool,
) -> bool {
    about_dialog_with_licenses(ctx, app, version, revision, icon, show_close, |_| {})
}

/// Like [`about_dialog`], with additional notices in the scrollable body.
/// Use [`license_section`] once per dependency and add any local file actions
/// here. The notices remain visible even when the MIT disclosure is collapsed.
pub fn about_dialog_with_licenses(
    ctx: &Context,
    app: &str,
    version: &str,
    revision: &str,
    icon: Option<egui::TextureId>,
    show_close: bool,
    licenses: impl FnOnce(&mut Ui),
) -> bool {
    let revision = option_env!("OVENLING_REVISION")
        .or(option_env!("GITHUB_SHA"))
        .unwrap_or(revision);
    let modal = egui::Modal::new(egui::Id::NULL.with("ovenling-about"))
        .backdrop_color(egui::Color32::from_black_alpha(60))
        .frame(
            Frame::popup(&ctx.style_of(ctx.theme()))
                .inner_margin(20)
                .corner_radius(12),
        )
        .show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 72.).clamp(200., 390.));
            contents(ui, app, version, revision, icon, show_close, licenses)
        });
    modal.inner || modal.should_close()
}

// Keep non-product hosts such as the component gallery on the family homepage.
fn product_site(app: &str) -> &'static str {
    match app {
        "Rolling Pin" => "ovenl.ing/rolling-pin",
        "Cookie Cutter" => "ovenl.ing/cookie-cutter",
        "Pantry" => "ovenl.ing/pantry",
        "Parchment" => "ovenl.ing/parchment",
        "Swirl" => "ovenl.ing/swirl",
        "Layercake" => "ovenl.ing/layercake",
        "Toast" => "ovenl.ing/toast",
        "Yellow π" => "ovenl.ing/yellow-pi",
        _ => "ovenl.ing",
    }
}

fn contents(
    ui: &mut Ui,
    app: &str,
    version: &str,
    revision: &str,
    icon: Option<egui::TextureId>,
    show_close: bool,
    licenses: impl FnOnce(&mut Ui),
) -> bool {
    let build = if revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit()) {
        &revision[..10]
    } else {
        revision
    };
    let system = format!("{} · {}", std::env::consts::OS, std::env::consts::ARCH);
    let scale = format!("{:.0}%", ui.ctx().pixels_per_point() * 100.);
    let theme = if ui.visuals().dark_mode {
        "Dark"
    } else {
        "Light"
    };
    let compact = ui.ctx().content_rect().height() < 380.;
    let height = (ui.ctx().content_rect().height() - if compact { 110. } else { 134. }).max(80.);
    ui.set_max_height(height + 74.);
    ui.spacing_mut().item_spacing = vec2(8., if compact { 5. } else { 10. });
    egui::ScrollArea::vertical()
        .max_height(height)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = if compact { 3. } else { 6. };
            ui.horizontal(|ui| {
                if let Some(icon) = icon {
                    ui.image((icon, Vec2::splat(60.)));
                    ui.add_space(4.);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.label(RichText::new(app).strong().size(23.));
                    ui.weak(format!("Version {version}"));
                    let site = product_site(app);
                    ui.hyperlink_to(site, format!("https://{site}"));
                });
            });
            Frame::new()
                .fill(crate::surface(ui, crate::SIDEBAR))
                .corner_radius(8)
                .inner_margin(egui::Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.spacing_mut().interact_size.y = if compact { 18. } else { 22. };
                    for (label, value) in [
                        ("Build", build),
                        ("System", &system),
                        ("Display scale", &scale),
                        ("Theme", theme),
                    ] {
                        ui.horizontal(|ui| {
                            ui.weak(label);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add(egui::Label::new(value).truncate())
                                    .on_hover_text(value);
                            });
                        });
                    }
                });
            ui.collapsing("Licenses", |ui| {
                ui.hyperlink_to("MIT License", "https://spdx.org/licenses/MIT.html");
                ui.label("Dependency licenses are listed in the bundled third-party notices.");
            });
            licenses(ui);
        });
    ui.separator();
    ui.horizontal(|ui| {
        if ui
            .add_sized([194., 36.], Button::new("Copy system information"))
            .clicked()
        {
            ui.ctx().copy_text(format!(
                "{app} {version}\nBuild {revision}\n{system}\nDisplay scale {scale}\nTheme {theme}"
            ));
            crate::toast(
                ui.ctx(),
                "System information copied",
                crate::Severity::Success,
            );
        }
        show_close
            && ui
                .with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_sized([86., 36.], Button::new("Close")).clicked()
                })
                .inner
    })
    .inner
}

/// Display a titled third-party notice and its license and source links.
/// The first line of the notice is its heading. Reflow hard-wrapped paragraphs
/// so the same plain text can be installed alongside the application.
pub fn license_section(ui: &mut Ui, notice: &str, links: &[(&str, &str)]) {
    let mut lines = notice.trim().lines();
    let Some(title) = lines.next() else { return };
    ui.separator();
    ui.strong(title);
    if !links.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for &(label, url) in links {
                ui.hyperlink_to(label, url);
            }
        });
    }
    let mut paragraph = String::new();
    for line in lines.chain(std::iter::once("")) {
        if line.trim().is_empty() {
            if !paragraph.is_empty() {
                ui.add(egui::Label::new(std::mem::take(&mut paragraph)).wrap());
            }
        } else {
            if !paragraph.is_empty() {
                paragraph.push(' ');
            }
            paragraph.push_str(line.trim());
        }
    }
}
