//! Independent pixel checks for the headless painter used by app snapshots.
use egui::{Color32, ColorImage, Context, RawInput, Rect, TextureOptions, pos2, vec2};
use ovenling_ui::visual::{Image, Renderer};

fn pixel(img: &Image, x: usize, y: usize) -> [u8; 4] {
    let i = 4 * (y * img.width + x);
    img.rgba[i..i + 4].try_into().unwrap()
}

fn input(scale: f32) -> RawInput {
    let mut input = RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(24., 12.))),
        time: Some(0.),
        ..RawInput::default()
    };
    input
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap()
        .native_pixels_per_point = Some(scale);
    input
}

#[test]
fn clipped_translucent_mesh_blends_exactly_once_across_shared_edges() {
    for (scale, width) in [(1., 24), (1.25, 30), (2., 48)] {
        for dark in [false, true] {
            let ctx = Context::default();
            let output = ctx.run_ui(input(scale), |ui| {
                let bounds = ui.max_rect();
                let fill = if dark { Color32::BLACK } else { Color32::WHITE };
                ui.painter().rect_filled(bounds, 0., fill);
                let clip = Rect::from_min_max(pos2(4., 0.), pos2(20., 12.));
                ui.painter().with_clip_rect(clip).rect_filled(
                    bounds,
                    0.,
                    Color32::from_white_alpha(128),
                );
            });
            let img = Renderer::default().render(&ctx, output, [24., 12.]);
            assert_eq!([img.width, img.height], [width, width / 2]);
            for y in 1..img.height - 1 {
                for x in 1..img.width - 1 {
                    let inside = (width / 6..width - width / 6).contains(&x);
                    let c = if !dark {
                        255
                    } else if inside {
                        128
                    } else {
                        0
                    };
                    assert_eq!(pixel(&img, x, y), [c, c, c, 255], "scale {scale} ({x},{y})");
                }
            }
        }
    }
}

#[test]
fn atlas_patches_and_bilinear_sampling_survive_multiple_frames() {
    let ctx = Context::default();
    let mut renderer = Renderer::default();
    let mut texture = ctx.load_texture(
        "atlas",
        ColorImage::filled([2, 1], Color32::RED),
        TextureOptions::LINEAR,
    );
    let mut output = ctx.run_ui(input(1.), |_| {});
    renderer.update(&mut output);
    texture.set_partial(
        [1, 0],
        ColorImage::filled([1, 1], Color32::BLUE),
        TextureOptions::LINEAR,
    );
    let output = ctx.run_ui(input(1.), |ui| {
        ui.painter().image(
            texture.id(),
            Rect::from_min_max(pos2(1., 1.), pos2(21., 11.)),
            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
            Color32::WHITE,
        );
    });
    let img = renderer.render(&ctx, output, [24., 12.]);
    assert_eq!(pixel(&img, 0, 5), [0; 4]);
    assert_eq!(pixel(&img, 3, 5), [255, 0, 0, 255]);
    assert_eq!(pixel(&img, 18, 5), [0, 0, 255, 255]);
    let [r, _, b, _] = pixel(&img, 10, 5);
    assert!(r.abs_diff(140) <= 1 && b.abs_diff(115) <= 1);
}

#[test]
fn png_pixels_are_straight_rgba() {
    let ctx = Context::default();
    let output = ctx.run_ui(input(1.), |ui| {
        ui.painter().rect_filled(
            ui.max_rect(),
            0.,
            Color32::from_rgba_unmultiplied(255, 0, 0, 128),
        );
    });
    let img = Renderer::default().render(&ctx, output, [24., 12.]);
    assert_eq!(pixel(&img, 9, 6), [255, 0, 0, 128]);
}
