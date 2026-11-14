pub(super) fn grid_layout<T>(
    ui: &mut egui::Ui,
    context: &mut T,
    iterator: impl ExactSizeIterator<Item = impl FnOnce(&mut egui::Ui, &mut T)>,
    index: usize,
    heading: &str,
) {
    egui::Grid::new(format!(
        "{}_properties_horizontal_grid_layout_{}",
        heading, index
    ))
    .min_col_width(10.0)
    .show(ui, |ui| {
        let length = iterator.len();
        for (index, callback) in iterator.enumerate() {
            (callback)(ui, context);
            if index == length / 2 {
                ui.end_row();
            }
        }
    });
}

/// A grid but vertical to let labels line up nicer
pub(super) fn vertical_grid_layout<T>(
    ui: &mut egui::Ui,
    context: &mut T,
    iterator: impl ExactSizeIterator<Item = impl FnOnce(&mut egui::Ui, &mut T)>,
    index: usize,
    panel_type: &str,
) {
    let mut iterator = iterator.peekable();
    egui::Grid::new(format!(
        "{}_properties_vertical_grid_layout_{}",
        panel_type, index
    ))
    .show(ui, |ui| {
        let mut column_index = 0;
        loop {
            egui::Grid::new(format!(
                "{}_properties_vertical_grid_layout_{}_inner_{}",
                panel_type, index, column_index
            ))
            .min_col_width(10.0)
            .show(ui, |ui| {
                for _ in 0..2 {
                    if let Some(callback) = iterator.next() {
                        (callback)(ui, context);
                        ui.end_row();
                    }
                }
            });
            column_index += 1;
            if iterator.peek().is_none() {
                break;
            }
        }
    });
}

pub(super) fn horizontal_layout<T>(
    ui: &mut egui::Ui,
    context: &mut T,
    iterator: impl ExactSizeIterator<Item = impl FnOnce(&mut egui::Ui, &mut T)>,
) {
    ui.horizontal(|ui| {
        for callback in iterator {
            (callback)(ui, context);
            ui.add_space(5.0);
        }
    });
}
