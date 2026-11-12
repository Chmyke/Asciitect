//! ROLE: the edits of a layer's stack of live effects (R5b): adding, removing, moving and turning
//! off an effect, its settings and their keys, and Apply, which writes the first effect into the
//! cells. Each is one undo step, or one with the rest of a run of field changes; a locked layer
//! refuses them all.
//! INVARIANTS: Every edit is a `TimelineEdit::Motion` of the layer, through `edit_motion_at`, so
//! that frame edits shift the keys, `LayerProperties` cannot undo it, and an edit that changes
//! nothing records nothing. A stack never holds more than `MAX_EFFECTS` effects. A setting keeps
//! its kind and bounds (`LiveEffect::set`). Apply leaves the look of every frame as it was, cell
//! for cell: it takes only the first effect of a stack, turned on, and on a group only when
//! nothing inside has an effect on, which would come before it.

use super::Session;
use crate::effects::{Effect, ParamValue, Settings, prepare, shown};
use crate::history::Spot;
use crate::{
    Ease, Grid, Key, LiveEffect, MAX_EFFECTS, Motion, Op, Property, Refused, Run, TimelineEdit,
};

/// A track of a layer in the timeline: a property of its pose, or a setting of one of its live
/// effects, by their places in the stack and in the declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackId {
    Pose(Property),
    Param { effect: usize, param: usize },
}

impl Session {
    /// Why Add effect is refused on the current layer: it is locked (or in a locked group), or
    /// its stack is full.
    pub fn add_effect_refusal(&self) -> Option<Refused> {
        let layer = self.doc.layers().get(self.layer)?;
        if self.doc.locked_in(self.layer) {
            Some(Refused::LayerLocked)
        } else if layer.motion.effects.len() >= MAX_EFFECTS {
            Some(Refused::EffectLimit)
        } else {
            None
        }
    }

    /// Adds `effect` at its defaults at the bottom of the current layer's stack: it applies last.
    pub fn add_effect(&mut self, effect: Effect) -> Result<(), Refused> {
        if self.add_effect_refusal() == Some(Refused::EffectLimit) {
            self.refuse(Refused::EffectLimit);
            return Err(Refused::EffectLimit);
        }
        let index = self
            .doc
            .layers()
            .get(self.layer)
            .map_or(0, |layer| layer.motion.effects.len());
        self.edit_stack(index, |effects| effects.push(LiveEffect::new(effect)))
    }

    /// Removes effect `index` of the current layer's stack.
    pub fn remove_effect(&mut self, index: usize) -> Result<(), Refused> {
        self.edit_stack(index, |effects| {
            if index < effects.len() {
                effects.remove(index);
            }
        })
    }

    /// Moves effect `index` of the current layer's stack to place `to`, held to the stack.
    pub fn move_effect(&mut self, index: usize, to: usize) -> Result<(), Refused> {
        self.edit_stack(to, |effects| {
            if index < effects.len() {
                let to = to.min(effects.len() - 1);
                let moved = effects.remove(index);
                effects.insert(to, moved);
            }
        })
    }

    /// Turns effect `index` of the current layer's stack on or off.
    pub fn set_effect_on(&mut self, index: usize, on: bool) -> Result<(), Refused> {
        self.edit_stack(index, |effects| {
            if let Some(live) = effects.get_mut(index) {
                live.on = on;
            }
        })
    }

