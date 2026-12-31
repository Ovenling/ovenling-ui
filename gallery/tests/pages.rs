use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, ViewportId};
use ovenling_gallery::{Gallery, PAGES, configure};
use ovenling_ui::visual::Renderer;

fn frame(
    ctx: &Context,
    app: &mut Gallery,
    size: [f32; 2],
    scale: f32,
    time: f64,
    events: Vec<Event>,
) -> egui::FullOutput {
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size.into())),
        time: Some(time),
        events,
        ..Default::default()
    };
    input
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .native_pixels_per_point = Some(scale);
    ctx.run_ui(input, |ui| app.ui(ui))
}

#[test]
fn gallery_pages() {
    for dark in [true, false] {
        for (page, name) in PAGES.iter().enumerate() {
            for (size, scale, state) in [
                ([1030., 770.], 1., "default"),
                ([740., 700.], 1.25, "compact"),
            ] {
                let ctx = Context::default();
                configure(&ctx);
                let mut app = Gallery::default();
                app.dark = dark;
                app.page = page;
                app.reduced = true;
                let mut renderer = Renderer::default();
                for time in [0., 0.25, 0.5] {
                    let mut output = frame(&ctx, &mut app, size, scale, time, vec![]);
                    renderer.update(&mut output);
                }
                let output = frame(&ctx, &mut app, size, scale, 0.75, vec![]);
                let image = renderer.render(&ctx, output, size);
                let theme = if dark { "dark" } else { "light" };
                image.assert_golden(format!(
                    "{}/tests/goldens/{}-{theme}-{state}.png",
                    env!("CARGO_MANIFEST_DIR"),
                    name.to_ascii_lowercase()
                ));
            }
        }
    }
}
#[test]
fn keyboard_navigation() {
    let ctx = Context::default();
    configure(&ctx);
    ctx.enable_accesskit();
    let mut app = Gallery::default();
    let mut run = |events| {
        let mut out = frame(&ctx, &mut app, [1030., 770.], 1., 0., events);
        out.textures_delta.clear();
        out.platform_output.accesskit_update.unwrap()
    };
    let tree = run(vec![]);
    for label in [
        "About",
        "Search settings (Ctrl+F)",
        "Show previews",
        "Square size",
        "Increase Square size",
        "Undo (Ctrl+Z)",
    ] {
        assert!(
            tree.nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label)),
            "Missing {label}"
        );
    }
    let press = |key, modifiers| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    run(vec![press(Key::PageDown, Modifiers::CTRL)]);
    run(vec![press(Key::F, Modifiers::CTRL)]);
    run(vec![Event::Text("feedback".into())]);
    run(vec![press(Key::Enter, Modifiers::NONE)]);
    assert_eq!(app.page, 3);
}

#[test]
fn control_states() {
    for dark in [true, false] {
        let ctx = Context::default();
        configure(&ctx);
        let mut app = Gallery::default();
        app.dark = dark;
        app.reduced = true;
        let size = [1030., 770.];
        let mut renderer = Renderer::default();
        let mut tick = 0;
        let mut step = |events: Vec<Event>, state: Option<&str>| {
            tick += 1;
            let mut out = frame(&ctx, &mut app, size, 1., tick as f64 * 0.25, events);
            if let Some(state) = state {
                let theme = if dark { "dark" } else { "light" };
                renderer.render(&ctx, out, size).assert_golden(format!(
                    "{}/tests/goldens/state-{theme}-{state}.png",
                    env!("CARGO_MANIFEST_DIR")
                ));
            } else {
                renderer.update(&mut out);
            }
        };
        for _ in 0..3 {
            step(vec![], None);
        }
        let pos = Pos2::new(964., 744.);
        let click = |pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        step(vec![Event::PointerMoved(pos)], Some("hover"));
        step(vec![click(true)], Some("pressed"));
        step(vec![click(false)], None);
        step(
            vec![
                Event::PointerGone,
                Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                },
            ],
            None,
        );
        step(vec![], Some("focus"));
        assert!(ctx.memory(|m| m.focused().is_some()));
    }
}
