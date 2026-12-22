//! The cook: turns the source art in `assets/` into what the game reads, in `imported_assets/`,
//! and holds every asset to the art pipeline's rules. See docs/art-pipeline.md, under
//! "Architecture".
//!
//! `just cook` runs it. Textures get every mipmap level and are compressed, each by its role, and
//! everything else is copied. It then loads what it made, as the game would, and reports any
//! blocking problem or warning. It exits with an error if anything blocks.
//! `just cook --fresh` throws away the last cook first, which a change to these rules needs.

use bevy::asset::io::Writer;
use bevy::asset::processor::{
    AssetProcessor, FileTransactionLogFactory, Process, ProcessContext, ProcessError,
    ProcessorState,
};
use bevy::asset::saver::{AssetSaver, SavedAsset};
use bevy::asset::transformer::TransformedAsset;
use bevy::asset::{AssetMode, LoadState, RecursiveDependencyLoadState, UntypedAssetId};
use bevy::gilrs::GilrsPlugin;
use bevy::gltf::{Gltf, GltfMaterial, GltfMesh};
use bevy::image::{
    CompressedImageSaver, CompressedImageSaverSettings, ImageCompressorAlphaMode, ImageLoader,
    ImageLoaderSettings,
};
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;
use bevy::tasks::block_on;
use bevy::window::ExitCondition;
use clap::Parser;
use client::cook::{
    CookRules, Finding, Licences, MaterialSlot, Severity, TextureRole, surface_areas, texel_density,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The art pipeline's technical spec, in docs/art-pipeline.md.
const RULES: CookRules = CookRules {
    largest_texture: 2048,
    least_density: 100.0,
    large_prop: 2.0,
};
/// Relative to this crate, which is where Bevy looks during `cargo run`.
const SOURCE_FOLDER: &str = "../../assets";
const COOKED_FOLDER: &str = "../../imported_assets";
const TEXTURE_EXTENSIONS: [&str; 3] = ["png", "jpg", "jpeg"];
const MODEL_EXTENSIONS: [&str; 2] = ["gltf", "glb"];
const ART_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "gltf", "glb", "bin"];

#[derive(Parser)]
struct Args {
    /// Throw away the last cook, and cook everything again.
    #[arg(long)]
    fresh: bool,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let cooked = crate_folder.join(COOKED_FOLDER);
    if args.fresh
        && cooked.exists()
        && let Err(error) = std::fs::remove_dir_all(&cooked)
    {
        eprintln!("cook: couldn't clear {}: {error}", cooked.display());
        return ExitCode::FAILURE;
    }
    let source = crate_folder.join(SOURCE_FOLDER);
    let files = match art_files(&source) {
        Ok(files) => files,
        Err(error) => {
            eprintln!("cook: couldn't read {}: {error}", source.display());
            return ExitCode::FAILURE;
        }
    };
    let licences = match std::fs::read_to_string(source.join("SOURCES.md")) {
        Ok(text) => Licences::parse(&text),
        Err(error) => {
            eprintln!("cook: couldn't read the asset sources: {error}");
            return ExitCode::FAILURE;
        }
    };

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(AssetPlugin {
                file_path: SOURCE_FOLDER.into(),
                processed_file_path: format!("{COOKED_FOLDER}/Default"),
                mode: AssetMode::Processed,
                // The cook runs once and exits, so nothing needs watching.
                watch_for_changes_override: Some(false),
                ..default()
            })
            // Nothing here uses gamepads, and this stops keyboards that claim to be one.
            .disable::<GilrsPlugin>(),
    );
    let processor = app.world().resource::<AssetProcessor>();
    // Bevy would keep its log under this crate, apart from the cook it describes.
    let log = Box::new(FileTransactionLogFactory {
        file_path: cooked.join("log"),
    });
    if processor.data().set_log_factory(log).is_err() {
        eprintln!("cook: the processor started before its log could be moved");
        return ExitCode::FAILURE;
    }
    processor.register_processor::<CookTexture>(CookTexture);
    for extension in TEXTURE_EXTENSIONS {
        processor.set_default_processor::<CookTexture>(extension);
    }
    app.insert_resource(Cook {
        files,
        licences,
        stage: Stage::Processing,
    });
    app.add_systems(Update, (wait_for_processing, check_cooked_assets).chain());
    if app.run().is_success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Prints every finding, and exits with an error if any blocks.
