//! Inspector Panel — component properties of the selected entity.
//!
//! Displays all components attached to the currently selected entity
//! as read-only fields (MVP).  Future versions will allow in-place editing.

use bevy_ecs::world::World;

/// Renders the Inspector panel using the given egui context.
pub struct InspectorPanel;

impl InspectorPanel {
    /// Draw the inspector window for the given entity.
    pub fn show(
        ctx: &egui::Context,
        world: &World,
        entity: Option<bevy_ecs::entity::Entity>,
    ) {
        egui::Window::new("Inspector")
            .default_pos([1020.0, 50.0])
            .default_size([250.0, 400.0])
            .show(ctx, |ui| {
                match entity {
                    Some(e) => {
                        ui.label(format!("Entity {}", e.index()));
                        ui.separator();
                        Self::draw_components(world, ui, e);
                    }
                    None => {
                        ui.label("No entity selected.");
                        ui.label("Select an entity in the Hierarchy panel.");
                    }
                }
            });
    }

    fn draw_components(
        world: &World,
        ui: &mut egui::Ui,
        entity: bevy_ecs::entity::Entity,
    ) {
        // Use bevy_ecs reflection to list component types.
        // For the MVP we manually check for known components.

        // Check for Transform component (from scene module).
        if let Some(transform) = world.get::<gearx_kernel::scene::Transform>(entity) {
            ui.collapsing("Transform", |ui| {
                ui.label(format!("Position: {:?}", transform.position));
                ui.label(format!("Rotation: {:?}", transform.rotation));
                ui.label(format!("Scale:  {:?}", transform.scale));
            });
        }

        // Check for Name component.
        if let Some(name) = world.get::<gearx_kernel::scene::Name>(entity) {
            ui.collapsing("Name", |ui| {
                ui.label(&name.0);
            });
        }

        // Fallback: show a message if no known components found.
        // In a full implementation we would iterate all components via reflection.
    }
}