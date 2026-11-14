use flits_core::{
    BitmapProperties, FlitsFont, MovieClipProperties, MovieProperties, PlaceSymbol,
    SymbolIndexOrRoot,
};

use crate::{
    editor::Context,
    edits::{FlitsEditMessage, MovieAction, MovieChange, PlacedSymbolChange},
    message::EditorMessage,
    undo::EditMessage,
};
use layout::{grid_layout, horizontal_layout, vertical_grid_layout};
use property::{
    property, property_option, NumericPropertySettings, Property, PropertyTrait,
    StringPropertySettings,
};

mod layout;
mod property;

#[derive(Default)]
pub struct PropertiesPanel2 {}
impl PropertiesPanel2 {
    pub fn do_ui(&mut self, ui: &mut egui::Ui, ctx: &Context) {
        match ctx.selection.placed_symbols.len() {
            0 => match ctx.selection.properties_symbol_index {
                None => self.show_panel(
                    ui,
                    ctx,
                    ctx.movie.properties.clone(),
                    ctx.selection.properties_symbol_index,
                    |model| EditMessage::Change(MovieChange::MovieProperties(model)),
                    (),
                ),
                Some(properties_symbol_index) => {
                    match &ctx.movie.symbols[properties_symbol_index] {
                        flits_core::Symbol::Bitmap(bitmap) => self.show_panel(
                            ui,
                            ctx,
                            bitmap.properties.clone(),
                            ctx.selection.properties_symbol_index,
                            |model| {
                                EditMessage::Change(MovieChange::BitmapProperties(
                                    properties_symbol_index,
                                    model,
                                ))
                            },
                            BitmapPropertiesAdditionalInfo {
                                error: match &bitmap.cache {
                                    flits_core::BitmapCacheStatus::Invalid(error) => {
                                        Some(error.clone())
                                    }
                                    _ => None,
                                },
                            },
                        ),
                        flits_core::Symbol::MovieClip(movie_clip) => self.show_panel(
                            ui,
                            ctx,
                            movie_clip.properties.clone(),
                            ctx.selection.properties_symbol_index,
                            |model| {
                                EditMessage::Change(MovieChange::MovieClipProperties(
                                    properties_symbol_index,
                                    model,
                                ))
                            },
                            (),
                        ),
                        flits_core::Symbol::Font(flits_font) => self.show_panel(
                            ui,
                            ctx,
                            flits_font.clone(),
                            ctx.selection.properties_symbol_index,
                            |model| {
                                EditMessage::Change(MovieChange::FontProperties(
                                    properties_symbol_index,
                                    model,
                                ))
                            },
                            (),
                        ),
                    }
                }
            },
            1 => self.show_panel(
                ui,
                ctx,
                ctx.movie
                    .get_placed_symbols(ctx.selection.properties_symbol_index)
                    [ctx.selection.placed_symbols[0]]
                    .clone(),
                None,
                |model| {
                    EditMessage::Change(MovieChange::PlacedSymbols(vec![PlacedSymbolChange {
                        editing_symbol_index: ctx.selection.properties_symbol_index,
                        placed_symbol_index: ctx.selection.placed_symbols[0],
                        placed_symbol: model,
                    }]))
                },
                (),
            ),
            _ => {
                ui.label("Multiple items selected");
                return;
            }
        }
    }
    fn show_panel<T: PanelType<I>, I>(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &Context,
        model: T,
        symbol_index: SymbolIndexOrRoot,
        edit_message: impl FnOnce(T) -> FlitsEditMessage,
        additional_info: I,
    ) {
        ui.horizontal(|ui| {
            ui.heading(&model.name());
            if model.has_context_menu() {
                ui.with_layout(
                    egui::Layout::default().with_cross_align(egui::Align::RIGHT),
                    |ui| {
                        egui::menu::menu_button(ui, "...", |ui| {
                            model.context_menu(symbol_index, ui, ctx);
                        });
                    },
                );
            }
        });

        let blocks = model.property_blocks(additional_info);
        let panel_name = model.name();

        let mut model_clone = model;
        let mut commit_needed = false;
        let mut propery_changed = false;

        for (block_index, block) in blocks.iter().enumerate() {
            let (needs_change, needs_commit) =
                block.do_ui(ui, &mut model_clone, block_index, &panel_name);
            if needs_change {
                propery_changed = true;
            }
            if needs_commit {
                commit_needed = true;
            }
        }

        if propery_changed {
            // only send change message when the properties actually changed
            ctx.message_bus
                .publish(EditorMessage::NewEdit((edit_message)(model_clone)));
        }
        if commit_needed {
            ctx.message_bus
                .publish(EditorMessage::NewEdit(EditMessage::Commit));
        }
    }
}