fn report(mut findings: Vec<Finding>, counts: (usize, usize)) -> AppExit {
    findings.sort_by(|a, b| (a.severity, &a.asset).cmp(&(b.severity, &b.asset)));
    for finding in &findings {
        println!("{finding}");
    }
    let blocking = findings
        .iter()
        .filter(|finding| finding.severity == Severity::Blocking)
        .count();
    println!(
        "Cooked {} textures and {} models: {blocking} blocking, {} warnings",
        counts.0,
        counts.1,
        findings.len() - blocking
    );
    if blocking == 0 {
        AppExit::Success
    } else {
        AppExit::error()
    }
}

/// Every art file under the source folder, relative to it, with forward slashes.
fn art_files(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut files = Vec::new();
    let mut folders = vec![PathBuf::from(folder)];
    while let Some(current) = folders.pop() {
        for entry in std::fs::read_dir(&current)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
            } else if has_extension(&path, &ART_EXTENSIONS) {
                let relative = path.strip_prefix(folder).unwrap_or(&path);
                files.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    files.sort();
    Ok(files)
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    let extension = path.extension().and_then(|extension| extension.to_str());
    extension.is_some_and(|extension| extensions.contains(&extension.to_lowercase().as_str()))
}

/// Compresses a texture by its role, with every mipmap level.
#[derive(TypePath)]
struct CookTexture;

impl Process for CookTexture {
    type Settings = ();
    type OutputLoader = ImageLoader;

    async fn process(
        &self,
        context: &mut ProcessContext<'_>,
        _settings: &(),
        writer: &mut Writer,
    ) -> Result<ImageLoaderSettings, ProcessError> {
        let path = context.path().clone();
        let role = TextureRole::of(&path.path().to_string_lossy());
        let loader_settings = ImageLoaderSettings {
            is_srgb: role == TextureRole::Color,
            ..default()
        };
        let loaded = context
            .load_source_asset::<ImageLoader>(&loader_settings)
            .await?;
        let image = TransformedAsset::<Image>::from_loaded(loaded)
            .ok_or_else(|| ProcessError::AssetTransformError("not an image".into()))?;
        // Materials here cut leaves out with a mask, never blend, so alpha stays as painted.
        let saver_settings = CompressedImageSaverSettings {
            is_normal_map: role == TextureRole::Normal,
            input_alpha_mode: ImageCompressorAlphaMode::Straight,
            output_alpha_mode: ImageCompressorAlphaMode::Straight,
            generate_mipmaps: true,
        };
        CompressedImageSaver::default()
            .save(
                writer,
                SavedAsset::from_transformed(&image),
                &saver_settings,
                path,
            )
            .await
            .map_err(|error| ProcessError::AssetSaveError(error.into()))
    }
}

enum Stage {
    Processing,
    Loading {
        textures: BTreeMap<String, Handle<Image>>,
        models: BTreeMap<String, Handle<Gltf>>,
    },
    Done,
}

#[derive(Resource)]
struct Cook {
    files: Vec<String>,
    licences: Licences,
    stage: Stage,
}

impl Cook {
    fn of_kind<'a>(&'a self, extensions: &'a [&str]) -> impl Iterator<Item = &'a String> {
        let files = self.files.iter();
        files.filter(|file| has_extension(Path::new(file), extensions))
    }

    fn counts(&self) -> (usize, usize) {
        (
            self.of_kind(&TEXTURE_EXTENSIONS).count(),
            self.of_kind(&MODEL_EXTENSIONS).count(),
        )
    }
}

fn wait_for_processing(
    mut cook: ResMut<Cook>,
    processor: Res<AssetProcessor>,
    assets: Res<AssetServer>,
) {
    if !matches!(cook.stage, Stage::Processing) {
        return;
    }
    if block_on(processor.get_state()) != ProcessorState::Finished {
        return;
    }
    let textures = cook
        .of_kind(&TEXTURE_EXTENSIONS)
        .map(|file| (file.clone(), assets.load(file.clone())))
        .collect();
    let models = cook
        .of_kind(&MODEL_EXTENSIONS)
        .map(|file| (file.clone(), assets.load(file.clone())))
        .collect();
    cook.stage = Stage::Loading { textures, models };
}

#[derive(bevy::ecs::system::SystemParam)]
struct Cooked<'w> {
    assets: Res<'w, AssetServer>,
    images: Res<'w, Assets<Image>>,
    gltfs: Res<'w, Assets<Gltf>>,
    gltf_meshes: Res<'w, Assets<GltfMesh>>,
    materials: Res<'w, Assets<GltfMaterial>>,
    meshes: Res<'w, Assets<Mesh>>,
}

