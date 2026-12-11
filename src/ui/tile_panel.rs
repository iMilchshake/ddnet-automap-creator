use egui::{TextureHandle, Ui};

use crate::model::neighbor::{NeighborState, Neighborhood, Offset, offset_label};
use crate::model::pool::{ChanceMode, Pool};
use crate::model::tile::{Chance, RuleCenter, TileMods, TileRule};
use crate::model::transform::{Orientations, Transform};
use crate::tileset::Tileset;

mod header;
mod icons;
mod neighbors;
pub(super) mod orientations;
mod pools;

const CELL_GAP: f32 = 3.0;
const HEADER_SPACING: f32 = 4.0;
const SECTION_SPACING: f32 = 6.0;
const DRAFT_OPACITY: f32 = 0.5;
const FULL_OPACITY: f32 = 1.0;

pub struct TileContext<'a> {
    pub pools: Vec<&'a Pool>,
    pub mode: ChanceMode,
    pub rule_count: usize,
    pub deactivated: bool,
    pub copied: Option<&'a CopiedRule>,
    pub flash: Option<GridFlash>,
}

#[derive(Clone, Copy)]
pub enum FlashKind {
    Copy,
    Paste,
}

#[derive(Clone, Copy)]
pub struct GridFlash {
    pub kind: FlashKind,
    pub remaining: f32,
}

pub struct CopiedRule {
    pub rule: TileRule,
    pub tile: usize,
    pub index: usize,
}

impl CopiedRule {
    fn paste_tooltip(&self) -> String {
        format!(
            "Paste rule {} of tile {} (Ctrl+V)",
            self.index + 1,
            self.tile
        )
    }
}

pub enum TileEdit {
    Apply { index: usize, rule: TileRule },
    Select(usize),
    Add,
    Duplicate(usize),
    Remove(usize),
    Copy(usize),
    Paste(usize),
}

pub struct TilePanel {
    tile: usize,
    index: usize,
    neighborhood: Neighborhood,
    center: RuleCenter,
    mods: TileMods,
    custom: Option<Orientations>,
    drawn: Transform,
    /// A plain percentage while editing; only a valid one becomes a `Chance`.
    chance_percent: f32,
    has_rule: bool,
    error: Option<String>,
    picking: Option<Offset>,
    resizing: bool,
}

impl TilePanel {
    pub fn new(tile: usize, index: usize, rule: TileRule, has_rule: bool) -> Self {
        Self {
            tile,
            index,
            neighborhood: rule.neighborhood,
            center: rule.center,
            mods: rule.mods,
            custom: rule.custom,
            drawn: rule.drawn,
            chance_percent: rule.chance.percent(),
            has_rule,
            error: None,
            picking: None,
            resizing: false,
        }
    }

    pub fn keep_resizing_of(&mut self, previous: &Self) {
        if (self.tile, self.index) == (previous.tile, previous.index) {
            self.resizing = previous.resizing;
        }
    }

    pub fn tile(&self) -> usize {
        self.tile
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn is_picking(&self) -> bool {
        self.picking.is_some()
    }

    pub fn picking_label(&self) -> Option<String> {
        self.picking.map(offset_label)
    }

    pub fn picked(&self) -> Option<usize> {
        self.neighborhood.state(self.picking?).tile()
    }

    pub fn stop_picking(&mut self) {
        self.picking = None;
    }

    pub fn pick(&mut self, tile: usize) -> Option<TileEdit> {
        let offset = self.picking.take()?;
        self.neighborhood.set_state(offset, NeighborState::Is(tile));
        self.has_rule = true;

        self.apply()
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        tileset: &Tileset,
        texture: &TextureHandle,
        context: &TileContext,
    ) -> Option<TileEdit> {
        let header_edit = self.show_header_row(ui, context);
        ui.add_space(HEADER_SPACING);

        if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.stop_picking();
        }

        let opacity = if self.has_rule {
            FULL_OPACITY
        } else {
            DRAFT_OPACITY
        };
        let edit = ui
            .scope(|ui| {
                ui.multiply_opacity(opacity);
                let changed = self.show_neighborhood(ui, tileset, texture, context);
                ui.add_space(SECTION_SPACING);
                let edit = self.show_options(ui, tileset, texture, changed);

                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }

                self.show_pools(ui, tileset, texture, context);
                edit
            })
            .inner;

        header_edit.or(edit).or(self.key_edit(ui, context))
    }

    fn key_edit(&mut self, ui: &Ui, context: &TileContext) -> Option<TileEdit> {
        let ctx = ui.ctx();
        if ctx.egui_wants_keyboard_input()
            || ctx.memory(|memory| memory.top_modal_layer().is_some())
        {
            return None;
        }

        let copy = ui.input(|input| {
            let copy_event = input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Copy));
            copy_event || input.modifiers.command_only() && input.key_pressed(egui::Key::C)
        });
        let paste = paste_shortcut(ctx);
        let delete =
            ui.input(|input| input.modifiers.command_only() && input.key_pressed(egui::Key::D));
        if delete && self.has_rule {
            self.error = None;
            return Some(TileEdit::Remove(self.index));
        }
        match (copy && self.has_rule, paste && context.copied.is_some()) {
            (true, _) => Some(TileEdit::Copy(self.index)),
            (_, true) => Some(TileEdit::Paste(self.index)),
            _ => None,
        }
    }

    fn apply_if_changed(&mut self, changed: bool) -> Option<TileEdit> {
        if !changed {
            return None;
        }

        self.has_rule = true;
        self.apply()
    }

    fn rule(&self, chance: Chance) -> TileRule {
        TileRule {
            neighborhood: self.neighborhood.clone(),
            center: self.center,
            mods: self.mods,
            custom: self.custom,
            drawn: self.drawn,
            chance,
        }
    }

    fn turn(&mut self, turn: fn(TileRule, Transform) -> TileRule, by: Transform) {
        let turned = turn(self.rule(Chance::FULL), by);
        self.neighborhood = turned.neighborhood;
        self.drawn = turned.drawn;
        self.picking = None;
    }

    fn apply(&mut self) -> Option<TileEdit> {
        match Chance::new(self.chance_percent) {
            Ok(chance) => {
                self.error = None;
                Some(TileEdit::Apply {
                    index: self.index,
                    rule: self.rule(chance),
                })
            }
            Err(error) => {
                self.error = Some(error.to_string());
                None
            }
        }
    }
}

fn paste_shortcut(ctx: &egui::Context) -> bool {
    let pasted_on_press_id = egui::Id::new("paste_shortcut_pasted_on_press");
    let pasted_on_press = ctx
        .data(|data| data.get_temp::<bool>(pasted_on_press_id))
        .unwrap_or(false);
    let (pressed, released, command) = ctx.input(|input| {
        let paste_event = input
            .events
            .iter()
            .any(|event| matches!(event, egui::Event::Paste(_)));
        let command = input.modifiers.command_only();
        let pressed = paste_event || command && input.key_pressed(egui::Key::V);
        (pressed, input.key_released(egui::Key::V), command)
    });

    let paste_on_release = released && command && !pasted_on_press && !pressed;
    let waiting_for_release = (pressed || pasted_on_press) && !released;
    ctx.data_mut(|data| data.insert_temp(pasted_on_press_id, waiting_for_release));
    pressed || paste_on_release
}
