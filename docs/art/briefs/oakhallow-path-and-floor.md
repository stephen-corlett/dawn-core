# Art brief: oakhallow-path-and-floor

See [the art pipeline](../../art-pipeline.md).

## Request

Request 18 in [the zone brief](../../world/zones/oakhallow.md): "Dirt path and forest floor", so that
"the path reads as man-made, and the floor as grassy, pebbly, and weedy". Forest biome, "two tiling
ground textures, about 8 m a tile", seen from "underfoot to the fog".

It comes from a person's note on 2026-11-03: "The "road" texture needs to be more different from the
forest floor. The road should be a brown dirt, man-made path. The forest floor should look like a
grassy/pebbly/weedy forest."

## Purpose

The path is how a new player finds the way out of the back wood. It runs 726 m in one straight leg from
the swineherd's home to the first fell, and the wood hides anything far, so the ground has to show the
way. The floor is everything else underfoot. Shrubs and tall grass were thinned on 2026-11-04, so the
floor now carries more of the wood's look.

A player sees both all the time. The game camera sits 6.5 m behind the character and about 2.6 m up, and
the wood's fog ends the view at 120 m.

Today both are `assets/ground/Painted_Ground_Color.jpg`, tinted by the region's `ground` and `path`
colors in `dressing.ron`:

| Surface | Mean color | Hue, saturation, value |
|---|---|---|
| The texture, untinted | 83, 97, 48 | 78, 51%, 38% |
| Floor, tint `0.85, 0.8, 0.62` | 71, 77, 27 | 68, 65%, 30% |
| Path, tint `1.0, 0.8, 0.62` | 85, 77, 27 | 52, 68%, 33% |

The two tints are 7.3 apart as a color difference (CIE76 Lab, where about 2 is just visible side by
side). Light and fog shrink that on screen. In today's `as_spawned.png`:

| Distance past the player | Path | Floor beside it | Difference |
|---|---|---|---|
| 22 to 27 m | 97, 83, 62 | 94, 83, 61 | 1.5 |
| 27 to 33 m | 101, 87, 66 | 96, 85, 64 | 1.7 |

Two patches of the same path tint, nearer in the same view, differ by 2.1 to 4.4 from the texture's own
mottling. So the path is fainter than the noise in the ground it's painted on.

## Requirements

- **Bible:** [The art bible](../bible.md):
  - **Large shapes in textures:** "Tiling textures can't contain big features, because they'd visibly
    repeat."
  - **Surfaces:** "Soft blended brushwork with no ink outlines. Small painted marks are fine, and scan
    noise isn't."
  - **Materials:** "Generated textures carry color only, with no normal map."
  - **Values:** "Keep textures neutral, so that lighting and fog carry the mood."
  - **The forest:** "Greens are muted, with warm earth."
  - **Off style:** The photo-scanned ground and the outlined cartoon ground are both rejected examples
    of this exact surface.
- **What each reads as:**
  - **Dirt path:** Brown, packed, trodden earth, with small stones pressed in and almost no green. The
    texture lies in world directions and can't turn with the path, so it can't hold ruts or footprints
    that run along it. "Man-made" has to come from bare packed earth, a steady width, and a clear edge.
  - **Forest floor:** Short grass and small weeds over earth, with scattered pebbles. Greener than the
    path, with no flowers and nothing bright, because nothing scattered may lure a player.
- **Telling them apart:**
  - **Target, proposed here:** A difference of at least 10 on screen at 5 and 20 m, in sun and in
    shadow, measured like the table above. That's over twice today's mottling.
  - **Use value as well as hue:** The straw light pulls colors toward yellow. The floor's texture has a
    hue of 68 and reaches the screen at 40, beside a path at 36.
- **Size in the world:** 8 m a tile, as today. The path is 8 m wide today, which is question 1.
- **Detail size:** An 8 m tile at 1024 pixels gives 128 pixels a meter, so a 3 cm pebble is 4 pixels and
  a 10 cm one is 13. Keep single marks under about 25 cm, the size of today's biggest leaves.
