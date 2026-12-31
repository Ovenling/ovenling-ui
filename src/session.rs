//! Per-user window preferences, independent of the editable settings draft.
use egui::{Context, Id, Vec2};
use std::{env, fs, path::PathBuf};

#[derive(Clone, Default)]
struct State {
    page: String,
    scroll: f32,
    size: Vec2,
}
fn path(app: &str) -> Option<PathBuf> {
    if app.is_empty()
        || !app
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
    {
        return None;
    }
    let root = if cfg!(windows) {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    } else {
        env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
    }?;
    Some(
        root.join(format!(
            "ing.ovenl.{}",
            app.to_ascii_lowercase().replace(' ', "_")
        ))
        .join("settings-window"),
    )
}
fn load(app: &str) -> Option<State> {
    let text = fs::read_to_string(path(app)?).ok()?;
    let mut lines = text.lines();
    let mut dims = lines.next()?.split_whitespace();
    let mut num = || {
        dims.next()?
            .parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && *v >= 0.)
    };
    Some(State {
        size: egui::vec2(num()?, num()?),
        scroll: num()?,
        page: lines.next().unwrap_or_default().into(),
    })
}
pub fn saved_size(app: &str) -> Option<Vec2> {
    let s = load(app)?.size;
    (s.x >= 300. && s.y >= 180. && s.x <= 8192. && s.y <= 8192.).then_some(s)
}
fn update(ctx: &Context, app: &str, edit: impl FnOnce(&mut State)) {
    let id = Id::NULL.with(("window-state", app));
    let mut state = ctx
        .data(|d| d.get_temp::<State>(id))
        .unwrap_or_else(|| load(app).unwrap_or_default());
    let before = state.clone();
    edit(&mut state);
    let changed =
        state.page != before.page || state.scroll != before.scroll || state.size != before.size;
    ctx.data_mut(|d| d.insert_temp(id, state.clone()));
    let time = ctx.input(|i| i.time);
    let due = id.with("write");
    if changed {
        ctx.data_mut(|d| d.insert_temp(due, time + 0.25));
        ctx.request_repaint_after(std::time::Duration::from_millis(260));
    }
    if ctx
        .data(|d| d.get_temp::<f64>(due))
        .is_some_and(|t| time >= t || ctx.input(|i| i.viewport().close_requested()))
    {
        ctx.data_mut(|d| d.remove::<f64>(due));
        if let Some(file) = path(app)
            && let Some(parent) = file.parent()
            && fs::create_dir_all(parent).is_ok()
        {
            let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
            let data = format!(
                "{} {} {}\n{}\n",
                state.size.x,
                state.size.y,
                state.scroll,
                state.page.replace(['\r', '\n'], " ")
            );
            if fs::write(&tmp, data).is_ok() {
                let _ = fs::rename(tmp, file);
            }
        }
    }
}
pub fn remember_size(ctx: &Context, app: &str, size: Vec2) {
    if size.is_finite()
        && size.x >= 300.
        && size.y >= 180.
        && !ctx
            .input(|i| i.viewport().maximized == Some(true) || i.viewport().minimized == Some(true))
    {
        update(ctx, app, |s| {
            s.size = egui::vec2(size.x.round(), size.y.round())
        });
    }
}
pub fn remember(ctx: &Context, app: &str, page: &str, scroll: f32) -> Option<(String, f32)> {
    let first = Id::NULL.with(("restore-window", app));
    let init = ctx.data_mut(|d| {
        let first_call = d.get_temp::<bool>(first) != Some(true);
        d.insert_temp(first, true);
        first_call
    });
    let mut restore = None;
    update(ctx, app, |s| {
        if init && !s.page.is_empty() {
            restore = Some((s.page.clone(), s.scroll));
        } else {
            s.page = page.into();
            s.scroll = scroll.max(0.).round();
        }
    });
    restore
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_stays_in_application_directory() {
        assert!(path("../parent").is_none());
        assert!(
            path("Rolling Pin")
                .unwrap()
                .ends_with("ing.ovenl.rolling_pin/settings-window")
        );
    }
}
