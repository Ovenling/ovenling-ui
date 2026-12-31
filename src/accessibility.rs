//! Keyboard ownership, visible focus and motion preferences shared by both egui versions.
use egui::{Context, Key, Modifiers, Response, Ui};
use std::sync::atomic::{AtomicBool, Ordering};

static SYSTEM_REDUCED: AtomicBool = AtomicBool::new(false);
#[cfg(all(target_os = "linux", feature = "portal"))]
pub(crate) fn set_reduced(ctx: &Context, value: bool) {
    if SYSTEM_REDUCED.swap(value, Ordering::Relaxed) != value {
        ctx.request_repaint();
    }
}

#[cfg(windows)]
fn windows_reduced() -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn SystemParametersInfoW(action: u32, param: u32, out: *mut i32, flags: u32) -> i32;
    }
    let mut enabled = 1_i32;
    // SAFETY: SPI_GETCLIENTAREAANIMATION writes a BOOL to our live local.
    unsafe { SystemParametersInfoW(0x1042, 0, &mut enabled, 0) != 0 && enabled == 0 }
}

pub fn reduced_motion() -> bool {
    static REQUEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *REQUEST.get_or_init(|| {
        matches!(
            std::env::var("OVENLING_REDUCED_MOTION").as_deref(),
            Ok("1" | "true")
        )
    }) {
        return true;
    }
    #[cfg(windows)]
    {
        use std::time::{Duration, Instant};
        thread_local! {static CHECK:std::cell::Cell<Option<Instant>>=const{std::cell::Cell::new(None)};}
        CHECK.with(|last| {
            if last
                .get()
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(1))
            {
                SYSTEM_REDUCED.store(windows_reduced(), Ordering::Relaxed);
                last.set(Some(Instant::now()));
            }
        });
    }
    SYSTEM_REDUCED.load(Ordering::Relaxed)
}

pub fn reduce_motion(style: &mut egui::Style) {
    style.animation_time = if reduced_motion() {
        0.
    } else {
        style.animation_time.clamp(0., crate::MOTION_TIME)
    };
    if style.animation_time == 0. {
        style.scroll_animation = egui::style::ScrollAnimation::none();
    }
}
pub fn motion_duration(ui: &Ui) -> f32 {
    if reduced_motion() {
        0.
    } else {
        ui.style().animation_time
    }
}
pub fn focus_ring(ui: &Ui, response: &Response) {
    if response.has_focus() && response.enabled() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.),
            crate::CONTROL_RADIUS,
            egui::Stroke::new(crate::FOCUS_WIDTH, crate::surface(ui, crate::ACCENT)),
            egui::StrokeKind::Inside,
        );
        if response.gained_focus() {
            response.scroll_to_me(None);
        }
    }
}
#[allow(deprecated)] // WidgetType is the spelling available in both egui 0.33 and 0.37.
pub fn named_button(response: &Response, label: &str) {
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, response.enabled(), label)
    });
}
pub fn category_step(ctx: &Context, blocked: bool) -> i32 {
    if blocked || crate::tools_open(ctx) || egui::Popup::is_any_open(ctx) {
        return 0;
    }
    let focused = ctx.memory(|m| m.focused());
    if focused.is_some_and(|id| egui::TextEdit::load_state(ctx, id).is_some()) {
        return 0;
    }
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::CTRL, Key::PageUp) {
            -1
        } else if i.consume_key(Modifiers::CTRL, Key::PageDown) {
            1
        } else {
            0
        }
    })
}
