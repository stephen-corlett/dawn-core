# Art brief: oakhallow-green-crowns

See [the art pipeline](../../art-pipeline.md).

## Request

Green crowns for the twisted trees and bushes in Oakhallow's Back wood, on new copies of the models
with a new green leaf texture, so the default forest and its signed-off images don't change. Models:
TwistedTree_1 to 5 and Bush_Common in assets/nature. Context: request 1 and the "Red crowns" notes in
docs/world/zones/oakhallow.md, gate log entry "Gate 5: zone-dressing, back wood, plan". Seen from 5 m
to the fog. It replaces red that fights the brief's muted greens. Recipe lives in tools/art-bake.

## Purpose

These crowns stop the back wood's leaves being red. A player meets them from spawn, in a wood the
[zone brief](../../world/zones/oakhallow.md) calls "dim and close", and on to the fog. The zone's
gate 5 plan measured twisted trees at 27% of the wood's trees and about half of the crowns in view,
so the red that's a small accent in the default forest is half the view here. Red bushes also draw
the eye more than the sites do, and nothing scattered may lure a player.

The zone brief records a person's choice for this: "New green texture", on new copies of the models,
so the default forest and its signed-off images don't change.

The leaf colors, measured from opaque pixels:

| Texture | Worn by | Mean color | Hue |
|---|---|---|---|
| `Leaves_TwistedTree_C` | Twisted trees, `Bush_Common` | 168, 22, 22 | 0 |
| `Leaves_NormalTree_C` | Common trees | 88, 124, 0 | 77 |
| `Leaf_Pine_C` | Pines | 47, 82, 0 | 86 |

## Requirements

- **Bible:** [The art bible](../bible.md):
  - **The forest:** "Greens are muted, with warm earth."
  - **Surfaces:** "Soft blended brushwork with no ink outlines."
  - **Materials:** "Generated textures carry color only, with no normal map."
  - **Values:** "Keep textures neutral, so that lighting and fog carry the mood."
  - **Pillars:** "Grounded", so "never bouncy, toy-like, or childish."
  - **Art supply:** The prompt rules there apply, and [docs/assets.md](../../assets.md) covers
    generating textures.
  - **Oakhallow:** "The forest's look, under straw-colored haze in place of the forest's cold air,
    with the same sun."
- **Color:** A person chose "Own darker green" on 2026-11-02: the common trees' green family, but
  deeper and less saturated, so twisted trees keep their weight in the wood. Measured against the kit,
  as hue, saturation, and value of each texture's mean:

  | Texture | Hue | Saturation | Value |
  |---|---|---|---|
  | `Leaves_NormalTree_C`, the family | 77 | 100% | 49% |
  | `Leaf_Pine_C`, the kit's darkest leaves | 86 | 100% | 32% |
  | `Leaves_TwistedTree_C`, today's red | 0 | 87% | 66% |

  So the new texture's mean sits near hue 77, under 100% saturation, which means it carries some blue,
  and under 49% value. Pines don't grow in the back wood, so the two won't stand side by side there.
  The exact green is a person's pick from gate 3's candidates, not this brief's.
- **Light:** A person chose "Straw" on 2026-11-02, so the green is judged under Oakhallow's mood in
  `assets/zones/oakhallow/dressing.ron`, not the default forest's:
  - **In the wood:** Air `0.50, 0.44, 0.33`, from 12 m to 120 m, at full strength once 60 m inside
    the wood's edge.
  - **In the open:** Air `0.66, 0.57, 0.42`, from 300 m to 9 km. This is the light the far shapes are
    seen in, from the fells and the town, since inside the wood they're past its fog.
  - **Both:** The sun at `(45, 24, 18)`, 26 degrees up, with saturation at 0.78.
  - **The close review:** A person chose "Teach lookdev zone moods" on 2026-11-03, so the 1, 5, and
    20 m review runs in
    `just lookdev --zone assets/zones/oakhallow/shape.ron --region "'the back wood'"`. That takes the
    zone's sun, exposure, and saturation, with the wood's own air from 12 m to 120 m at full
    strength. Without `--zone`, the scene keeps the default forest's cold air `0.42, 0.5, 0.53` from
    10 m to 85 m, which doesn't show this light. Only light and air change: the ground stays the
    default forest's, not the back wood's tint of `0.85, 0.8, 0.62`, so judge leaves against the
    zone views for how they sit on the wood's floor.
  - **The before images:** `just zone-view` captured 73 views under straw air on 2026-11-02, from the
    same `dressing.ron` and `shape.ron` as today's commit, byte for byte. They're in
    `C:\Users\scorl\AppData\Local\Temp\claude\D--Dev-ProjectDawnCore\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\oakhallow\gate5\plan\straw`,
    with `fps.txt`. A rerun with only the six model paths and the five stand-in colors changed gives
    the after.
