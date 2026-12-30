use crate::state::Result;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
    rc::Rc,
};
use vonk_core::{
    prefab::SceneDocument,
    render::{PbrMaterial, Surface, import_pbr},
    storage,
};

pub type Model = Vec<Surface<PbrMaterial>>;
const CANOPY: &str = "@canopy.gltf";
const METAL: &str = "@metal.gltf";

pub struct Assets {
    pub names: Vec<String>,
    base: PathBuf,
    pub models: BTreeMap<String, Rc<Model>>,
}

impl Assets {
    pub fn scan(path: &Path) -> Result<Self> {
        let base = path.with_file_name("assets");
        let mut files = Vec::new();
        match fs::read_dir(&base) {
            Ok(entries) => {
                for entry in entries {
                    let entry = entry?;
                    let Ok(name) = entry.file_name().into_string() else {
                        continue;
                    };
                    if entry.file_type()?.is_file()
                        && !name.starts_with('@')
                        && name.rsplit_once('.').is_some_and(|(_, ext)| {
                            ext.eq_ignore_ascii_case("gltf") || ext.eq_ignore_ascii_case("glb")
                        })
                    {
                        files.push(name);
                    }
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err.into()),
        }
        files.sort();
        let mut names = vec!["Box".into(), CANOPY.into(), METAL.into()];
        names.extend(files);
        Ok(Self {
            names,
            base,
            models: BTreeMap::new(),
        })
    }

    pub fn resolve(&mut self, doc: &SceneDocument) -> Result<()> {
        for node in &doc.nodes {
            let Some(name) = node.components.get("mesh").and_then(|v| v.as_str()) else {
                continue;
            };
            if self.models.contains_key(name) {
                continue;
            }
            let data;
            let bytes: &[u8] = match name {
                CANOPY => include_bytes!("../../../vonk-render/examples/canopy.gltf"),
                METAL => include_bytes!("../../../vonk-render/examples/metal.gltf"),
                _ => {
                    if !self.names[3..].iter().any(|n| n == name) {
                        return Err(format!("unknown scene asset: {name}").into());
                    }
                    let path = self.base.join(name);
                    if !fs::symlink_metadata(&path)?.is_file() {
                        return Err("expected regular asset file".into());
                    }
                    data = storage::read(&path, 64 * 1024 * 1024)?.ok_or("missing asset")?;
                    &data
                }
            };
            self.models.insert(name.into(), Rc::new(import_pbr(bytes)?));
        }
        Ok(())
    }
}