    /// Sets setting `param` of effect `index` of the current layer: its constant or, while it is
    /// animated, its key at the current frame. The value is brought within the setting; one of
    /// the wrong kind changes nothing.
    pub fn set_effect_param(
        &mut self,
        index: usize,
        param: usize,
        value: ParamValue,
    ) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        self.edit_param(layer, frame, index, param, |live| {
            let at = live.is_animated(param).then_some(frame);
            live.set(param, at, value);
        })
    }

    /// Animates setting `param` of effect `index` of the current layer, with a key at the current
    /// frame holding the value it shows; or freezes it at the value it shows there, its keys
    /// gone.
    pub fn set_effect_param_animated(
        &mut self,
        index: usize,
        param: usize,
        animated: bool,
    ) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        self.edit_param(layer, frame, index, param, |live| {
            if live.is_animated(param) == animated {
                return;
            }
            if animated {
                let shown = live.value_at(param, frame);
                live.set(param, Some(frame), shown);
            } else {
                live.freeze(param, frame);
            }
        })
    }

    /// Sets the key of setting `param` of effect `index` at the current frame of the current
    /// layer to the value and curve of `key`, wherever it was copied from: the value brought
    /// within the setting, the curve held for anything but a number. A key of another kind
    /// changes nothing.
    pub fn paste_effect_key(
        &mut self,
        index: usize,
        param: usize,
        key: Key<ParamValue>,
    ) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        self.edit_param(layer, frame, index, param, |live| {
            live.put_key(param, Key { frame, ..key });
        })
    }

    /// Removes the key at `frame` of setting `param` of effect `index` on `layer`; the last key
    /// leaves its value as the setting's constant.
    pub fn delete_effect_key(
        &mut self,
        layer: usize,
        index: usize,
        param: usize,
        frame: usize,
    ) -> Result<(), Refused> {
        self.edit_param(layer, frame, index, param, |live| {
            if let Some(track) = live.params.get_mut(param) {
                track.remove_key(frame);
            }
        })
    }

    /// Moves the key at `from` of setting `param` of effect `index` on `layer` toward frame `to`:
    /// it stops next to the key it would reach, and on the last frame.
    pub fn move_effect_key(
        &mut self,
        layer: usize,
        index: usize,
        param: usize,
        from: usize,
        to: usize,
    ) -> Result<(), Refused> {
        let last = self.doc.frames().len() - 1;
        self.edit_param(layer, from, index, param, |live| {
            if let Some(track) = live.params.get_mut(param) {
                track.move_key(from, to.min(last));
            }
        })
    }

    /// Sets the curve of the key at `frame` of setting `param` of effect `index` on `layer`.
    /// Only a number has curves: on any other setting, nothing changes.
    pub fn set_effect_ease(
        &mut self,
        layer: usize,
        index: usize,
        param: usize,
        frame: usize,
        ease: Ease,
    ) -> Result<(), Refused> {
        self.edit_param(layer, frame, index, param, |live| {
            let number = live
                .effect
                .decl()
                .params
                .get(param)
                .is_some_and(|param| !param.is_held());
            if let (true, Some(track)) = (number, live.params.get_mut(param)) {
                track.set_ease(frame, ease);
            }
        })
    }

    /// Why Apply is refused for effect `index` of the current layer, in this order: fonts are
    /// being tried (the screen shows a font the cells would not be written with); the layer is
    /// locked (for a group, a layer it holds is); the effect is off; it is not the first of the
    /// stack; for a group, a layer or a group inside has an effect on. `None` also when there is
    /// no such effect: Apply then does nothing.
    pub fn apply_effect_refusal(&self, index: usize) -> Option<Refused> {
        let layer = self.layer;
        let live = self.doc.layers().get(layer)?.motion.effects.get(index)?;
        if self.font_trial() {
            return Some(Refused::ApplyFontTrial);
        }
        let inside = self.doc.subtree(layer);
        if inside.clone().any(|l| self.doc.locked_in(l)) {
            return Some(Refused::ApplyLayerLocked);
        }
        if !live.on {
            return Some(Refused::ApplyEffectOff);
        }
        if index != 0 {
            return Some(Refused::ApplyEffectNotFirst);
        }
        let on_inside = inside
            .filter(|&l| l != layer)
            .any(|l| self.doc.layers()[l].motion.effects.iter().any(|e| e.on));
        on_inside.then_some(Refused::ApplyGroupHasEffects)
    }

    /// Writes effect `index` of the current layer into the cells, then takes it off the stack,
    /// as one undo step: into the layer's drawings, or for a group into those of every layer it
    /// holds, each frame with the settings of that frame. A block of frames whose settings change
    /// is cut where they change; a drawing the effect leaves as it is, is not written. Refused,
    /// writing nothing, for the reasons of `apply_effect_refusal`.
    pub fn apply_effect(&mut self, index: usize) -> Result<(), Refused> {
        if let Some(refusal) = self.apply_effect_refusal(index) {
            self.refuse(refusal);
            return Err(refusal);
        }
        // What is half done ends first, as before any edit: pasted cells are set down.
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_motion_edit();
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.end_text();
        self.commit_floating();
        if let Some(refusal) = self.apply_effect_refusal(index) {
            self.refuse(refusal);
            return Err(refusal);
        }
        let (layer, frame) = (self.layer, self.frame);
        let Some(live) = self.doc.layers()[layer].motion.effects.get(index).cloned() else {
            return Ok(());
        };
        let targets: Vec<usize> = self
            .doc
            .subtree(layer)
            .filter(|&l| self.doc.layers()[l].group.is_none())
            .collect();
        let ops: Vec<Op> = targets
            .into_iter()
            .flat_map(|target| self.applied_runs(target, &live))
            .map(Op::Timeline)
            .collect();
        let mut motion = (*self.doc.layers()[layer].motion).clone();
        motion.effects.remove(index);
        let home = Spot::Effect {
            layer,
            frame,
            effect: index,
        };
        self.one_step(|session| {
            session.history.set_home(home);
            for op in ops {
                session.record(op);
            }
            session.record(Op::Timeline(TimelineEdit::Motion {
                layer,
                value: Box::new(motion),
            }));
        });
        Ok(())
    }

    /// The edits that write `live` into the blocks of `layer`: for each block it changes, the
    /// block's frames gathered into runs of the same drawing once written. A motion effect gives
    /// each frame the grid the stack shows there, all of the layer's frames read as they are now.
    fn applied_runs(&self, layer: usize, live: &LiveEffect) -> Vec<TimelineEdit> {
        // The font the screen reads the effects with; no trial is open (`apply_effect_refusal`).
        let (palette, font) = (&self.doc.palette, &self.doc.font);
        let written = |grid: &Grid, settings: &Settings| -> Grid {
            let mut prepared = prepare(live.effect, settings, palette, font);
            if prepared.is_identity() {
                return grid.clone();
            }
            let cells = grid.cells().iter().map(|&cell| prepared.apply(cell));
            Grid::from_cells(grid.cols(), grid.rows(), cells.collect())
        };
        let moving = live.effect.moves();
        let mut edits = Vec::new();
        let mut frame = 0;
        while let (Some(block), Some(grid)) =
            (self.doc.block(layer, frame), self.doc.cel(layer, frame))
        {
            frame = block.end() + 1;
            let mut runs: Vec<Run> = Vec::new();
            let mut last: Option<Settings> = None;
            for f in block.start..=block.end() {
                if moving {
                    // The grid the stack shows at `f`, over the drawings as they are before
                    // Apply; a new run only where it differs from the frame before.
                    let cel_at = |at: usize| self.doc.cel(layer, at);
                    let made =
                        shown(&[live], f, &cel_at, palette, font).unwrap_or_else(|| grid.clone());
                    match runs.last_mut() {
                        Some(run) if run.grid == made => run.len += 1,
                        _ => runs.push(Run { len: 1, grid: made }),
                    }
                    continue;
                }
                let settings = live.settings_at(f);
                match runs.last_mut() {
                    Some(run) if last.as_ref() == Some(&settings) => run.len += 1,
                    _ => {
                        let made = written(grid, &settings);
                        match runs.last_mut() {
                            // Other settings, the same drawing once written: one block still.
                            Some(run) if run.grid == made => run.len += 1,
                            _ => runs.push(Run { len: 1, grid: made }),
                        }
                        last = Some(settings);
                    }
                }
            }
            if runs.len() == 1 && runs[0].grid == *grid {
                continue;
            }
            edits.push(TimelineEdit::Runs {
                layer,
                start: block.start,
                runs,
            });
        }
        edits
    }

    /// The layer and the effect an undo or redo of a stack edit just went back to, for the
    /// Effects section to show; `None` once taken.
    pub fn take_effect_to_show(&mut self) -> Option<(usize, usize)> {
        self.effect_to_show.take()
    }

    /// Records what `edit` makes of the current layer's stack, undoing back to effect `effect`
    /// at the current frame.
    fn edit_stack(
        &mut self,
        effect: usize,
        edit: impl FnOnce(&mut Vec<LiveEffect>),
    ) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        let home = Spot::Effect {
            layer,
            frame,
            effect,
        };
        self.edit_motion_at(layer, home, |motion: &mut Motion| {
            edit(&mut motion.effects);
        })
    }

    /// Records what `edit` makes of effect `index` of `layer`, undoing back to the track of its
    /// setting `param` at `frame`. An effect that does not exist records nothing.
    fn edit_param(
        &mut self,
        layer: usize,
        frame: usize,
        index: usize,
        param: usize,
        edit: impl FnOnce(&mut LiveEffect),
    ) -> Result<(), Refused> {
        let home = Spot::Key {
            layer,
            frame,
            track: TrackId::Param {
                effect: index,
                param,
            },
        };
        self.edit_motion_at(layer, home, |motion| {
            if let Some(live) = motion.effects.get_mut(index) {
                edit(live);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorId, Document, Font, GlyphId, Session};

    fn session(frames: usize) -> Session {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        let mut session = Session::new(Document::new(6, 4, font).unwrap());
        for _ in 1..frames {
            session.insert_frame(false).unwrap();
        }
        session.set_frame(0);
        session
    }

    /// Applies `edit`, undoes it, redoes it: the drawing after the edit, before it, after it.
    fn round_trip(session: &mut Session, edit: impl FnOnce(&mut Session)) {
        let before = session.doc().clone();
        edit(session);
        let after = session.doc().clone();
        assert_ne!(after, before, "the edit changed nothing");
        session.undo();
        assert_eq!(*session.doc(), before);
        session.redo();
        assert_eq!(*session.doc(), after);
    }

    fn stack(s: &Session, layer: usize) -> &[LiveEffect] {
        &s.doc().layers()[layer].motion.effects
    }

    fn key(frame: usize, value: ParamValue, ease: Ease) -> Key<ParamValue> {
        Key { frame, value, ease }
    }

    #[test]
    fn each_effect_edit_is_one_step() {
        let mut s = session(4);
        round_trip(&mut s, |s| s.add_effect(Effect::Hue).unwrap());
        round_trip(&mut s, |s| s.add_effect(Effect::ReplaceColor).unwrap());
        round_trip(&mut s, |s| s.move_effect(1, 0).unwrap());
        assert_eq!(stack(&s, 0)[0].effect, Effect::ReplaceColor);
        round_trip(&mut s, |s| s.move_effect(0, 1).unwrap());
        round_trip(&mut s, |s| s.set_effect_on(0, false).unwrap());
        round_trip(&mut s, |s| {
            s.set_effect_param(0, 0, ParamValue::Number(40)).unwrap()
        });
        round_trip(&mut s, |s| s.set_effect_param_animated(0, 0, true).unwrap());
        s.set_frame(3);
        round_trip(&mut s, |s| {
            s.set_effect_param(0, 0, ParamValue::Number(-40)).unwrap()
        });
        round_trip(&mut s, |s| {
            s.paste_effect_key(0, 1, key(0, ParamValue::Number(20), Ease::Hold))
                .unwrap()
        });
        round_trip(&mut s, |s| s.move_effect_key(0, 0, 0, 3, 2).unwrap());
        round_trip(&mut s, |s| {
            s.set_effect_ease(0, 0, 0, 0, Ease::EASE_IN).unwrap()
        });
        round_trip(&mut s, |s| s.delete_effect_key(0, 0, 0, 2).unwrap());
        s.set_frame(1);
        round_trip(&mut s, |s| {
            s.set_effect_param_animated(0, 0, false).unwrap()
        });
        round_trip(&mut s, |s| s.remove_effect(1).unwrap());
        assert_eq!(stack(&s, 0).len(), 1);
        s.doc().validate().unwrap();
    }

    #[test]
    fn a_drag_run_is_one_step() {
        let mut s = session(1);
        s.add_effect(Effect::Levels).unwrap();
        let before = s.doc().clone();
        s.begin_motion_edit();
        for black in [10, 20, 30] {
            s.set_effect_param(0, 0, ParamValue::Number(black)).unwrap();
        }
        s.finish_motion_edit();
        assert_eq!(stack(&s, 0)[0].value_at(0, 0), ParamValue::Number(30));
        s.undo();
        assert_eq!(*s.doc(), before);
    }

    #[test]
    fn the_ninth_effect_is_refused() {
        let mut s = session(1);
        for _ in 0..MAX_EFFECTS {
            s.add_effect(Effect::Hue).unwrap();
        }
        assert_eq!(s.add_effect_refusal(), Some(Refused::EffectLimit));
        let before = s.doc().clone();
        let state = s.state_id();
        assert_eq!(s.add_effect(Effect::Levels), Err(Refused::EffectLimit));
        assert_eq!(s.refused(), Some(Refused::EffectLimit));
        assert_eq!(*s.doc(), before);
        assert_eq!(s.state_id(), state);
    }

    #[test]
    fn a_locked_layer_refuses_every_effect_edit() {
        for in_group in [false, true] {
            let mut s = session(3);
            s.add_effect(Effect::Hue).unwrap();
            s.set_effect_param_animated(0, 0, true).unwrap();
            let locked = if in_group {
                s.group_layer().unwrap();
                s.set_layer(0);
                1
            } else {
                0
            };
            let mut layer = s.doc().layers()[locked].clone();
            layer.locked = true;
            s.update_layer_at(locked, layer);
            assert_eq!(s.add_effect_refusal(), Some(Refused::LayerLocked));
            let before = s.doc().clone();
            let refused = Err(Refused::LayerLocked);
            let number = ParamValue::Number(5);
            assert_eq!(s.add_effect(Effect::Levels), refused);
            assert_eq!(s.remove_effect(0), refused);
            assert_eq!(s.move_effect(0, 0), refused);
            assert_eq!(s.set_effect_on(0, false), refused);
            assert_eq!(s.set_effect_param(0, 0, number), refused);
            assert_eq!(s.set_effect_param_animated(0, 0, false), refused);
            assert_eq!(
                s.paste_effect_key(0, 0, key(0, number, Ease::LINEAR)),
                refused
            );
            assert_eq!(s.delete_effect_key(0, 0, 0, 0), refused);
            assert_eq!(s.move_effect_key(0, 0, 0, 0, 2), refused);
            assert_eq!(s.set_effect_ease(0, 0, 0, 0, Ease::Hold), refused);
            assert_eq!(*s.doc(), before, "in a group: {in_group}");
        }
    }

    #[test]
    fn a_value_out_of_bounds_is_brought_within() {
        let mut s = session(1);
        s.add_effect(Effect::Hue).unwrap();
        s.set_effect_param(0, 1, ParamValue::Number(900)).unwrap();
        assert_eq!(stack(&s, 0)[0].value_at(1, 0), ParamValue::Number(100));
        s.set_effect_param(0, 3, ParamValue::Choice(7)).unwrap();
        // A choice past the options: the default, both channels.
        assert_eq!(stack(&s, 0)[0].value_at(3, 0), ParamValue::Choice(2));
    }

    #[test]
    fn pasting_a_key_of_another_kind_is_refused() {
        let mut s = session(2);
        s.add_effect(Effect::Hue).unwrap();
        s.add_effect(Effect::ReplaceColor).unwrap();
        let state = s.state_id();
        let before = s.doc().clone();
        let colour = key(0, ParamValue::Color(ColorId(3)), Ease::Hold);
        s.paste_effect_key(0, 0, colour).unwrap();
        s.paste_effect_key(1, 2, key(0, ParamValue::Number(4), Ease::LINEAR))
            .unwrap();
        assert_eq!(*s.doc(), before);
        assert_eq!(s.state_id(), state, "nothing recorded");
        // A choice of 2 on a choice of three options stays; past them, the default.
        s.paste_effect_key(1, 2, key(0, ParamValue::Choice(1), Ease::LINEAR))
            .unwrap();
        let held = stack(&s, 0)[1].params[2].keys[0];
        assert_eq!((held.value, held.ease), (ParamValue::Choice(1), Ease::Hold));
        s.paste_effect_key(1, 2, key(0, ParamValue::Choice(5), Ease::LINEAR))
            .unwrap();
        assert_eq!(
            stack(&s, 0)[1].params[2].keys[0].value,
            ParamValue::Choice(2)
        );
    }

    #[test]
    fn undo_of_an_effect_key_shows_its_track() {
        let mut s = session(5);
        s.insert_layer().unwrap();
        s.set_layer(0);
        s.add_effect(Effect::Hue).unwrap();
        s.set_frame(3);
        s.set_effect_param_animated(0, 2, true).unwrap();
        s.set_layer(1);
        s.set_frame(0);
        s.undo();
        assert_eq!((s.layer(), s.frame()), (0, 3));
        assert_eq!(
            s.take_track_to_show(),
            Some((
                0,
                TrackId::Param {
                    effect: 0,
                    param: 2
                }
            ))
        );
        // Undoing the addition shows the stack.
        s.set_frame(1);
        s.undo();
        assert_eq!(s.take_effect_to_show(), Some((0, 0)));
        assert_eq!(s.frame(), 0);
    }

    #[test]
    fn grouping_restacking_and_deleting_keep_the_stack() {
        let mut s = session(2);
        s.insert_layer().unwrap();
        s.add_effect(Effect::ReplaceGlyph).unwrap();
        let effects = stack(&s, 1).to_vec();
        s.group_layer().unwrap();
        let layers = s.doc().layers();
        assert!(
            layers
                .iter()
                .filter(|layer| layer.group.is_some())
                .all(|group| group.motion.effects.is_empty())
        );
        assert!(
            s.doc()
                .layers()
                .iter()
                .any(|layer| layer.motion.effects == effects)
        );
        s.undo();
        assert_eq!(stack(&s, 1), effects);
        s.set_layer(1);
        s.step_layer(false).unwrap();
        assert_eq!(stack(&s, 0), effects);
        s.set_layer(0);
        s.delete_layer();
        assert!(s.doc().layers().iter().all(|l| l.motion.effects.is_empty()));
        s.undo();
        assert_eq!(stack(&s, 0), effects);
    }

    #[test]
    fn layer_properties_cannot_undo_an_effect_edit() {
        let mut s = session(1);
        let stale = s.doc().layers()[0].clone();
        s.add_effect(Effect::Levels).unwrap();
        let mut renamed = stale;
        renamed.name = "Renamed".into();
        s.update_layer(renamed);
        assert_eq!(s.doc().layers()[0].name, "Renamed");
        assert_eq!(stack(&s, 0).len(), 1, "the stack stays");
    }

    #[test]
    fn a_paste_floating_shows_through_the_layer_effects_placed_once() {
        let mut s = session(1);
        s.doc
            .font
            .insert(GlyphId(36), Some('$'), vec![false])
            .unwrap();
        s.add_effect(Effect::ReplaceGlyph).unwrap();
        s.set_effect_param(0, 0, ParamValue::Glyph(Some(GlyphId(35))))
            .unwrap();
        s.set_effect_param(0, 1, ParamValue::Glyph(Some(GlyphId(36))))
            .unwrap();
        let font = s.doc().font.clone();
        s.clipboard = Some(crate::session::Clip {
            w: 1,
            h: 1,
            cells: vec![crate::Cell {
                ink: Some(crate::Ink {
                    glyph: GlyphId(35),
                    fg: ColorId(0),
                }),
                bg: None,
            }],
            font,
            shape: crate::Region::rect(0, 0, 1, 1).unwrap(),
        });
        s.paste(2, 1);
        let glyph = |s: &Session| {
            s.selection_preview_at(2, 1)
                .and_then(|c| c.ink)
                .map(|i| i.glyph)
        };
        assert_eq!(glyph(&s), Some(GlyphId(36)), "all layers shown");
        // The canvas reads every cell of the piece: the layers are placed once for all.
        for solo in [false, true] {
            if solo {
                s.toggle_solo(0);
                assert_eq!(s.solo(), Some(0));
                assert!(s.has_floating_selection());
            }
            let before = crate::effects::chain_builds();
            let preview = s.selection_preview().unwrap();
            let shown: Vec<_> = (0..4)
                .flat_map(|y| (0..6).map(move |x| (x, y)))
                .filter_map(|(x, y)| preview.at(x, y))
                .collect();
            assert_eq!(crate::effects::chain_builds() - before, 1, "{solo}");
            assert_eq!(shown.len(), 1, "{solo}");
            assert_eq!(
                shown[0].ink.map(|ink| ink.glyph),
                Some(GlyphId(36)),
                "{solo}"
            );
        }
        assert_eq!(glyph(&s), Some(GlyphId(36)), "the layer in solo");
    }
}