- **Size in the world:** Unchanged, because these are the same shapes. The zone plants them with these
  scales:

  | Model | Unscaled | Scale | As planted |
  |---|---|---|---|
  | `TwistedTree_1` to `5` | 15.5 to 18.7 m tall, crowns 9.4 to 13.5 m wide | 0.9 to 1.2 | 14 to 22.5 m tall, crowns 8.5 to 16 m wide |
  | `Bush_Common` | 1.35 m tall, about 2 m wide | 0.8 to 1.4 | 1.1 to 1.9 m tall, 1.5 to 2.8 m wide |

- **Silhouette:** Exactly the kit's, with the same leaf shapes and alpha. Only color and brushwork
  inside the leaves change. It has to read as the same gnarled tree in green, from 5 m to the wood's
  fog, which ends at 120 m. Bushes have no solid radius, so a player can walk into one, and the art
  pipeline's review at 1, 5, and 20 m matters here.
- **Budget:**
  - **Triangles:** Unchanged. Twisted trees have 9,134 to 10,104, of which 2,344 to 3,022 are leaves,
    and the bush has 900.
  - **Texture:** One 1024 by 1024 PNG with alpha, the same as the leaf textures it sits beside, shared
    by all six models. There's no normal map, and bark stays `Bark_TwistedTree`.
  - **In the scene:** The dressing asks for 8 of each twisted tree and 60 bushes a hectare. Scatter
    plants about 28 twisted trees a hectare in all. The bush count hasn't been measured.
  - **Frame rate:** This art may add no cost. The wood's views already average 216, with 11 of 24
    under the 200 target. Leaf coverage has to stay the kit's, since that's the alpha overdraw.
- **Game module:** `world` owns it. The zone's models are data in
  `assets/zones/oakhallow/dressing.ron`, and `world`'s client code loads them. No code should change.
  Planting comes from the zone's seed and each stand's position in the list, not its model path, so
  changing the six paths in place doesn't move a tree.
- **Far shapes:** A person chose "Change them now" on 2026-11-03. The five twisted trees' stand-in
  colors, `(0.3, 0.13, 0.11)` today, change in the same edit, so the wood doesn't turn red past 160 m.
  Request 2 can still replace their shape. A stand-in is one flat color on a lit cone, read as sRGB, and
  isn't a texture's mean:

  | Stand | Leaf texture mean | Stand-in color |
  |---|---|---|
  | Common trees | `0.35, 0.49, 0.0` | `0.22, 0.3, 0.15` |
  | Twisted trees | `0.66, 0.09, 0.09` | `0.3, 0.13, 0.11` |

  The common trees' stand-in is about 0.63 of its texture's red and green, with blue added. So the new
  texture's raw mean would make the far twisted trees brighter than the far common ones, which works
  against "keep their weight", and the zone's gate 5 plan already finds far trees too bright. Pick the
  new value so the twisted stand-ins sit against `0.22, 0.3, 0.15` the way the new crowns sit against
  the common crowns, and check it in open views across the 160 m switch, such as `first_fell_west` and
  `main_town_west`.
- **Kit:** Forest biome, for Oakhallow. `docs/assets.md` keeps today's art in `assets/nature/` until a
  second biome arrives, so the files go there, and the recipe stays in `tools/art-bake/forest.json` and
  `forest.sh`.
- **Must not change:**
  - `TwistedTree_1` to `5`, `Bush_Common`, and `Leaves_TwistedTree_C`, which the default forest wears.
  - `crates/protocol/src/forest.rs`.
  - The art bible's images.
