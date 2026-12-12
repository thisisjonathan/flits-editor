use layout::{grid_layout, horizontal_layout, vertical_grid_layout};

use super::property::PropertyTrait;

mod layout;

type PropertyBox<T> = Box<dyn PropertyTrait<T>>;
enum GridDirectorion {
    Horizontal,
    Vertical,
}
pub(super) struct Block<T: ?Sized> {
    properties: Vec<PropertyBox<T>>,
    heading: Option<String>,
    grid_direction: GridDirectorion,
    // the condition needs to be evaluated when showing the ui because
    // it might change depending on an earlier property.
    condition: Option<fn(model: &T) -> bool>,
    error: Option<String>,
}
impl<T> Block<T> {
    pub fn new(properties: Vec<PropertyBox<T>>) -> Self {
        Self {
            properties,
            heading: None,
            grid_direction: GridDirectorion::Horizontal,
            condition: None,
            error: None,
        }
    }
    pub fn do_ui(
        &self,
        ui: &mut egui::Ui,
        model: &mut T,
        index: usize,
        // to let egui differentiate different panels
        panel_heading: &str,
        draw_width_debug_lines: bool,
    ) -> (bool, bool) {
        if let Some(condition) = self.condition {
            if !condition(model) {
                return (false, false);
            }
        }

        if let Some(heading) = &self.heading {
            ui.heading(heading);
        }

        struct PropertyContext<T> {
            model_clone: T,
            commit_needed: bool,
            propery_changed: bool,
        }
        let mut context = PropertyContext {
            model_clone: model,
            commit_needed: false,
            propery_changed: false,
        };
        let iterator = self.properties.iter().map(|property| {
            |ui: &mut egui::Ui, context: &mut PropertyContext<&mut T>| {
                let cursor_before = ui.cursor();

                let (needs_change, needs_commit) = property.do_ui(ui, &mut context.model_clone);
                if needs_change {
                    context.propery_changed = true;
                }
                if needs_commit {
                    context.commit_needed = true;
                }

                if draw_width_debug_lines {
                    property.draw_width_debug_lines(ui, cursor_before.min);
                }
            }
        });

        // TODO: more accurate width estimate
        let padding = 10.0;
        let properties_width = self
            .properties
            .iter()
            .fold(0.0, |acc, p| acc + p.width() + padding);
        if ui.available_width() > properties_width {
            // estimate based on trail and error
            let panel_heading_width = panel_heading.len() as f32 * 9.0;
            // if there's enough space next to the heading of the panel
            // heading width is multiplied by 2 because the properties are centered
            if index == 0 && ui.available_width() > properties_width + panel_heading_width * 2.0 {
                // center the content between the heading and the context menu button
                let position = egui::pos2(
                    // center
                    ui.cursor().min.x + ui.available_width() / 2.0 - properties_width / 2.0,
                    // move up
                    ui.cursor().min.y - ui.text_style_height(&egui::TextStyle::Heading),
                );
                egui::Area::new(egui::Id::new("block_centered_layout"))
                    .fixed_pos(position)
                    .show(ui.ctx(), |ui| {
                        horizontal_layout(ui, &mut context, iterator);
                    });
            } else {
                horizontal_layout(ui, &mut context, iterator);
            }
        } else {
            // TODO: change amount of rows based on available width
            match self.grid_direction {
                GridDirectorion::Horizontal => {
                    grid_layout(ui, &mut context, iterator, index, &panel_heading)
                }
                GridDirectorion::Vertical => {
                    vertical_grid_layout(ui, &mut context, iterator, index, &panel_heading)
                }
            }
        }

        if let Some(error) = &self.error {
            ui.colored_label(ui.style().visuals.error_fg_color, error);
        }

        (context.propery_changed, context.commit_needed)
    }
    pub fn with_heading(mut self, heading: String) -> Self {
        self.heading = Some(heading);
        self
    }
    pub fn with_vertial_direction(mut self) -> Self {
        self.grid_direction = GridDirectorion::Vertical;
        self
    }
    pub fn with_condition(mut self, condition: fn(model: &T) -> bool) -> Self {
        self.condition = Some(condition);
        self
    }
    pub fn with_error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }
}
