// GearX asset management module.
//
// Provides texture and mesh caching, GPU upload helpers, and built-in
// primitive factories.  Registered via linkme so the kernel discovers it
// automatically.

use anyhow::Result;
use gearx_kernel::module::Module;
use gearx_kernel::Kernel;
use linkme::distributed_slice;

pub mod cache;
pub mod mesh;
pub mod texture;

use cache::AssetCache;
pub use mesh::{LoadedMesh, MeshLoader, Vertex};
pub use texture::{LoadedTexture, TextureLoader};

/// The asset module maintains texture and mesh caches in CPU memory.
///
/// # Initialisation
///
/// The binary should inject a [`TextureLoader`] after construction via
/// [`set_texture_loader()`](AssetModule::set_texture_loader) to enable
/// GPU-backed texture loading.
pub struct AssetModule {
    pub textures: AssetCache<LoadedTexture>,
    pub meshes: AssetCache<LoadedMesh>,
    texture_loader: Option<TextureLoader>,
}

impl AssetModule {
    /// Create a new asset module with empty caches.
    pub fn new() -> Self {
        Self {
            textures: AssetCache::new(),
            meshes: AssetCache::new(),
            texture_loader: None,
        }
    }

    /// Provide a texture loader so the module can load textures from disk.
    pub fn set_texture_loader(&mut self, loader: TextureLoader) {
        self.texture_loader = Some(loader);
    }

    /// Load a texture from file, cache it, and return a handle.
    ///
    /// Requires that [`set_texture_loader`] was called first.
    pub fn load_texture(&mut self, path: &std::path::Path) -> anyhow::Result<cache::AssetHandle<LoadedTexture>> {
        let loader = self
            .texture_loader
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("TextureLoader not set on AssetModule"))?;
        let tex = loader.load_from_file(path)?;
        Ok(self.textures.insert(tex))
    }

    /// Get or create the default white 1×1 texture.
    pub fn white_texture(&mut self) -> anyhow::Result<cache::AssetHandle<LoadedTexture>> {
        let loader = self
            .texture_loader
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("TextureLoader not set on AssetModule"))?;
        let tex = loader.white_texture()?;
        Ok(self.textures.insert(tex))
    }

    /// Load a mesh from an OBJ file, cache it, and return a handle.
    pub fn load_mesh(&mut self, path: &std::path::Path) -> anyhow::Result<cache::AssetHandle<LoadedMesh>> {
        let mesh = MeshLoader::load_from_obj(path)?;
        Ok(self.meshes.insert(mesh))
    }
}

impl Default for AssetModule {
    fn default() -> Self {
        Self::new()
    }
}

// ── Module trait ──────────────────────────────────────────────────────────

impl Module for AssetModule {
    fn name(&self) -> &'static str {
        "assets"
    }

    fn init(&mut self, _kernel: &mut Kernel) -> Result<()> {
        tracing::info!("AssetModule: ready (caches empty, no texture loader)");
        Ok(())
    }

    fn update(&mut self, _kernel: &mut Kernel, _dt: f32) -> Result<()> {
        // Passive module — no per-frame work.
        Ok(())
    }

    fn shutdown(&mut self, _kernel: &mut Kernel) -> Result<()> {
        tracing::info!("AssetModule: shutting down, {} textures cached", self.textures.len());
        Ok(())
    }
}

// ── linkme registration ───────────────────────────────────────────────────

#[distributed_slice(gearx_kernel::module::MODULES)]
pub static REGISTER_ASSETS: fn() -> Box<dyn Module> = || -> Box<dyn Module> {
    Box::new(AssetModule::new())
};

// ═══════════════════════════════════════════════════════════════════════════
// Tests
// ═══════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn asset_cache_insert_and_get() {
        let mut cache = AssetCache::new();
        assert!(cache.is_empty());

        let mesh = LoadedMesh::triangle();
        let handle = cache.insert(mesh);
        assert_eq!(handle.id, 1);
        assert_eq!(cache.len(), 1);
        assert!(!cache.is_empty());

        let retrieved = cache.get(1).expect("should find handle 1");
        assert_eq!(retrieved.id, 1);
        assert_eq!(retrieved.get().name, "triangle");
        assert_eq!(retrieved.get().vertices.len(), 3);
    }

    #[test]
    fn asset_cache_remove() {
        let mut cache = AssetCache::new();
        let handle = cache.insert(LoadedMesh::quad());
        assert_eq!(cache.len(), 1);

        cache.remove(handle.id);
        assert!(cache.is_empty());
        assert!(cache.get(handle.id).is_none());
    }

    #[test]
    fn asset_cache_multiple_inserts_increments_id() {
        let mut cache = AssetCache::new();
        let h1 = cache.insert(LoadedMesh::triangle());
        let h2 = cache.insert(LoadedMesh::quad());
        let h3 = cache.insert(LoadedMesh::cube());

        assert_eq!(h1.id, 1);
        assert_eq!(h2.id, 2);
        assert_eq!(h3.id, 3);
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn mesh_loader_triangle_has_correct_data() {
        let mesh = LoadedMesh::triangle();
        assert_eq!(mesh.name, "triangle");
        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.indices.len(), 3);
        assert_eq!(mesh.indices, vec![0, 1, 2]);
    }

    #[test]
    fn mesh_loader_quad_has_correct_data() {
        let mesh = LoadedMesh::quad();
        assert_eq!(mesh.name, "quad");
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.indices.len(), 6);
        assert_eq!(mesh.indices, vec![0, 1, 2, 0, 2, 3]);
    }

    #[test]
    fn mesh_loader_cube_has_24_vertices() {
        let mesh = LoadedMesh::cube();
        assert_eq!(mesh.name, "cube");
        assert_eq!(mesh.vertices.len(), 24);
        assert_eq!(mesh.indices.len(), 36);
    }

    #[test]
    fn asset_module_new_has_empty_caches() {
        let module = AssetModule::new();
        assert!(module.textures.is_empty());
        assert!(module.meshes.is_empty());
    }

    #[test]
    fn asset_module_load_mesh_without_loader_fails() {
        let mut module = AssetModule::new();
        let result = module.load_mesh(Path::new("nonexistent.obj"));
        assert!(result.is_err());
    }

    #[test]
    fn asset_module_white_texture_without_loader_fails() {
        let mut module = AssetModule::new();
        let result = module.white_texture();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("TextureLoader not set"));
    }

    #[test]
    fn mesh_loader_load_from_obj_parses_simple_file() {
        let obj = r#"
v 0.0 0.5 0.0
v -0.5 -0.5 0.0
v 0.5 -0.5 0.0
f 1 2 3
"#;
        let tmp = std::env::temp_dir().join("gearx_test_triangle.obj");
        std::fs::write(&tmp, obj).unwrap();

        let mesh = MeshLoader::load_from_obj(&tmp).unwrap();
        assert_eq!(mesh.name, "gearx_test_triangle");
        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.indices.len(), 3);

        std::fs::remove_file(&tmp).ok();
    }
}