- **Recipe:** `art-bake leaves` multiplies brightness into the kit's texture and keeps its hue, so no
  prompt can turn it green. That's why the recipe's "single green" foliage came out red. Getting green
  needs a change to `tools/art-bake`, and every existing texture has to come out of the recipe the same
  as before. Each model's `.gltf` names its `.bin` and textures by relative path, so a new copy can be a
  small `.gltf` that shares the existing `.bin`.
- **Records:** The texture's prompt and seed go in `forest.json`, with a row in `assets/SOURCES.md`
  for it and for the new model copies.

## Decisions

Choices a person made, and why. Only a person adds to this list.

- **2026-11-02, which green:** "Own darker green": the common trees' green family, but deeper and less
  saturated, so twisted trees keep their weight in the wood.
- **2026-11-02, under which light:** "Straw", so the green is judged in the wood's air of
  `0.50, 0.44, 0.33`, with the sun at 26 degrees.
- **2026-11-03, the far shapes:** "Change them now", so the twisted trees' stand-ins turn green with
  this request, and request 2 can still replace their shape.
- **2026-11-03, gate 2:** "Gate 2 passes", on the existing captures, because size and silhouette don't
  change and these models have stood in the back wood since a29cf89.
- **2026-11-03, where the close review is done:** "Teach lookdev zone moods", so the review at 1, 5,
  and 20 m stays in `just lookdev`, under Oakhallow's straw air.
- **2026-11-03, gate 1:** "Gate 1 passes".
- **2026-11-03, which candidate:** "g3, the deepest", recipe color `62, 80, 16`.
- **2026-11-03, gate 3:** "Gate 3 passes".

## Gate log

Add one entry per job, and never edit an old one.

### Gate 1: art-brief, 2026-11-02

- **Result:** Needs decision
- **Evidence:** Sizes, triangles, and materials were read from the `.gltf` files in `assets/nature/`.
  Leaf colors were sampled from every sixth pixel of each texture. Scales and densities are from
  `assets/zones/oakhallow/dressing.ron`. The share of the wood and the frame rates are from the zone
  brief's gate 5 plan. Nothing was rendered for this brief.
- **Notes:** No green exists yet, and no art or code changed. Gate 4's cook step isn't built, so
  `art-integration` will stop there, as the art pipeline says.

For a person to decide:

1. **Which green?** It could match the common trees, at hue 77, so the wood reads as one color. Or it
   could be its own green, so twisted trees stay a distinct shape in the wood. Both kit greens have no
   blue at all, so neither is clearly the bible's "muted", and the zone's mood takes saturation down
   to 0.78. This brief doesn't choose.
2. **Under which light is it judged?** The wood's mood is still undecided between today's cold air and
   the warm air trials, and fog color will change how any green reads. Settle the mood first, or judge
   the green under both.
3. **Do the far shapes change with it?** Past their 160 m reach, twisted trees are drawn as stand-ins,
   and the dressing colors those red, `(0.3, 0.13, 0.11)`. New models alone leave red shapes in any
   view longer than that, such as from the fells. It's one value in five lines of data, but request 2,
   the far tree, also covers those shapes. It could change here, to match the new green, or wait for
   request 2.
4. **Does gate 2 need a new blockout?** Size and silhouette don't change, and these shapes have been
   in this dressing since a29cf89. A person could pass gate 2 on the existing captures, or ask for one.

### Gate 1: art-brief, 2026-11-03

- **Result:** Needs decision
- **Evidence:** A rerun after the four decisions above. Hue, saturation, and value come from the leaf
  means measured on 2026-11-02. The light is from `assets/zones/oakhallow/dressing.ron` and
  `crates/world/src/dressing.rs`, which blends the wood's air in over `air_depth`. That `just lookdev`
  uses the default forest's mood is from `crates/client/examples/lookdev.rs`, which calls
  `world_plugin`, and `FOREST_MOOD` in `crates/client/src/look.rs`. Stand-in colors are from
  `dressing.ron`, and `crates/world/src/client/dressing.rs` draws them as sRGB vertex colors. The straw
  captures' `dressing.ron` and `shape.ron` were compared with the committed files, and match. Nothing
  was rendered for this entry.
