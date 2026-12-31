use super::{Item, Tray};
use futures_lite::{StreamExt, future};
use std::{collections::HashMap, os::unix::net::UnixStream, sync::Arc};
use zbus::{
    Proxy,
    zvariant::{ObjectPath, OwnedValue, Value},
};

type Props = HashMap<String, Value<'static>>;
type Layout = (i32, Props, Vec<Value<'static>>);
struct Menu(Arc<Item>);
struct Icon(Arc<Item>);
impl Menu {
    fn props(&self, id: i32) -> Props {
        if id == 0 {
            return HashMap::from([("children-display".into(), Value::from("submenu"))]);
        }
        let Some(label) = self
            .0
            .labels()
            .into_iter()
            .nth(id.saturating_sub(1) as usize)
        else {
            return Props::new();
        };
        if label.is_empty() {
            HashMap::from([("type".into(), Value::from("separator"))])
        } else {
            HashMap::from([("label".into(), Value::from(label))])
        }
    }
}
#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }
    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }
    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }
    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        vec![]
    }
    fn get_layout(&self, parent: i32, depth: i32, _names: Vec<String>) -> (u32, Layout) {
        let children = if parent == 0 && depth != 0 {
            (1..=6)
                .map(|i| Value::from((i, self.props(i), Vec::<Value>::new())))
                .collect()
        } else {
            vec![]
        };
        (1, (parent, self.props(parent), children))
    }
    fn get_group_properties(&self, ids: Vec<i32>, _names: Vec<String>) -> Vec<(i32, Props)> {
        let ids = if ids.is_empty() {
            (0..=6).collect()
        } else {
            ids
        };
        ids.into_iter()
            .filter(|i| (0..=6).contains(i))
            .map(|i| (i, self.props(i)))
            .collect()
    }
    fn about_to_show(&self, _id: i32) -> bool {
        false
    }
    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (vec![], vec![])
    }
    fn event(&self, id: i32, event: &str, _data: OwnedValue, _time: u32) {
        if event == "clicked" {
            self.0.dispatch(id);
        }
    }
    fn event_group(&self, events: Vec<(i32, String, OwnedValue, u32)>) -> Vec<i32> {
        for (id, event, data, time) in events {
            self.event(id, &event, data, time);
        }
        vec![]
    }
}

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Icon {
    #[zbus(property)]
    fn id(&self) -> &str {
        self.0.id
    }
    #[zbus(property)]
    fn title(&self) -> &str {
        self.0.title
    }
    #[zbus(property)]
    fn category(&self) -> &str {
        "ApplicationStatus"
    }
    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }
    #[zbus(property)]
    fn icon_name(&self) -> &str {
        self.0.id
    }
    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> {
        let mut decoder = png::Decoder::new(std::io::Cursor::new(self.0.png));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let Ok(mut reader) = decoder.read_info() else {
            return vec![];
        };
        let mut bytes = vec![0; reader.output_buffer_size().unwrap_or(0)];
        let Ok(info) = reader.next_frame(&mut bytes) else {
            return vec![];
        };
        bytes.truncate(info.buffer_size());
        match info.color_type {
            png::ColorType::Rgba => {
                for p in bytes.chunks_exact_mut(4) {
                    p.rotate_right(1);
                }
            }
            png::ColorType::Rgb => {
                bytes = bytes
                    .chunks_exact(3)
                    .flat_map(|p| [255, p[0], p[1], p[2]])
                    .collect()
            }
            _ => return vec![],
        }
        vec![(info.width as i32, info.height as i32, bytes)]
    }
    #[zbus(property)]
    fn menu(&self) -> ObjectPath<'static> {
        ObjectPath::from_static_str_unchecked("/Menu")
    }
    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }
    fn activate(&self, _x: i32, _y: i32) {
        self.0.dispatch(1);
    }
    fn secondary_activate(&self, _x: i32, _y: i32) {
        self.0.dispatch(3);
    }
    fn context_menu(&self, _x: i32, _y: i32) {
        self.0.dispatch(3);
    }
}
async fn run(item: Item) -> zbus::Result<()> {
    const WATCHER: &str = "org.kde.StatusNotifierWatcher";
    let item = Arc::new(item);
    let bus = zbus::connection::Builder::session()?
        .serve_at("/StatusNotifierItem", Icon(item.clone()))?
        .serve_at("/Menu", Menu(item))?
        .build()
        .await?;
    let dbus = Proxy::new(
        &bus,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .await?;
    let mut changes = dbus
        .receive_signal_with_args("NameOwnerChanged", &[(0, WATCHER)])
        .await?;
    loop {
        let _ = bus
            .call_method(
                Some(WATCHER),
                "/StatusNotifierWatcher",
                Some(WATCHER),
                "RegisterStatusNotifierItem",
                &("/StatusNotifierItem",),
            )
            .await;
        loop {
            let Some(message) = changes.next().await else {
                return Ok(());
            };
            if let Ok((_, _, owner)) = message.body().deserialize::<(String, String, String)>()
                && !owner.is_empty()
            {
                break;
            }
        }
    }
}
pub(super) fn start(item: Item) -> Option<UnixStream> {
    let (stop, reader) = UnixStream::pair().ok()?;
    let cancel = async_io::Async::new(reader).ok()?;
    std::thread::Builder::new()
        .name("tray".into())
        .spawn(move || {
            let _ = future::block_on(future::or(run(item), async {
                let _ = cancel.readable().await;
                Ok(())
            }));
        })
        .ok()?;
    Some(stop)
}
impl Drop for Tray {
    fn drop(&mut self) {
        self.stop.take();
    }
}