fn check_cooked_assets(mut cook: ResMut<Cook>, cooked: Cooked, mut exit: MessageWriter<AppExit>) {
    let Stage::Loading { textures, models } = &cook.stage else {
        return;
    };
    let ids = || {
        let textures = textures.values().map(|handle| handle.id().untyped());
        textures.chain(models.values().map(|handle| handle.id().untyped()))
    };
    if !ids().all(|id| settled(&cooked.assets, id)) {
        return;
    }

    let mut findings = Vec::new();
    for (file, handle) in textures {
        match cooked.images.get(handle) {
            Some(image) => findings.extend(RULES.check_texture(
                file,
                (image.width(), image.height()),
                image.texture_descriptor.mip_level_count,
            )),
            None => findings.push(failed_load(&cooked.assets, file, handle.id().untyped())),
        }
    }
    let mut licensed_textures = BTreeSet::new();
    for (file, handle) in models {
        let Some(gltf) = cooked.gltfs.get(handle) else {
            findings.push(failed_load(&cooked.assets, file, handle.id().untyped()));
            continue;
        };
        let used = check_model(file, gltf, &cooked, &mut findings);
        if cook.licences.covers(file) {
            licensed_textures.extend(used);
        }
    }
    for file in &cook.files {
        // A texture that came with a recorded model is covered by the model's row.
        if !cook.licences.covers(file) && !licensed_textures.contains(file) {
            findings.push(Finding {
                severity: Severity::Blocking,
                asset: file.clone(),
                problem: "has no row in assets/SOURCES.md".into(),
            });
        }
    }
    cook.stage = Stage::Done;
    exit.write(report(findings, cook.counts()));
}

/// Whether an asset has loaded with everything it needs, or failed.
fn settled(assets: &AssetServer, id: UntypedAssetId) -> bool {
    match assets.get_recursive_dependency_load_state(id) {
        Some(RecursiveDependencyLoadState::Loaded | RecursiveDependencyLoadState::Failed(_)) => {
            true
        }
        _ => matches!(assets.get_load_state(id), Some(LoadState::Failed(_))),
    }
}

fn failed_load(assets: &AssetServer, file: &str, id: UntypedAssetId) -> Finding {
    let reason = match assets.get_load_state(id) {
        Some(LoadState::Failed(error)) => error.to_string(),
        _ => match assets.get_recursive_dependency_load_state(id) {
            Some(RecursiveDependencyLoadState::Failed(error)) => error.to_string(),
            _ => "unknown".into(),
        },
    };
    Finding {
        severity: Severity::Blocking,
        asset: file.into(),
        problem: format!("doesn't load: {reason}"),
    }
}