type PropertyBox<T> = Box<dyn PropertyTrait<T>>;
enum GridDirectorion {
    Horizontal,
    Vertical,
}
struct Block<T: ?Sized> {
    properties: Vec<PropertyBox<T>>,
    heading: Option<String>,
    grid_direction: GridDirectorion,
    // the condition needs to be evaluated when showing the ui because
    // it might change depending on an earlier property.
    condition: Option<fn(model: &T) -> bool>,
    error: Option<String>,
}
impl<T> Block<T> {
    fn new(properties: Vec<PropertyBox<T>>) -> Self {
        Self {
            properties,
            heading: None,
            grid_direction: GridDirectorion::Horizontal,
            condition: None,
            error: None,
        }
    }
    fn do_ui(
        &self,
        ui: &mut egui::Ui,
        model: &mut T,
        index: usize,
        // to let egui differentiate different panels
        panel_heading: &str,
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
                let (needs_change, needs_commit) = property.do_ui(ui, &mut context.model_clone);
                if needs_change {
                    context.propery_changed = true;
                }
                if needs_commit {
                    context.commit_needed = true;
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
            horizontal_layout(ui, &mut context, iterator);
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
    fn with_heading(mut self, heading: String) -> Self {
        self.heading = Some(heading);
        self
    }
    fn with_vertial_direction(mut self) -> Self {
        self.grid_direction = GridDirectorion::Vertical;
        self
    }
    fn with_condition(mut self, condition: fn(model: &T) -> bool) -> Self {
        self.condition = Some(condition);
        self
    }
    fn with_error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }
}

trait PanelType<I> {
    fn name(&self) -> String;
    fn property_blocks(&self, additional_info: I) -> Vec<Block<Self>>;
    fn has_context_menu(&self) -> bool {
        false
    }
    fn context_menu(&self, _symbol_index: SymbolIndexOrRoot, _ui: &mut egui::Ui, _ctx: &Context) {}
}
fn symbol_context_menu(symbol_index: SymbolIndexOrRoot, ui: &mut egui::Ui, ctx: &Context) {
    let Some(symbol_index) = symbol_index else {
        panic!("Context menu doesn't work for root");
    };
    if ui.button("Delete").clicked() {
        ctx.message_bus
            .publish(EditorMessage::NewEdit(EditMessage::Action(
                MovieAction::remove_movieclip(ctx.movie, symbol_index),
            )));
        ui.close_menu();
    }
}

impl PanelType<()> for MovieProperties {
    fn name(&self) -> String {
        "Movie properties".into()
    }

    fn property_blocks(&self, _additional_info: ()) -> Vec<Block<Self>> {
        vec![Block::new(vec![
            property!("Width", model, model.width),
            property!("Height", model, model.height),
            property!("Framerate", model, model.frame_rate),
            // if i remember correctly, the spec specifies this as rgb. the alpha is ignored (TODO: check)
            property!("Background color", model, model.background_color),
            property!("Preloader", model, model.preloader),
        ])
        .with_vertial_direction()]
    }
}

struct BitmapPropertiesAdditionalInfo {
    error: Option<String>,
}
impl PanelType<BitmapPropertiesAdditionalInfo> for BitmapProperties {
    fn name(&self) -> String {
        "Bitmap properties".into()
    }

    fn property_blocks(&self, additional_info: BitmapPropertiesAdditionalInfo) -> Vec<Block<Self>> {
        vec![
            Block::new(vec![
                property!("Name", model, model.name),
                property!("Path", model, model.path).with_invalid(additional_info.error.is_some()),
            ])
            .with_error(additional_info.error),
            Block::new(vec![property!("Animated", model, model.animation)]),
            Block::new(vec![
                // TODO: slower drag speed?
                property_option!(
                    "Frames",
                    model,
                    model.animation,
                    inner_model,
                    inner_model.frame_count
                )
                .with_settings(NumericPropertySettings { minimum: Some(1) }),
                property_option!(
                    "Frames delay after each frame",
                    model,
                    model.animation,
                    inner_model,
                    inner_model.frame_delay
                ),
            ])
            .with_condition(|model| model.animation.is_some()),
            // separate block because the label is long and lining the other items up to that looks bad
            Block::new(vec![property_option!(
                "On last frame call (e.g. 'stop' or 'removeMovieClip')",
                model,
                model.animation,
                inner_model,
                inner_model.end_action
            )])
            .with_condition(|model| model.animation.is_some()),
        ]
    }

