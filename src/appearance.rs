//! Desktop appearance preferences for the ordinary Settings window.

#[cfg(all(target_os = "linux", feature = "portal"))]
use std::{
    io::Write,
    os::unix::net::UnixStream,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
    thread::JoinHandle,
    time::Duration,
};

#[cfg(all(target_os = "linux", feature = "portal"))]
pub struct AppearanceWatcher {
    scheme: Arc<AtomicU8>,
    stop: UnixStream,
    worker: JoinHandle<()>,
}

#[cfg(all(target_os = "linux", feature = "portal"))]
impl AppearanceWatcher {
    pub fn start(context: &egui::Context, address: Option<String>) -> Result<Self, String> {
        let (stop, reader) = UnixStream::pair().map_err(|error| error.to_string())?;
        let cancel = async_io::Async::new(reader).map_err(|error| error.to_string())?;
        let scheme = Arc::new(AtomicU8::new(0));
        let current = scheme.clone();
        let context = context.clone();
        let worker = std::thread::Builder::new()
            .name("ovenling-appearance".into())
            .spawn(move || {
                // Signal-driven, with an fd cancellation wake: no UI-thread I/O or idle polling.
                let _ = futures_lite::future::block_on(futures_lite::future::or(
                    watch(&context, &current, address),
                    async {
                        let _ = cancel.readable().await;
                        Ok(())
                    },
                ));
                publish(&context, &current, 0);
            })
            .map_err(|error| error.to_string())?;
        Ok(Self {
            scheme,
            stop,
            worker,
        })
    }

    pub fn finished(&self) -> bool {
        self.worker.is_finished()
    }

    pub fn apply(&self, context: &egui::Context) {
        let preference = match self.scheme.load(Ordering::Acquire) {
            1 => egui::ThemePreference::Dark,
            2 => egui::ThemePreference::Light,
            _ => egui::ThemePreference::System,
        };
        if context.options(|options| {
            options.theme_preference != preference || options.fallback_theme != egui::Theme::Light
        }) {
            context.options_mut(|options| {
                options.theme_preference = preference;
                options.fallback_theme = egui::Theme::Light;
            });
        }
    }
}

#[cfg(all(target_os = "linux", feature = "portal"))]
impl Drop for AppearanceWatcher {
    fn drop(&mut self) {
        let _ = self.stop.write_all(&[1]);
    }
}

#[cfg(all(target_os = "linux", feature = "portal"))]
fn publish(context: &egui::Context, current: &AtomicU8, scheme: u8) {
    if current.swap(scheme, Ordering::AcqRel) != scheme {
        context.request_repaint();
    }
}

#[cfg(all(target_os = "linux", feature = "portal"))]
fn color_scheme(value: &zbus::zvariant::Value<'_>) -> Option<u8> {
    let mut value = value;
    for _ in 0..3 {
        match value {
            zbus::zvariant::Value::Value(inner) => value = inner,
            zbus::zvariant::Value::U32(value) => {
                return Some(match value {
                    1 => 1,
                    2 => 2,
                    _ => 0,
                });
            }
            _ => return None,
        }
    }
    None
}

#[cfg(all(target_os = "linux", feature = "portal"))]
async fn watch(
    context: &egui::Context,
    current: &AtomicU8,
    address: Option<String>,
) -> Result<(), String> {
    use futures_lite::StreamExt;
    use zbus::zvariant::OwnedValue;
    let connection = futures_lite::future::or(
        async {
            let builder = match address.as_deref() {
                Some(address) => zbus::connection::Builder::address(address),
                None => zbus::connection::Builder::session(),
            }
            .map_err(|error| error.to_string())?;
            builder
                .method_timeout(Duration::from_secs(2))
                .build()
                .await
                .map_err(|error| error.to_string())
        },
        async {
            async_io::Timer::after(Duration::from_secs(2)).await;
            Err("Desktop appearance connection timed out.".into())
        },
    )
    .await?;
    let proxy = zbus::Proxy::new(
        &connection,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )
    .await
    .map_err(|error| error.to_string())?;
    let mut signals = proxy
        .receive_signal("SettingChanged")
        .await
        .map_err(|error| error.to_string())?;
    if let Ok(value) = proxy
        .call::<_, _, OwnedValue>(
            "ReadOne",
            &("org.gnome.desktop.interface", "enable-animations"),
        )
        .await
        && let zbus::zvariant::Value::Bool(enabled) = &*value
    {
        crate::accessibility::set_reduced(context, !enabled);
    }
    let initial = match proxy
        .call::<_, _, OwnedValue>("ReadOne", &("org.freedesktop.appearance", "color-scheme"))
        .await
    {
        Ok(value) => Ok(value),
        // v1 portals return a nested variant from the older Read method.
        Err(_) => {
            proxy
                .call::<_, _, OwnedValue>("Read", &("org.freedesktop.appearance", "color-scheme"))
                .await
        }
    }
    .map_err(|error| error.to_string())?;
    if let Some(scheme) = color_scheme(&initial) {
        publish(context, current, scheme);
    }
    while let Some(signal) = signals.next().await {
        if let Ok((namespace, key, value)) =
            signal.body().deserialize::<(String, String, OwnedValue)>()
            && namespace == "org.gnome.desktop.interface"
            && key == "enable-animations"
            && let zbus::zvariant::Value::Bool(enabled) = &*value
        {
            crate::accessibility::set_reduced(context, !enabled);
        } else if let Ok((namespace, key, value)) =
            signal.body().deserialize::<(String, String, OwnedValue)>()
            && namespace == "org.freedesktop.appearance"
            && key == "color-scheme"
            && let Some(scheme) = color_scheme(&value)
        {
            publish(context, current, scheme);
        }
    }
    Ok(())
}

#[cfg(not(all(target_os = "linux", feature = "portal")))]
pub struct AppearanceWatcher;
#[cfg(not(all(target_os = "linux", feature = "portal")))]
impl AppearanceWatcher {
    pub fn start(_: &egui::Context, _: Option<String>) -> Result<Self, String> {
        Ok(Self)
    }
    pub fn finished(&self) -> bool {
        false
    }
    pub fn apply(&self, context: &egui::Context) {
        // Winit reads Windows' app theme at startup and forwards ThemeChanged
        // to egui-winit. Follow those events without a second registry watcher.
        if context.options(|options| {
            options.theme_preference != egui::ThemePreference::System
                || options.fallback_theme != egui::Theme::Light
        }) {
            context.options_mut(|options| {
                options.theme_preference = egui::ThemePreference::System;
                options.fallback_theme = egui::Theme::Light;
            });
        }
    }
}

/// A lazy observer for settings embedded in a larger editor. Never change the host's theme.
#[derive(Default)]
pub struct Appearance(
    Option<AppearanceWatcher>,
    #[cfg(feature = "visual-tests")] Option<bool>,
);

impl Appearance {
    #[cfg(feature = "visual-tests")]
    pub fn fixed(dark: bool) -> Self {
        Self(None, Some(dark))
    }
    pub fn dark(&mut self, ctx: &egui::Context) -> bool {
        #[cfg(feature = "visual-tests")]
        if let Some(dark) = self.1 {
            return dark;
        }
        if self.0.is_none() {
            self.0 = AppearanceWatcher::start(ctx, None).ok();
        }
        #[cfg(all(target_os = "linux", feature = "portal"))]
        if let Some(watcher) = &self.0 {
            match watcher.scheme.load(Ordering::Acquire) {
                1 => return true,
                2 => return false,
                _ => {}
            }
        }
        ctx.system_theme() == Some(egui::Theme::Dark)
    }
}
