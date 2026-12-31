use egui::{Color32, Id, Response, Ui, ecolor::Hsva, vec2};

fn parse_hex(s: &str, alpha: u8) -> Option<[u8; 4]> {
    let s = s.trim().trim_start_matches('#');
    if !matches!(s.len(), 6 | 8) || !s.is_ascii() {
        return None;
    }
    let mut bytes = [0, 0, 0, alpha];
    for (v, pair) in bytes.iter_mut().zip(s.as_bytes().chunks_exact(2)) {
        *v = u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok()?;
    }
    Some(bytes)
}

pub fn color(ui: &mut Ui, rgba: &mut [u8; 4]) -> Response {
    let id = ui.next_auto_id().with("hsv");
    let mut hsv = ui
        .data(|d| d.get_temp::<Hsva>(id))
        .filter(|h| h.to_srgba_unmultiplied() == *rgba)
        .unwrap_or_else(|| Hsva::from_srgba_unmultiplied(*rgba));
    let response = color_hsva(ui, &mut hsv);
    if response.changed() {
        *rgba = hsv.to_srgba_unmultiplied();
        ui.data_mut(|d| d.insert_temp(id, hsv));
    }
    response
}
pub fn color_hsva(ui: &mut Ui, hsv: &mut Hsva) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            ui.spacing().interact_size.y.max(22.),
            ui.spacing().interact_size.y.max(22.),
        ),
        egui::Sense::click(),
    );
    egui::color_picker::show_color_at(ui.painter(), (*hsv).into(), rect.shrink(2.));
    ui.painter().rect_stroke(
        rect,
        4.,
        ui.style().interact(&response).bg_stroke,
        egui::StrokeKind::Inside,
    );
    crate::named_button(&response, "Choose color");
    crate::focus_ring(ui, &response);
    color_popup(ui, response, hsv)
}
pub fn color_popup(ui: &mut Ui, mut response: Response, hsv: &mut Hsva) -> Response {
    let id = response.id;
    let old = *hsv;
    if let Some(rgb) = ui.data_mut(|d| d.remove_temp::<[u8; 3]>(id.with("picked"))) {
        *hsv =
            Hsva::from_srgba_unmultiplied([rgb[0], rgb[1], rgb[2], hsv.to_srgba_unmultiplied()[3]]);
    }
    let recent = Id::NULL.with("recent-colors");
    let last = id.with("last-color");
    let shown = egui::Popup::menu(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.spacing_mut().slider_width = 240.;
            ui.set_width(252.);
            egui::color_picker::color_picker_hsva_2d(ui, hsv, egui::color_picker::Alpha::OnlyBlend);
            let [r, g, b, a] = hsv.to_srgba_unmultiplied();
            let field = id.with("hex");
            let formatted = format!("#{r:02X}{g:02X}{b:02X}{a:02X}");
            let mut hex = if ui.memory(|m| m.has_focus(field)) {
                ui.data(|d| d.get_temp::<String>(field))
                    .unwrap_or(formatted)
            } else {
                formatted
            };
            ui.horizontal(|ui| {
                let edit = ui.add(
                    crate::text(&mut hex, "#RRGGBBAA")
                        .id(field)
                        .desired_width(106.)
                        .char_limit(9),
                );
                if let Some(rgba) = parse_hex(&hex, a) {
                    if edit.changed() {
                        *hsv = Hsva::from_srgba_unmultiplied(rgba);
                    }
                } else {
                    crate::invalid(ui, &edit, edit.rect, "Use six or eight hex digits");
                }
                #[cfg(any(windows, all(target_os = "linux", feature = "portal")))]
                if ui
                    .button("Pick color")
                    .on_hover_text("Pick a screen color · Esc cancels")
                    .clicked()
                {
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        if let Some(rgb) = pick() {
                            ctx.data_mut(|d| d.insert_temp(id.with("picked"), rgb));
                        } else {
                            crate::toast(&ctx, "No screen color selected", crate::Severity::Info);
                        }
                        ctx.request_repaint();
                    });
                }
            });
            ui.data_mut(|d| d.insert_temp(field, hex));
            ui.horizontal(|ui| {
                let mut rgba = hsv.to_srgba_unmultiplied();
                for (label, channel) in ["R", "G", "B", "A"].into_iter().zip(&mut rgba) {
                    ui.add(
                        egui::DragValue::new(channel)
                            .prefix(format!("{label} "))
                            .range(0..=255),
                    );
                }
                if rgba != hsv.to_srgba_unmultiplied() {
                    *hsv = Hsva::from_srgba_unmultiplied(rgba);
                }
            });
            ui.horizontal(|ui| {
                if ui.button("Keep color").clicked() {
                    let current = hsv.to_srgba_unmultiplied();
                    ui.data_mut(|d| {
                        let colors = d.get_temp_mut_or_default::<Vec<[u8; 4]>>(recent);
                        colors.retain(|v| *v != current);
                        colors.insert(0, current);
                        colors.truncate(5);
                    });
                }
                for c in ui
                    .data(|d| d.get_temp::<Vec<[u8; 4]>>(recent))
                    .unwrap_or_default()
                {
                    let (rect, button) =
                        ui.allocate_exact_size(vec2(20., 20.), egui::Sense::click());
                    ui.painter().rect_filled(
                        rect,
                        4.,
                        Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]),
                    );
                    crate::named_button(
                        &button,
                        &format!("Use color #{:02X}{:02X}{:02X}", c[0], c[1], c[2]),
                    );
                    crate::focus_ring(ui, &button);
                    if button.clicked() {
                        *hsv = Hsva::from_srgba_unmultiplied(c);
                    }
                }
            });
        });
    if shown.is_none()
        && let Some(c) = ui.data_mut(|d| d.remove_temp::<[u8; 4]>(last))
    {
        ui.data_mut(|d| {
            let colors = d.get_temp_mut_or_default::<Vec<[u8; 4]>>(recent);
            colors.retain(|v| *v != c);
            colors.insert(0, c);
            colors.truncate(5);
        });
    }
    if *hsv != old {
        ui.data_mut(|d| d.insert_temp(last, hsv.to_srgba_unmultiplied()));
        response.mark_changed();
    }
    response
}
#[cfg(all(target_os = "linux", feature = "portal"))]
fn pick() -> Option<[u8; 3]> {
    use futures_lite::{StreamExt, future};
    use std::collections::HashMap;
    use zbus::{
        Connection, Proxy,
        zvariant::{OwnedObjectPath, OwnedValue, Value},
    };
    future::block_on(future::or(
        async {
            let bus = Connection::session().await.ok()?;
            let dest = "org.freedesktop.portal.Desktop";
            let path = "/org/freedesktop/portal/desktop";
            let portal = Proxy::new(&bus, dest, path, "org.freedesktop.portal.Screenshot")
                .await
                .ok()?;
            let token = format!("ovenling_{}", std::process::id());
            let sender = bus
                .unique_name()?
                .as_str()
                .trim_start_matches(':')
                .replace('.', "_");
            let request = format!("{path}/request/{sender}/{token}");
            let reply = Proxy::new(
                &bus,
                dest,
                request.as_str(),
                "org.freedesktop.portal.Request",
            )
            .await
            .ok()?;
            let mut responses = reply.receive_signal("Response").await.ok()?;
            let opts = HashMap::from([("handle_token", Value::from(token.as_str()))]);
            let _: OwnedObjectPath = portal.call("PickColor", &("", opts)).await.ok()?;
            let signal = responses.next().await?;
            let (code, mut values): (u32, HashMap<String, OwnedValue>) =
                signal.body().deserialize().ok()?;
            if code != 0 {
                return None;
            }
            let (r, g, b): (f64, f64, f64) = values.remove("color")?.try_into().ok()?;
            Some([r, g, b].map(|c| (c * 255.).round() as u8))
        },
        async {
            async_io::Timer::after(std::time::Duration::from_secs(60)).await;
            None
        },
    ))
}
#[cfg(windows)]
fn pick() -> Option<[u8; 3]> {
    use std::{ffi::c_void, ptr::null_mut, time::Duration};
    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(p: *mut Point) -> i32;
        fn GetAsyncKeyState(k: i32) -> i16;
        fn GetDC(w: *mut c_void) -> *mut c_void;
        fn ReleaseDC(w: *mut c_void, dc: *mut c_void) -> i32;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn GetPixel(dc: *mut c_void, x: i32, y: i32) -> u32;
    }
    // SAFETY: GetCursorPos initializes a stack POINT. This thread releases
    // the borrowed desktop DC immediately after reading one pixel.
    unsafe {
        for _ in 0..3000 {
            std::thread::sleep(Duration::from_millis(20));
            if GetAsyncKeyState(27) < 0 {
                return None;
            }
            if GetAsyncKeyState(1) < 0 {
                let mut p = Point { x: 0, y: 0 };
                if GetCursorPos(&mut p) == 0 {
                    return None;
                }
                let dc = GetDC(null_mut());
                if dc.is_null() {
                    return None;
                }
                let c = GetPixel(dc, p.x, p.y);
                ReleaseDC(null_mut(), dc);
                let [r, g, b, _] = c.to_le_bytes();
                return (c != u32::MAX).then_some([r, g, b]);
            }
        }
    }
    None
}
#[cfg(test)]
mod tests {
    #[test]
    fn hex_preserves_or_replaces_alpha() {
        assert_eq!(super::parse_hex("#123456", 42), Some([18, 52, 86, 42]));
        assert_eq!(super::parse_hex("12345600", 42), Some([18, 52, 86, 0]));
        assert_eq!(super::parse_hex("#abcd", 42), None);
    }
}