/// Checks a model's materials and texel density, and returns the texture files it uses.
fn check_model(
    file: &str,
    gltf: &Gltf,
    cooked: &Cooked,
    findings: &mut Vec<Finding>,
) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    for material in gltf
        .materials
        .iter()
        .filter_map(|m| cooked.materials.get(m))
    {
        let slots = [
            (MaterialSlot::BaseColor, &material.base_color_texture),
            (MaterialSlot::Emissive, &material.emissive_texture),
            (MaterialSlot::Normal, &material.normal_map_texture),
            (
                MaterialSlot::MetallicRoughness,
                &material.metallic_roughness_texture,
            ),
            (MaterialSlot::Occlusion, &material.occlusion_texture),
        ];
        for (slot, texture) in slots {
            let Some(texture) = texture else { continue };
            let Some(path) = texture.path() else { continue };
            let name = path.to_string();
            if path.label().is_some() {
                // Embedded textures skip the cook, so they'd reach the game without mipmaps.
                let size = cooked
                    .images
                    .get(texture)
                    .map_or((0, 0), |image| (image.width(), image.height()));
                let mips = cooked
                    .images
                    .get(texture)
                    .map_or(0, |image| image.texture_descriptor.mip_level_count);
                findings.extend(RULES.check_texture(&name, size, mips));
            }
            findings.extend(RULES.check_slot(file, slot, &name));
            used.insert(path.path().to_string_lossy().replace('\\', "/"));
        }
    }
    check_density(file, gltf, cooked, findings);
    used
}

/// Warns when a large model's color textures are spread thin. Sizes are the meshes' own, before
/// any scale the world plants them at.
fn check_density(file: &str, gltf: &Gltf, cooked: &Cooked, findings: &mut Vec<Finding>) {
    let mut low = Vec3::MAX;
    let mut high = Vec3::MIN;
    // World area and texture pixel area, for each color texture.
    let mut by_texture: BTreeMap<String, (f32, f32)> = BTreeMap::new();
    let primitives = gltf
        .meshes
        .iter()
        .filter_map(|mesh| cooked.gltf_meshes.get(mesh))
        .flat_map(|mesh| &mesh.primitives);
    for primitive in primitives {
        let Some(mesh) = cooked.meshes.get(&primitive.mesh) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            continue;
        };
        for position in positions {
            low = low.min(Vec3::from(*position));
            high = high.max(Vec3::from(*position));
        }
        let material = primitive
            .material
            .as_ref()
            .and_then(|m| cooked.materials.get(m));
        let Some(texture) = material.and_then(|m| m.base_color_texture.as_ref()) else {
            continue;
        };
        let (Some(image), Some(VertexAttributeValues::Float32x2(uvs))) = (
            cooked.images.get(texture),
            mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        ) else {
            continue;
        };
        let indices: Vec<usize> = match mesh.indices() {
            Some(Indices::U16(indices)) => indices.iter().map(|&i| usize::from(i)).collect(),
            Some(Indices::U32(indices)) => indices.iter().map(|&i| i as usize).collect(),
            None => (0..positions.len()).collect(),
        };
        let triangles = indices.as_chunks::<3>().0.iter().copied();
        let (world, texture_area) = surface_areas(positions, uvs, triangles);
        let pixels = texture_area * image.width() as f32 * image.height() as f32;
        let name = texture
            .path()
            .map_or("an embedded texture".into(), |p| p.to_string());
        let entry = by_texture.entry(name).or_default();
        entry.0 += world;
        entry.1 += pixels;
    }
    let size = (high - low).max_element();
    for (texture, (world, pixels)) in by_texture {
        let density = texel_density(world, pixels, (1, 1));
        if let Some(mut finding) = RULES.check_density(file, size, density) {
            finding.problem = format!("{} on {texture}", finding.problem);
            findings.push(finding);
        }
    }
}