- **Notes:** The brief gained Color, Light, and Far shapes requirements, and the Oakhallow line from the
  bible. The Game module bullet said the stand-ins take the new texture's mean color. That's now under
  Far shapes, which shows why the raw mean would make them too bright. No art, data, or code changed.
  Gate 2 passed by a person's decision, so `art-integration` goes on to gate 3, and still stops at
  gate 4, because the cook step isn't built.

For a person to decide:

1. **Where is the close review done?** The art pipeline's review at 1, 5, and 20 m uses `just lookdev`,
   which can't show straw air. It could be done in the real game alone, with `just dev-zone`, or
   `lookdev` could first learn to take a zone's mood, which is a change to an example, not to `world`.

### Gate 1: art-brief, 2026-11-03, after lookdev learned zone moods

- **Result:** Needs decision
- **Evidence:** A rerun after the decision "Teach lookdev zone moods". The `--zone` and `--region`
  options were read in `crates/client/examples/lookdev.rs`, uncommitted, which loads the zone and
  takes `ZoneDressing::mood_in` from `crates/world/src/dressing.rs`. That keeps the zone's mood and
  swaps in the named region's air, and its unit tests cover a region with its own air, one without,
  and an unknown name. `Mood::from` in `crates/world/src/client/mood.rs` carries the air's color,
  start, and end into the fog. The region name and values were checked against
  `assets/zones/oakhallow/dressing.ron`. The command is documented under "Look development scene" in
  `docs/art-pipeline.md`. Nothing was run or rendered for this entry.
- **Notes:** The Light requirement's "Not `just lookdev`" bullet became "The close review", with the
  command to use and what it leaves out. Nothing else in the brief changed, and no art, data, or code
  changed here. The lookdev change isn't committed yet. Gate 2 already passed by a person's decision,
  so `art-integration` goes on to gate 3, and still stops at gate 4, because the cook step isn't built.

For a person to decide:

1. **Does gate 1 pass?** Every question this brief raised has a decision. The one known gap is that
   lookdev's ground is the default forest's, so how the new green sits on the back wood's floor is
   only seen in `just zone-view` and `just dev-zone`.

### Gate 3: art-source, 2026-11-03

- **Result:** Needs decision
- **Evidence:** No library search, because the brief asks for a recolor of the kit's own leaves.
  No new image was generated either: each candidate is `Leaves_TwistedTree_C` from the kit's
  commit `b6d73c1`, with the forest's existing `foliage` brushwork (SDXL 1.0, seed 53, in
  `forest.json`) baked in by `art-bake leaves`, which now takes an optional color. The old and new
  `art-bake` were run on the same inputs, and all 17 outputs of today's recipe came out byte for byte
  the same as each other and as the committed files. `forest.sh` ran end to end and changed no tracked
  file, and with a color set it baked the same bytes as that candidate. Each candidate's alpha matches
  `Leaves_TwistedTree_C` in every pixel. Means are of every pixel with alpha. Each candidate was shown on
  all five twisted trees and the bush, beside `CommonTree_1`, at 1, 5, and 20 m in sun and shadow, in
  `lookdev --zone assets/zones/oakhallow/shape.ron --region "the back wood"`, 42 views per candidate
  and for the red before. On-screen colors are from pixels that changed from the before.
- **Candidates:** All are 1024 by 1024 RGBA PNGs, 287 to 336 KB, the same as the leaf textures beside
  them. The licence is the kit's CC0 with the SDXL CreativeML Open RAIL++-M brushwork, like
  `Leaves_TwistedTree_C` in `assets/SOURCES.md`. The color is `recolored_leaves` in `forest.json`.

  | Candidate | Color in recipe | Texture mean | H, S, V | On screen, twisted crown at 20 m, sun | Fit |
  |---|---|---|---|---|---|
  | g1 | 77, 102, 15 | 80, 107, 14 | 77, 87%, 42% | H 58 to 60, V 29 to 32% | Closest to the family on screen, and the least yellow. The most saturated. |
  | g2 | 74, 92, 28 | 77, 96, 28 | 77, 71%, 38% | H 52 to 54, V 28 to 32% | Mid value, muted. Turns olive in straw light. |
  | g3 | 62, 80, 16 | 64, 84, 15 | 77, 82%, 33% | H 52 to 54, V 25 to 29% | The deepest, with the most weight. Nearly as dark as the pines. |
  | g4 | 89, 107, 43 | 93, 113, 44 | 77, 61%, 44% | H 52 to 53, V 31 to 35% | The most muted and the lightest. Reads as sage or khaki in straw light. |

  `CommonTree_1`'s crown in the same frames is H 66 to 70, S 41%, V 31 to 37%.
