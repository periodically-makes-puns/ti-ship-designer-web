use crate::app::View;

pub struct ScrollElseCentered<'a> {
    pub items: Vec<Box<&'a dyn crate::ShipModule>>,
    pub forced_height: f32
}

impl<'a> egui::Widget for &mut ScrollElseCentered<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let hspace = ui.style().spacing.item_spacing.x;
        let total_width = self.items.iter().fold(hspace, |acc, elem| {
            acc + elem.attributes().approximate_size(ui.ctx()).x + hspace
        });
        if total_width < ui.available_width() {
            ui.add_sized([ui.available_width(), self.forced_height], |ui: &mut egui::Ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space((ui.available_width() - total_width) / 2f32);
                    self.items.iter().for_each(|it| {
                        it.attributes().ui(ui)
                    })
                }).response
            })
        } else {
            let scroll_source = egui::containers::scroll_area::ScrollSource {
                scroll_bar: true,
                drag: false,
                mouse_wheel: true,
            };
            egui::ScrollArea::vertical().max_height(self.forced_height).auto_shrink(false)
                .scroll_source(scroll_source).show(ui, |ui| {
                ui.with_layout(
                    egui::Layout::left_to_right(egui::Align::TOP).with_main_wrap(true),
                    |ui| {
                        self.items.iter().for_each(|it| {
                            it.attributes().ui(ui)
                        })
                    }
                )
            }).inner.response
        }
    }
}