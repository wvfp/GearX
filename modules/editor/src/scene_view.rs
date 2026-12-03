//! Scene View Panel — viewport controls for the editor.
//!
//! MVP: displays a toolbar with mode-switch buttons (Edit / Play / Pause)
//! and basic viewport info.  Future versions will add camera controls,
//! gizmos, and a rendered preview.

use gearx_kernel::event::EngineMode;

/// Renders the Scene View toolbar using the given egui context.
pub struct SceneViewPanel;

impl SceneViewPanel {
    /// Draw the scene-view toolbar and return the requested mode change (if any).
    pub fn show(
        ctx: &egui::Context,
        current_mode: EngineMode,
    ) -> Option<EngineMode> {
        let mut requested_mode = None;

        egui::TopBottomPanel::top("scene_view_toolbar")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Scene View");
                    ui.separator();

                    let edit_active = current_mode == EngineMode::Edit;
                    let play_active = current_mode == EngineMode::Play;
                    let pause_active = current_mode == EngineMode::Pause;

                    if ui.selectable_label(edit_active, "Edit").clicked() {
                        requested_mode = Some(EngineMode::Edit);
                    }
                    if ui.selectable_label(play_active, "Play").clicked() {
                        requested_mode = Some(EngineMode::Play);
                    }
                    if ui.selectable_label(pause_active, "Pause").clicked() {
                        requested_mode = Some(EngineMode::Pause);
                    }

                    ui.separator();
                    ui.label(format!("Mode: {:?}", current_mode));
                });
            });

        requested_mode
    }
}