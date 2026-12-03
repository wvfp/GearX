//! Hierarchy Panel — tree view of all ECS entities.
//!
//! Displays every entity in the World as a collapsible tree.
//! Clicking an entity selects it (stored in `EditorModule::selected_entity`).

use bevy_ecs::world::World;

/// Renders the Hierarchy panel using the given egui context.
pub struct HierarchyPanel;

impl HierarchyPanel {
    /// Draw the hierarchy window.
    ///
    /// `selected` is the currently selected entity; the function returns the
    /// newly selected entity (or `None` if nothing was clicked).
    pub fn show(
        ctx: &egui::Context,
        world: &mut World,
        selected: Option<bevy_ecs::entity::Entity>,
    ) -> Option<bevy_ecs::entity::Entity> {
        let mut new_selection = selected;

        egui::Window::new("Hierarchy")
            .default_pos([10.0, 50.0])
            .default_size([250.0, 400.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    new_selection = Self::draw_entity_tree(world, ui, selected);
                });
            });

        new_selection
    }

    fn draw_entity_tree(
        world: &mut World,
        ui: &mut egui::Ui,
        selected: Option<bevy_ecs::entity::Entity>,
    ) -> Option<bevy_ecs::entity::Entity> {
        let mut new_selection = selected;

        // Iterate all entities in the world.
        let mut query = world.query::<bevy_ecs::entity::Entity>();
        for entity in query.iter(world) {
            let is_selected = selected == Some(entity);
            let name = Self::entity_name(entity);

            let response = ui.selectable_label(is_selected, &name);
            if response.clicked() {
                new_selection = Some(entity);
            }
        }

        new_selection
    }

    /// Try to get a human-readable name for an entity.
    fn entity_name(entity: bevy_ecs::entity::Entity) -> String {
        // For now we just use the entity index.
        format!("Entity {}", entity.index())
    }
}