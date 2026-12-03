//! GearX Editor Module — Minimal Viable Editor
//!
//! Provides three core panels when the engine is in `EngineMode::Edit`:
//! - **Hierarchy** — tree view of all ECS entities
//! - **Inspector** — component properties of the selected entity
//! - **Scene View** — viewport controls (placeholder for now)
//!
//! The editor is a standard `Module` registered via linkme so it is
//! auto-discovered by the kernel.

use anyhow::Result;
use gearx_kernel::event::EngineMode;
use gearx_kernel::module::Module;
use gearx_kernel::Kernel;
use linkme::distributed_slice;

mod hierarchy;
mod inspector;
mod scene_view;

pub use hierarchy::HierarchyPanel;
pub use inspector::InspectorPanel;
pub use scene_view::SceneViewPanel;

/// Editor state shared across panels.
pub struct EditorModule {
    /// Currently selected entity (if any).
    selected_entity: Option<bevy_ecs::entity::Entity>,
    /// Whether the editor UI should be drawn this frame.
    visible: bool,
}

impl EditorModule {
    pub fn new() -> Self {
        Self {
            selected_entity: None,
            visible: true,
        }
    }
}

impl Default for EditorModule {
    fn default() -> Self {
        Self::new()
    }
}

impl Module for EditorModule {
    fn name(&self) -> &'static str {
        "editor"
    }

    fn init(&mut self, _kernel: &mut Kernel) -> Result<()> {
        tracing::info!("EditorModule: initialized");
        Ok(())
    }

    fn update(&mut self, kernel: &mut Kernel, _dt: f32) -> Result<()> {
        // Only show editor UI in Edit mode.
        if kernel.mode() != EngineMode::Edit {
            return Ok(());
        }

        if !self.visible {
            return Ok(());
        }

        // We need the egui Context to draw panels.
        // The UiModule stores its egui::Context as a local field, so we
        // cannot access it directly.  Instead the editor panels are
        // rendered inside UiModule::update via a callback mechanism.
        // For the MVP we keep panel logic here and expose helpers that
        // UiModule (or a future integration layer) can call.
        Ok(())
    }

    fn shutdown(&mut self, _kernel: &mut Kernel) -> Result<()> {
        tracing::info!("EditorModule: shutting down");
        Ok(())
    }
}

// ── linkme registration ───────────────────────────────────────────────────

#[distributed_slice(gearx_kernel::module::MODULES)]
pub static REGISTER_EDITOR: fn() -> Box<dyn Module> = || -> Box<dyn Module> {
    Box::new(EditorModule::new())
};

// ═══════════════════════════════════════════════════════════════════════════
// Tests
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_module_name_is_editor() {
        let editor = EditorModule::new();
        assert_eq!(editor.name(), "editor");
    }

    #[test]
    fn editor_module_default_has_no_selection() {
        let editor = EditorModule::default();
        assert!(editor.selected_entity.is_none());
        assert!(editor.visible);
    }
}