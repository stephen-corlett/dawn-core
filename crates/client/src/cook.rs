//! The cook's rules: what every texture and model has to be before the game reads it. The cook
//! itself is `examples/cook.rs`. See docs/art-pipeline.md, under "Architecture".

use std::fmt;
use std::path::Path;

/// What a texture holds, which decides how it's compressed. A texture's role is the last word
/// of its file name, and a model that uses a texture against its name is rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextureRole {
    /// Color as it's seen, stored as sRGB.
    Color,
    /// A tangent-space normal map, stored linear.
    Normal,
    /// Other values, such as roughness, stored linear.
    Data,
}

const NORMAL_ENDINGS: [&str; 1] = ["_Normal"];
const DATA_ENDINGS: [&str; 4] = ["_Roughness", "_ORM", "_Metallic", "_Occlusion"];

impl TextureRole {
    pub fn of(path: &str) -> Self {
        let stem = Path::new(path)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default();
        let ends = |endings: &[&str]| endings.iter().any(|ending| stem.ends_with(ending));
        if ends(&NORMAL_ENDINGS) {
            Self::Normal
        } else if ends(&DATA_ENDINGS) {
            Self::Data
        } else {
            Self::Color
        }
    }
}

/// Where a material reads a texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialSlot {
    BaseColor,
    Emissive,
    Normal,
    MetallicRoughness,
    Occlusion,
}

impl MaterialSlot {
    /// The role a texture in this slot has to have.
    pub fn role(self) -> TextureRole {
        match self {
            Self::BaseColor | Self::Emissive => TextureRole::Color,
            Self::Normal => TextureRole::Normal,
            Self::MetallicRoughness | Self::Occlusion => TextureRole::Data,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// The asset can't go into the game until it's fixed.
    Blocking,
    /// A person should look, but the asset can go in.
    Warning,
}

/// One problem with one asset.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub severity: Severity,
    pub asset: String,
    pub problem: String,
}

impl Finding {
    fn blocking(asset: &str, problem: String) -> Self {
        Self {
            severity: Severity::Blocking,
            asset: asset.into(),
            problem,
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let severity = match self.severity {
            Severity::Blocking => "blocking",
            Severity::Warning => "warning",
        };
        write!(f, "{severity}: {}: {}", self.asset, self.problem)
    }
}

/// The limits every asset is held to. These are art direction, so the game supplies them.
#[derive(Clone, Copy, Debug)]
pub struct CookRules {
    /// The widest or tallest a texture may be, in pixels.
    pub largest_texture: u32,
    /// The fewest texture pixels a meter of a large prop may get.
    pub least_density: f32,
    /// How big a model has to be, in meters, to count as a large prop.
    pub large_prop: f32,
}

impl CookRules {
    /// A cooked texture's problems, from its size and how many mipmap levels it has.
    pub fn check_texture(&self, path: &str, size: (u32, u32), mip_levels: u32) -> Vec<Finding> {
        let mut findings = Vec::new();
        let largest = size.0.max(size.1);
        if largest > self.largest_texture {
            findings.push(Finding::blocking(
                path,
                format!(
                    "{} by {} is over the {} pixel budget",
                    size.0, size.1, self.largest_texture
                ),
            ));
        }
        let full_chain = largest.max(1).ilog2() + 1;
        if mip_levels < full_chain {
            findings.push(Finding::blocking(
                path,
                format!("has {mip_levels} mipmap levels, and needs {full_chain}"),
            ));
        }
        findings
    }

    /// A problem if a model's material reads a texture against the texture's role.
    pub fn check_slot(&self, model: &str, slot: MaterialSlot, texture: &str) -> Option<Finding> {
        let role = TextureRole::of(texture);
        (role != slot.role()).then(|| {
            Finding::blocking(
                model,
                format!("uses {texture}, a {role:?} texture, as its {slot:?}"),
            )
        })
    }

