use crate::{
    editor::Context,
    edits::{MovieChange, PlacedSymbolChange},
    undo::EditMessage,
};
use panel_type::{BitmapPropertiesAdditionalInfo, PanelType};

mod block;
mod panel_type;
mod property;

#[derive(Default)]
pub struct PropertiesPanel2 {}
impl PropertiesPanel2 {
    pub fn do_ui(&mut self, ui: &mut egui::Ui, ctx: &Context, draw_debug_info: bool) {
        match ctx.selection.placed_symbols.len() {
            0 => match ctx.selection.properties_symbol_index {
                None => ctx.movie.properties.do_ui(
                    ui,
                    ctx,
                    |model| EditMessage::Change(MovieChange::MovieProperties(model)),
                    (),
                    draw_debug_info,
                ),
                Some(properties_symbol_index) => {
                    match &ctx.movie.symbols[properties_symbol_index] {
                        flits_core::Symbol::Bitmap(bitmap) => bitmap.properties.do_ui(
                            ui,
                            ctx,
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
                            draw_debug_info,
                        ),
                        flits_core::Symbol::MovieClip(movie_clip) => movie_clip.properties.do_ui(
                            ui,
                            ctx,
                            |model| {
                                EditMessage::Change(MovieChange::MovieClipProperties(
                                    properties_symbol_index,
                                    model,
                                ))
                            },
                            (),
                            draw_debug_info,
                        ),
                        flits_core::Symbol::Font(flits_font) => flits_font.do_ui(
                            ui,
                            ctx,
                            |model| {
                                EditMessage::Change(MovieChange::FontProperties(
                                    properties_symbol_index,
                                    model,
                                ))
                            },
                            (),
                            draw_debug_info,
                        ),
                    }
                }
            },
            1 => ctx
                .movie
                .get_placed_symbols(ctx.selection.properties_symbol_index)
                [ctx.selection.placed_symbols[0]]
                .do_ui(
                    ui,
                    ctx,
                    |model| {
                        EditMessage::Change(MovieChange::PlacedSymbols(vec![PlacedSymbolChange {
                            editing_symbol_index: ctx.selection.properties_symbol_index,
                            placed_symbol_index: ctx.selection.placed_symbols[0],
                            placed_symbol: model,
                        }]))
                    },
                    (),
                    draw_debug_info,
                ),
            _ => {
                ui.label("Multiple items selected");
                return;
            }
        }
    }
}
