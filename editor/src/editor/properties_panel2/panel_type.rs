use flits_core::{
    BitmapProperties, FlitsFont, MovieClipProperties, MovieProperties, PlaceSymbol,
    SymbolIndexOrRoot,
};

use super::block::Block;
use super::property::{
    property, property_option, NumericPropertySettings, Property, StringPropertySettings,
};
use crate::edits::FlitsEditMessage;
use crate::{editor::Context, edits::MovieAction, message::EditorMessage, undo::EditMessage};

pub(super) trait PanelType<I>: Sized + Clone {
    fn name(&self) -> String;
    fn property_blocks(&self, additional_info: I) -> Vec<Block<Self>>;
    fn has_context_menu(&self) -> bool {
        false
    }
    fn context_menu(&self, _symbol_index: SymbolIndexOrRoot, _ui: &mut egui::Ui, _ctx: &Context) {}

    /// Displays the panel.
    /// `edit_message` and `additional_info` are needed because they depend on the index of the model,
    /// which the model itself doesn't contain.
    fn do_ui(
        &self,
        ui: &mut egui::Ui,
        ctx: &Context,
        edit_message: impl FnOnce(Self) -> FlitsEditMessage,
        additional_info: I,
        draw_debug_info: bool,
    ) {
        let symbol_index = ctx.selection.properties_symbol_index;

        ui.horizontal(|ui| {
            ui.heading(&self.name());
            if self.has_context_menu() {
                ui.with_layout(
                    egui::Layout::default().with_cross_align(egui::Align::RIGHT),
                    |ui| {
                        egui::menu::menu_button(ui, "...", |ui| {
                            self.context_menu(symbol_index, ui, ctx);
                        });
                    },
                );
            }
        });

        let blocks = self.property_blocks(additional_info);
        let panel_name = self.name();

        let mut model_clone = self.clone();
        let mut commit_needed = false;
        let mut propery_changed = false;

        for (block_index, block) in blocks.iter().enumerate() {
            let (needs_change, needs_commit) = block.do_ui(
                ui,
                &mut model_clone,
                block_index,
                &panel_name,
                draw_debug_info,
            );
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

pub(super) struct BitmapPropertiesAdditionalInfo {
    pub error: Option<String>,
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