- **Notes:**
  - The straw light pulls every candidate toward yellow on screen. The textures sit at hue 77, but render
    at 50 to 66, against 66 to 70 for the common crowns. All four render darker than the common crowns,
    so twisted trees keep their weight.
  - Lookdev frames a twisted tree's trunk at 1 and 5 m, so only the bush shows leaves up close.
  - `just lookdev --region "the back wood"` fails, because the justfile's `{{args}}` drops the quotes,
    and lookdev gets a region called "the". These captures ran the same `cargo run -p client --example
    lookdev` that `just lookdev` runs, with the region as one argument.
  - Lookdev reads `ClientConfig::dev_default()`, which ignores `DAWN_ASSET_FOLDER`. So the candidate
    models and textures were copied into `assets/nature/` as untracked files for the captures, and
    removed after.
  - `tools/art-bake/src/main.rs` already wasn't rustfmt-clean, and clippy warns on `triplanar`. Neither
    was changed here, so the byte comparison stays valid.
  - Not done, because no green is picked: the six model copies, the `assets/SOURCES.md` rows,
    `dressing.ron`, and a `just zone-view` after. Stand-in colors to try with each pick, scaling the
    common trees' `0.22, 0.3, 0.15` by the candidate's saturation and value against the family, are
    g1 `0.2, 0.26, 0.15`, g2 `0.19, 0.23, 0.15`, g3 `0.16, 0.2, 0.12`, and g4 `0.23, 0.27, 0.19`. They're
    unchecked across the 160 m switch.
  - Candidates, captures, and side-by-side sheets are outside the repository, in
    `C:\Users\scorl\AppData\Local\Temp\claude\D--Dev-ProjectDawnCore\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\green-crowns`,
    under `candidates`, `lookdev`, and `sheets`.

For a person to decide:

1. **Which green?** g1, g2, g3, or g4, or a new color between them. The pick goes in `color` in
   `forest.json`, and the other candidates come out.

### Gate 3: art-source, 2026-11-03, after the pick

- **Result:** Passed
- **Evidence:** A rerun after the decision "g3, the deepest". Nothing was downloaded, because the pick
  is a recolor of the kit's own leaves. `color` in `tools/art-bake/forest.json` is now `62, 80, 16`,
  and the other candidates came out of the recipe. `forest.sh` ran end to end into a new, empty work
  folder, through ComfyUI, with SDXL 1.0 and the `foliage` brushwork's seed 53. Its five generated
  textures came out byte for byte the same as the gate 3 run's. Every file in `assets/` was hashed
  before and after: the 17 outputs of the existing recipe, and every other file, are byte for byte the
  same, and the only new file from the recipe is `assets/nature/textures/Leaves_TwistedTree_Green.png`.
  That texture is byte for byte the g3 candidate, so its alpha matches `Leaves_TwistedTree_C` in every
  pixel, as gate 3 measured. It's a 1024 by 1024 RGBA PNG of 287 KB, and its mean over every pixel
  with alpha is `64, 84, 15`, or H 77, S 82%, V 33%. The six copies were captured at 1, 5, and 20 m in
  sun and shadow beside `CommonTree_1`, in `cargo run -p client --example lookdev -- --zone
  assets/zones/oakhallow/shape.ron --region "the back wood"`, straight from `assets/`, and all 42
  views are byte for byte the g3 candidate's captures. One 20 m view was looked at, and shows green
  crowns on the twisted bark.