    fn has_context_menu(&self) -> bool {
        true
    }
    fn context_menu(&self, symbol_index: SymbolIndexOrRoot, ui: &mut egui::Ui, ctx: &Context) {
        symbol_context_menu(symbol_index, ui, ctx);
    }
}

impl PanelType<()> for MovieClipProperties {
    fn name(&self) -> String {
        "MovieClip properties".into()
    }

    fn property_blocks(&self, _additional_info: ()) -> Vec<Block<Self>> {
        vec![Block::new(vec![
            property!("Name", model, model.name),
            property!("Class", model, model.class_name),
        ])]
    }

    fn has_context_menu(&self) -> bool {
        true
    }
    fn context_menu(&self, symbol_index: SymbolIndexOrRoot, ui: &mut egui::Ui, ctx: &Context) {
        symbol_context_menu(symbol_index, ui, ctx);
    }
}

impl PanelType<()> for FlitsFont {
    fn name(&self) -> String {
        "Font properties".into()
    }

    fn property_blocks(&self, _additional_info: ()) -> Vec<Block<Self>> {
        vec![Block::new(vec![
            property!("Path", model, model.path),
            // TODO: unchecking this doesn't seem to work for some fonts?
            property!("ASCII characters", model, model.characters.ascii),
            property!(
                "Additional characters",
                model,
                model.characters.additional_characters
            ),
        ])]
    }

    fn has_context_menu(&self) -> bool {
        true
    }
    fn context_menu(&self, symbol_index: SymbolIndexOrRoot, ui: &mut egui::Ui, ctx: &Context) {
        symbol_context_menu(symbol_index, ui, ctx);
    }
}

impl PanelType<()> for PlaceSymbol {
    fn name(&self) -> String {
        "Placed symbol properties".into()
    }

    fn property_blocks(&self, _additional_info: ()) -> Vec<Block<Self>> {
        let mut blocks: Vec<Block<Self>> = vec![Block::new(vec![
            property!("x", model, model.transform.x),
            property!("y", model, model.transform.y),
            property!("X scale", model, model.transform.x_scale),
            property!("Y scale", model, model.transform.y_scale),
            property!("Instance name", model, model.instance_name),
        ])
        .with_vertial_direction()];
        if self.text.is_some() {
            blocks.push(
                Block::new(vec![
                    property_option!("Width", model, model.text, inner_model, inner_model.width),
                    property_option!("Height", model, model.text, inner_model, inner_model.height),
                    property_option!("Size", model, model.text, inner_model, inner_model.size),
                    property_option!("Color", model, model.text, inner_model, inner_model.color),
                    property_option!("Align", model, model.text, inner_model, inner_model.align),
                ])
                .with_vertial_direction()
                .with_heading("Text properties".into()),
            );
            blocks.push(Block::new(vec![
                // TODO: text field that are editable but not selectable are jank, maybe don't allow that combination?
                property_option!("Editable", model, model.text, im, im.editable),
                property_option!("Selectable", model, model.text, im, im.selectable),
                property_option!("Password", model, model.text, im, im.is_password),
                property_option!("HTML", model, model.text, im, im.is_html),
                property_option!("Multiline", model, model.text, im, im.is_multiline),
                property_option!("Word wrap", model, model.text, im, im.word_wrap),
            ]));
            blocks.push(Block::new(vec![property_option!(
                "Text",
                model,
                model.text,
                inner_model,
                inner_model.text
            )
            .with_settings(StringPropertySettings {
                multiline: self.text.as_ref().unwrap().is_multiline,
            })]));
        }

        blocks
    }

    fn has_context_menu(&self) -> bool {
        true
    }
    fn context_menu(&self, symbol_index: SymbolIndexOrRoot, ui: &mut egui::Ui, ctx: &Context) {
        if ui.button("Delete").clicked() {
            ctx.message_bus
                .publish(EditorMessage::NewEdit(EditMessage::Action(
                    MovieAction::remove_placed_symbol(
                        ctx.movie,
                        symbol_index,
                        ctx.selection.placed_symbols[0],
                    ),
                )));
            ui.close_menu();
        }
    }
}
