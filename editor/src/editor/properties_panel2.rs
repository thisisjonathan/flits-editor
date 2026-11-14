use flits_core::SymbolIndexOrRoot;

use crate::{
    editor::Context,
    edits::{FlitsEditMessage, MovieChange, PlacedSymbolChange},
    message::EditorMessage,
    undo::EditMessage,
};
use panel_type::{BitmapPropertiesAdditionalInfo, PanelType};

mod block;
mod panel_type;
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
