use bevy_ecs::world::World;
use gearx_kernel::event::EngineMode;
use gearx_editor::{HierarchyPanel, InspectorPanel, SceneViewPanel};

/// Mutable editor state passed between frames.
pub struct EditorState {
    pub selected_entity: Option<bevy_ecs::entity::Entity>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self { selected_entity: None }
    }
}

/// Draw all UI panels.
///
/// Returns the requested engine mode change (if the user clicked a mode button).
pub fn debug_panels(
    ctx: &egui::Context,
    world: &mut World,
    fps: f32,
    frame_count: u64,
    mode: EngineMode,
    profiler_report: &str,
    editor_state: &mut EditorState,
) -> Option<EngineMode> {
    let mut requested_mode = None;

    // FPS overlay — always visible.
    egui::Window::new("FPS")
        .default_pos([10.0, 10.0])
        .resizable(false)
        .title_bar(false)
        .show(ctx, |ui| {
            ui.label(format!("{:.0} FPS | Frame {}", fps, frame_count));
        });

    // Editor panels — only in Edit mode.
    if mode == EngineMode::Edit {
        // Scene View toolbar (top) with mode switcher.
        if let Some(new_mode) = SceneViewPanel::show(ctx, mode) {
            requested_mode = Some(new_mode);
        }

        // Hierarchy (left side).
        editor_state.selected_entity = HierarchyPanel::show(
            ctx,
            world,
            editor_state.selected_entity,
        );

        // Inspector (right side).
        InspectorPanel::show(ctx, world, editor_state.selected_entity);

        // Legacy debug panel (bottom-left, can be removed later).
        egui::Window::new("Debug")
            .default_pos([10.0, 500.0])
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.label(format!("Mode: {:?}", mode));
                ui.separator();
                ui.label("Profiler:");
                ui.label(profiler_report);
            });
    }

    // In Play/Pause mode we still show a minimal toolbar to switch back.
    if mode != EngineMode::Edit {
        if let Some(new_mode) = SceneViewPanel::show(ctx, mode) {
            requested_mode = Some(new_mode);
        }
    }

    requested_mode
}