    /// A warning if a large prop's texture is spread too thin.
    pub fn check_density(&self, model: &str, size: f32, density: f32) -> Option<Finding> {
        (size >= self.large_prop && density < self.least_density).then(|| Finding {
            severity: Severity::Warning,
            asset: model.into(),
            problem: format!(
                "gets {density:.0} pixels a meter, under {:.0}",
                self.least_density
            ),
        })
    }
}

/// How many texture pixels a meter of surface gets, from the triangles' area in the world and in
/// the texture.
pub fn texel_density(world_area: f32, texture_area: f32, texture: (u32, u32)) -> f32 {
    if world_area <= 0.0 {
        return 0.0;
    }
    let pixels = texture_area * texture.0 as f32 * texture.1 as f32;
    (pixels / world_area).sqrt()
}

/// The total area of triangles in the world, and in texture space.
pub fn surface_areas(
    positions: &[[f32; 3]],
    uvs: &[[f32; 2]],
    triangles: impl IntoIterator<Item = [usize; 3]>,
) -> (f32, f32) {
    let mut world = 0.0;
    let mut texture = 0.0;
    for [a, b, c] in triangles {
        let corner = |index: usize| positions[index].map(f64::from);
        let (pa, pb, pc) = (corner(a), corner(b), corner(c));
        let ab = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let ac = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let cross = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        world += (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt() * 0.5;
        let (ua, ub, uc) = (uvs[a], uvs[b], uvs[c]);
        let twice = (ub[0] - ua[0]) * (uc[1] - ua[1]) - (uc[0] - ua[0]) * (ub[1] - ua[1]);
        texture += f64::from(twice.abs()) * 0.5;
    }
    (world as f32, texture as f32)
}

/// The art files `assets/SOURCES.md` records. Each table row starts with the files it covers, in
/// backticks, before the first colon. A folder ends in `/`, `*` matches anything, and a bare name
/// sits in the folder of the name before it.
#[derive(Clone, Debug, Default)]
pub struct Licences {
    covered: Vec<String>,
}

impl Licences {
    pub fn parse(text: &str) -> Self {
        let mut covered = Vec::new();
        for row in text.lines().filter(|line| line.starts_with('|')) {
            let first_cell = row.split('|').nth(1).unwrap_or_default();
            let files = first_cell.split(':').next().unwrap_or_default();
            let mut folder = String::new();
            for name in files.split('`').skip(1).step_by(2) {
                let name = if name.contains('/') {
                    folder = name[..=name.rfind('/').unwrap()].to_string();
                    name.to_string()
                } else {
                    format!("{folder}{name}")
                };
                covered.push(name);
            }
        }
        Self { covered }
    }

    /// Whether a file, relative to the asset folder, is recorded.
    pub fn covers(&self, path: &str) -> bool {
        let path = path.replace('\\', "/");
        let stem = match path.rfind('.') {
            Some(dot) if dot > path.rfind('/').map_or(0, |slash| slash + 1) => &path[..dot],
            _ => path.as_str(),
        };
        self.covered.iter().any(|name| {
            if let Some(prefix) = name.strip_suffix('*') {
                stem.starts_with(prefix)
            } else if name.ends_with('/') {
                path.starts_with(name.as_str())
            } else {
                stem == name || path == *name
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    const RULES: CookRules = CookRules {
        largest_texture: 2048,
        least_density: 100.0,
        large_prop: 2.0,
    };

    const SOURCES: &str = "\
# Asset sources

| Asset | Source | Licence |
|---|---|---|
| `characters/Male_Head`: A head | itch.io | CC0 |
| `animations/UAL1_Standard.glb`: Animations | itch.io | CC0 |
| `nature/`: A kit. See `tools/art-bake/forest.json`. | itch.io | CC0 |
| `ground/Flat_Normal`, `Painted_Ground_Roughness`: Solid colors | Made here | None needed |
| `rocks/Rock_*`: Projected | Generated | CC0 |
";

    #[spec]
    fn naming_a_texture() {
        given("textures named for what they hold", || {
            when("their roles are read", || {
                test("a normal map is a normal map", || {
                    assert_eq!(
                        TextureRole::of("textures/Bark_Normal.jpg"),
                        TextureRole::Normal
                    );
                });

                test("roughness and packed maps are data", || {
                    assert_eq!(TextureRole::of("T_Male_Roughness.jpg"), TextureRole::Data);
                    assert_eq!(TextureRole::of("T_Ranger_ORM.jpg"), TextureRole::Data);
                });

                test("anything else is color", || {
                    assert_eq!(TextureRole::of("Leaves_Green.png"), TextureRole::Color);
                    assert_eq!(TextureRole::of("Normal_Leaves.png"), TextureRole::Color);
                });
            });
        });

        given("a model's material", || {
            when("a slot holds a texture of the right role", || {
                test("nothing is found", || {
                    let check = |slot, texture| RULES.check_slot("tree.gltf", slot, texture);
                    assert_eq!(check(MaterialSlot::BaseColor, "Bark.jpg"), None);
                    assert_eq!(check(MaterialSlot::Emissive, "Glow.jpg"), None);
                    assert_eq!(check(MaterialSlot::Normal, "Bark_Normal.jpg"), None);
                    assert_eq!(check(MaterialSlot::Occlusion, "Bark_ORM.jpg"), None);
                    assert_eq!(check(MaterialSlot::MetallicRoughness, "Bark_ORM.jpg"), None);
                });
            });

            when("a normal map is used as color", || {
                let finding =
                    RULES.check_slot("tree.gltf", MaterialSlot::BaseColor, "Bark_Normal.jpg");

                test("it blocks the model", || {
                    let finding = finding.unwrap();
                    assert_eq!(finding.severity, Severity::Blocking);
                    assert_eq!(finding.asset, "tree.gltf");
                    assert!(finding.to_string().contains("Bark_Normal.jpg"));
                });
            });
        });
    }

    #[spec]
    fn checking_a_texture() {
        given("a cooked texture", || {
            when("it's within budget and has every mipmap level", || {
                test("nothing is found", || {
                    assert!(RULES.check_texture("a.png", (1024, 512), 11).is_empty());
                    assert!(RULES.check_texture("b.png", (2048, 2048), 12).is_empty());
                });
            });

            when("it has only its full-size level", || {
                let findings = RULES.check_texture("a.png", (1024, 1024), 1);

                test("it's blocked for its mipmaps", || {
                    assert_eq!(findings.len(), 1);
                    assert_eq!(findings[0].severity, Severity::Blocking);
                    assert!(findings[0].problem.contains("needs 11"));
                });
            });

            when("it's over the size budget", || {
                let findings = RULES.check_texture("a.png", (4096, 1024), 13);

                test("it's blocked for its size", || {
                    assert_eq!(findings.len(), 1);
                    assert!(
                        findings[0]
                            .to_string()
                            .starts_with("blocking: a.png: 4096 by")
                    );
                });
            });
        });
    }

    #[spec]
    fn measuring_texel_density() {
        given(
            "a meter square of quad, mapped to the whole texture",
            || {
                let positions = [
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ];
                let uvs = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
                let (world, texture) = surface_areas(&positions, &uvs, [[0, 1, 2], [0, 2, 3]]);

                when("its areas are measured", || {
                    test("each is one", || {
                        assert!((world - 1.0).abs() < 1e-6);
                        assert!((texture - 1.0).abs() < 1e-6);
                    });
                });

                when("it wears a 512 pixel texture", || {
                    let density = texel_density(world, texture, (512, 512));

                    test("a meter gets 512 pixels", || {
                        assert!((density - 512.0).abs() < 0.01);
                    });
                });

                when("it has no area at all", || {
                    test("it gets nothing", || {
                        assert_eq!(texel_density(0.0, 1.0, (512, 512)), 0.0);
                    });
                });
            },
        );

        given("models measured against the rules", || {
            when("a large prop is spread thin", || {
                let finding = RULES.check_density("tree.gltf", 12.0, 40.0).unwrap();

                test("it's a warning, not a block", || {
                    assert_eq!(finding.severity, Severity::Warning);
                    assert!(
                        finding
                            .to_string()
                            .starts_with("warning: tree.gltf: gets 40")
                    );
                });
            });

            when("a small prop is spread thin, or a large one isn't", || {
                test("nothing is found", || {
                    assert_eq!(RULES.check_density("fern.gltf", 0.5, 40.0), None);
                    assert_eq!(RULES.check_density("tree.gltf", 12.0, 150.0), None);
                });
            });
        });
    }

    #[spec]
    fn reading_licences() {
        given("a sources table", || {
            let licences = Licences::parse(SOURCES);

            when("a file it names is checked", || {
                test("it's covered, whatever its extension", || {
                    assert!(licences.covers("characters/Male_Head.gltf"));
                    assert!(licences.covers("characters/Male_Head.bin"));
                });

                test("it's covered when named with its extension", || {
                    assert!(licences.covers("animations/UAL1_Standard.glb"));
                    assert!(!licences.covers("animations/UAL1_Standard.gltf"));
                });
            });

            when("a file in a folder it names is checked", || {
                test("it's covered", || {
                    assert!(licences.covers("nature/textures/Leaves.png"));
                    assert!(licences.covers("nature\\Fern_1.gltf"));
                });
            });

            when("a bare name follows a full one", || {
                test("it sits in the same folder", || {
                    assert!(licences.covers("ground/Flat_Normal.jpg"));
                    assert!(licences.covers("ground/Painted_Ground_Roughness.jpg"));
                    assert!(!licences.covers("Painted_Ground_Roughness.jpg"));
                });
            });

            when("a name has a wildcard", || {
                test("it covers what it matches", || {
                    assert!(licences.covers("rocks/Rock_Big.gltf"));
                    assert!(!licences.covers("rocks/Pebble.gltf"));
                });
            });

            when("a file it doesn't name is checked", || {
                test(
                    "it isn't covered, even if a description mentions it",
                    || {
                        assert!(!licences.covers("characters/Male_Ranger.gltf"));
                        assert!(!licences.covers("tools/art-bake/forest.json"));
                        assert!(!licences.covers("characters"));
                    },
                );
            });
        });
    }
}