- **Repeats:** Today's texture has 1 m patches up to 6.3 from its mean color, and its 8 m repeat shows as
  a grid on the valley floor in `oak_hill_south_side_south.png`. Both new textures need flatter broad
  patches than that. Today's pale flecks are under 1% of the texture and still catch the eye, so pebbles
  should be duller and closer to the ground's value.
- **Budget:**
  - **Textures:** Two 1024 by 1024 color JPGs, about 270 KB each, as today's is. No normal map, which
    zone ground already ignores. `Painted_Ground_Roughness` can be shared.
  - **Triangles:** None added by the textures. The ground code's cost is under
    [What the ground code needs](#what-the-ground-code-needs).
  - **Frame rate:** At least 200 on average. The wood's views averaged 276 on 2026-11-04, with a worst of
    221, so the worst view can lose about 0.47 ms a frame. Ground fills much of every view, so
    measure the wood's views before and after on an idle machine.
- **Tints:** The region's `ground` and `path` colors multiply the texture, so today's tints would darken
  and yellow the new art. Set them to white, or near it, once each surface has its own texture.
- **Light:** Judged in the back wood's straw air, `0.50, 0.44, 0.33` from 12 to 120 m, with the sun 26
  degrees up and saturation at 0.78.
- **Game module:** `world` owns the ground. `client` supplies the texture paths and widths.
- **Kit:** Forest biome. Files go in `assets/ground/`, because `docs/assets.md` keeps today's art there
  until a second biome arrives. Names end in `_Color`, such as `Painted_Dirt_Path_Color.jpg` and
  `Painted_Forest_Floor_Color.jpg`, so the cook treats them as color.
- **Recipe:**
  - **Entries:** Two in `textures` in `tools/art-bake/forest.json`, for local ComfyUI with SDXL, plus a
    `recompress` line for each in `forest.sh`.
  - **Negative prompt:** Every texture shares one, and it lists "objects", "noise", and "grain", which
    may suppress pebbles. That's untested. Changing the shared line would change existing textures, so
    a different negative needs a per-texture option in `generate.py`.
  - **Records:** A row for each in `assets/SOURCES.md`. The cook blocks a texture with no row, over 2048
    pixels, or missing mipmaps.
- **Must not change:**
  - `Painted_Ground_Color.jpg`, the default forest's ground, and the bible's images. The default forest
    and zones share `ground_material` in `crates/world/src/client/ground.rs`.
  - Every existing output of the recipe, byte for byte.
  - A blockout zone, which has no texture and stays grey.

### What the ground code needs

New textures alone can't meet this request. Every ground tile wears one `StandardMaterial`, which has one
base color texture, and `tile_mesh` in `crates/world/src/client/zone_ground.rs` only picks a tint for each
vertex.

What it has to do:

- **Own textures:** Routes and the wood's floor each wear their own texture.
- **A natural edge:** The edge wanders and breaks up over about 0.5 to 1 m, with no straight cut or
  zigzag. Today each vertex is either path or floor, and vertices are 1 m apart near the camera and 2 m
  apart from about 95 m, so the edge follows that grid.
- **Room for the edge:** Nothing is planted within 5 m of the route's middle, and the path reaches 4 m, so
  the edge has 1 m to wander before undergrowth stands on dirt. Around the home it's the wrong way
  round: dirt reaches 20 m, and planting starts at 18 m.
- **The wood's outline:** The floor also needs a soft edge where the back wood ends, because the ground
  past it keeps `Painted_Ground_Color`. That makes three textures in the zone, not two.
- **Far tiles:** The path stays visible to the fog, and doesn't jump as tiles swap detail.
- **Both callers:** `crates/client/src/look.rs` and `crates/world/examples/zone_view.rs` each hold a copy
  of the ground settings. Change both, or captures won't show the game.

| Option | Edge | Cost | Risk |
|---|---|---|---|
| A. One material that blends the textures, by extending `StandardMaterial` | Per pixel, so it can be ragged at any distance. Also covers the wood's outline | One or two more texture reads per ground pixel. No extra meshes or draw calls. Needs a shader, and the repository has none today | The shader needs checking at every Bevy upgrade |
| B. A strip of mesh laid over the ground along each route | Soft, by fading the strip's sides. Its texture could follow the path, so ruts become possible | No custom shader. Extra meshes, and see-through pixels drawn over the ground | Has to match ground that changes detail as the player moves, or it flickers and sinks. Doesn't solve the wood's outline |
| C. Split each tile's triangles between two or three plain materials | Follows the 1 to 2 m grid | The least code. Up to three draw calls for a tile, where there's one today | Fails the natural edge |

I recommend A, because it's the only one that gives both edges. No option's frame rate has been measured.

### How it gets reviewed

`just lookdev` can't show this. Its ground is always the default forest's, and its close views frame
models. `just zone-view` has no close ground views either. So:

- **At 1, 5, and 20 m:** Run `just zone-view` on a copy of Oakhallow, kept outside the repository, with
  nine small markers as sites: on the path, on its edge, and on the floor, each seen from 1, 5, and 20 m.
  It uses the real ground code, straw air, and planting, and needs no code change. A script that writes
  that copy exists but hasn't been run: `make-review-zone.js`, listed in the gate log.
- **Sun and shadow:** The markers have to include a spot in tree shade, because this has no shade wall
  like `lookdev`'s.
- **In place:** The normal `just zone-view` before and after, from the same commit. The views that matter
  most are `as_spawned`, the home's, and each back wood site's.
- **In motion:** A walk from the home to the first fell in `just dev-zone`, for shimmer, repeats, and
  tiles swapping.

A ground option in `lookdev` would add controlled sun and shade, but it's more code and can't show the
path's edge.

## Decisions

Choices a person made, and why. Only a person adds to this list.

- **2026-11-03, the path and the forest floor:** "The "road" texture needs to be more different from the
  forest floor. The road should be a brown dirt, man-made path. The forest floor should look like a
  grassy/pebbly/weedy forest."

## Gate log

Add one entry per job, and never edit an old one.

### Gate 1: art-brief, 2026-12-21

- **Result:** Needs decision
- **Evidence:** Nothing was built, run, or rendered for this entry, because the machine was in use.
  - **Captures:** 56 views of today's zone from an interrupted `just zone-view`, in
    `C:\Users\scorl\AppData\Local\Temp\claude\525b04d42617ca4d\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\ground\before`.
  - **Scripts:** `measure.py`, `pick.py`, `tint.py`, and `make-review-zone.js`, in the `ground` folder
    above that one.
  - **On-screen colors:** Averages from `as_spawned.png`. `pick.py` places the path by the camera's
    position and assumes level ground, which the home is, so distances are approximate.
  - **Code and data:** Sizes and distances are from `zone_ground.rs`, `look.rs`, `zone_view.rs`, and
    Oakhallow's `shape.ron` and `dressing.ron`.
- **Not measured:**
  - The path away from the home. The run stopped before the back wood's site views, so no capture shows
    the path deeper in the wood, or its edge up close.
  - The floor close to the camera, and either surface in shadow.
  - The frame rate of any ground option.
- **Notes:**
  - **Take a new frame rate baseline:** The home's views in this capture ran at 113 to 158 frames per
    second, not the 221 and up of 2026-11-04. The machine may have been busy, and the cause wasn't
    checked. The 276 and 221 are from the request. The zone brief only records "over 200 fps".
  - **Order of work:** The ground code can go first, at gate 2, with two flat colors in place of the
    textures. That proves the width, edge, and frame rate before any art is generated.
  - No code, art, or other document changed.

For a person to decide:

1. **How wide is the path?** It's 8 m today, which is a cart road's width. About 4 m would read more as a
   worn footpath in a close wood, and leaves a grassy strip before the undergrowth.
2. **What's the ground at the swineherd's home?** Today the path's color fills a 40 m circle there, so a
   new player would start on a wide disc of bare dirt. It could stay as a farmyard, shrink to a small
   yard by the house, or go, leaving only the path. The code draws the same circle at every named place.
3. **Does the dirt path carry on past the wood?** The same route runs on over the fells to the town. Dirt
   all the way keeps one clear road. Stopping at the wood's edge leaves the fells for their own dressing,
   but the path would change where the player steps out. I'd carry it on.
4. **Is a shader in `world` all right?** Option A needs the project's first one. Without it, the choice is
   B, with a harder build and no soft edge at the wood's outline, or C, with a stepped edge.
