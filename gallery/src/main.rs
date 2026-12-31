use ovenling_gallery::{Gallery, configure};
struct Window(Gallery);
impl eframe::App for Window {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.0.ui(ui);
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1030., 770.])
            .with_min_inner_size([690., 430.])
            .with_app_id("ing.ovenl.gallery"),
        ..Default::default()
    };
    eframe::run_native(
        "Ovenling UI",
        options,
        Box::new(|cc| {
            configure(&cc.egui_ctx);
            Ok(Box::new(Window(Gallery::default())))
        }),
    )
}