- **What's in `assets/`:**
  - `nature/textures/Leaves_TwistedTree_Green.png`, baked by the recipe.
  - `nature/TwistedTree_1_Green.gltf` to `TwistedTree_5_Green.gltf` and `nature/Bush_Common_Green.gltf`,
    2 KB or less each. Each is its original `.gltf` with one image's name and path changed to
    `Leaves_TwistedTree_Green`, and still names the original's `.bin`, `Bark_TwistedTree`, and
    `Bark_TwistedTree_Normal`. Triangles, sizes, and leaf coverage are the originals'.
  - Two rows in `assets/SOURCES.md`, for the texture and the copies.
- **Notes:**
  - Nothing that the zone uses changed. `dressing.ron`, the original models, `Leaves_TwistedTree_C`,
    `crates/protocol/src/forest.rs`, and the bible's images are untouched. Swapping the six model paths
    and the five stand-in colors, and the `just zone-view` after, are gate 5's. The stand-in color to
    try for g3 is `0.16, 0.2, 0.12`, still unchecked across the 160 m switch.
  - Like every leaf texture in the kit, the new one carries color only, with no normal map. The bark's
    normal map is the kit's, as in the originals.
  - `just check` and `just test` pass, 484 tests. `just coverage` wasn't run, because no code changed.
  - The run's logs, hashes, and captures are outside the repository, in
    `C:\Users\scorl\AppData\Local\Temp\claude\D--Dev-ProjectDawnCore\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\green-crowns\final`.
  - Nothing is committed.

### Gate 4: art-cook, 2026-11-03

- **Result:** Passed
- **Evidence:** `just cook --fresh`, because the cook's example was newer than the last cook, reported
  "Cooked 33 textures and 42 models: 0 blocking, 0 warnings", with no other warning or error in its
  log. The cooked files in `imported_assets/Default/nature/` were read directly:
  - `textures/Leaves_TwistedTree_Green.png` is a KTX2 file of 350,509 bytes. Its header gives format
    146, BC7 sRGB, at 1024 by 1024, with 11 mipmap levels down to 1 by 1 and Zstandard supercompression.
    Every level's unpacked size is exactly the BC7 block count for its size. Its `.meta` loads it as
    KTX2 with `is_srgb: true`, the same as `Leaves_TwistedTree_C`'s, so it's cooked as color.
  - The bark it's worn with is cooked the same way, with 11 levels each: `Bark_TwistedTree` as BC7 sRGB,
    and `Bark_TwistedTree_Normal` as format 141, BC5, with `is_srgb: false`.
  - The six `*_Green.gltf` copies are byte for byte their sources in `assets/nature/`, with
    `GltfLoader` `.meta` files, and every `.bin` and texture they name exists in the cooked folder.
  - The six copies and `CommonTree_1` were captured from the cooked files at 1, 5, and 20 m in sun and
    shadow, with `cargo run -p client --example lookdev -- --zone assets/zones/oakhallow/shape.ron
    --region "the back wood"`, and compared with gate 3's captures of the same views from the source
    files. In all 42, the changed pixels' mean color moved by 2 levels at most, and the mean change was
    1.2 to 4.7 levels. The 20 m view of `TwistedTree_3_Green` and the 1 m view of the bush were looked
    at: the crowns are the same green with the same leaf coverage, and the brushwork is slightly
    softer at 20 m.
- **Notes:**
  - Every view changed, including `CommonTree_1` and the ground, by about the same amount, so the
    change comes from compression and mipmaps across the whole scene, not from this asset. Single
    pixels changed by up to 142 levels, at leaf and shadow edges.
  - The licence rule passes the six copies through the kit's `nature/` row in `assets/SOURCES.md`, not
    their own. Their row names `TwistedTree_1_Green` "to" `TwistedTree_5_Green`, and the cook doesn't
    read ranges, so 2 to 4 aren't named. That's not a failure, because the kit's row covers them, and
    nothing was changed.
  - No other asset had a finding. Nothing in `assets/` or the working tree changed, and no fix or
    recipe was needed.
  - The cook's log, the captures, and the comparison are outside the repository, in
    `C:\Users\scorl\AppData\Local\Temp\claude\D--Dev-ProjectDawnCore\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\green-crowns`,
    as `cook.log` and under `gate4`.
  - Nothing is committed.
