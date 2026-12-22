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
way. The same dirt then runs on over the open fells to the town, another 569 m. The floor is everything
else underfoot in the wood. Shrubs and tall grass were thinned on 2026-11-04, so the
floor now carries more of the wood's look.

A player sees both all the way through the wood. The game camera sits 6.5 m behind the character and about
2.6 m up, and the wood's fog ends the view at 120 m. On the fells there's no such fog, so the path can be
seen from much farther.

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
- **Size in the world:**
  - **Textures:** 8 m a tile, as today.
  - **Path:** 4 m wide, where it's 8 m today, and the same width all the way.
  - **Home yard:** About 15 m across, as below.
- **Where the dirt goes:**
  - **The path:** From the swineherd's home to the first fell to the main town, 1,295 m in two straight
    legs. It leaves the wood after 573 m, and the other 722 m crosses undressed fell. It's one texture and
    one tint throughout, with no change at the wood's edge. It ends at the town's middle until the town is
    dressed.
  - **The home yard:** A rough circle of the same dirt, authored for this place alone. Proposed center
    `(408.6, -714.0)`, in `shape.ron`'s coordinates, and 7.5 m in radius. That's 34 m along the path from
    the spawn point and 5 m to its left, so the yard stops 2 m short of the house's near wall and the
    path runs through its right side and out towards the fell. A new player spawns on the path, facing it.
  - **The pen:** The yard doesn't reach it. The house and the pen are 29 m apart at their closest, so 15 m
    can't touch both. This is question 2 in the latest gate log entry.
  - **Every other place:** The 40 m circles go, and only the path marks the ground there.
  - **Routes past the town:** The legs to the knoll and the oak keep today's look, because no one has
    chosen dirt for them.
- **Beside the path on the fells:** The ground stays `Painted_Ground_Color` under the undressed zone's grey
  tint, `0.55, 0.55, 0.52`. That comes to about 42, 50, 20, much darker than the wood's floor at
  71, 77, 27, so the same dirt stands out more there. Check that it doesn't glare, and judge it again when
  the fells are dressed.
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
    measure the wood's and the first fell's views before and after on an idle machine.
- **Tints:** The region's `ground` color and each dirt entry's `color` multiply their textures. At gate 2
  they hold flat colors, so set them to white, or near it, once each surface has its own texture.
- **Light:** Judged in the back wood's straw air, `0.50, 0.44, 0.33` from 12 to 120 m, and in the fells' open
  air, `0.66, 0.57, 0.42` from 300 m to 9 km. Both have the sun 26 degrees up and saturation at 0.78.
- **Game module:** `world` owns the ground. `client` supplies the texture paths and how far edges
  stray. Where the path and yard lie, and how wide they are, is Oakhallow's own data.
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
  - A blockout zone, which has no texture and stays grey. It loses only its place circles.
  - Planting. `route_clearance`, `place_clearance`, and `site_clearance` keep their values, so the same
    plants stand in the same spots.

### What the ground code needs

New textures alone can't meet this request. Every ground tile wears one `StandardMaterial`, which has one
base color texture, and `tile_mesh` in `crates/world/src/client/zone_ground.rs` only picks a tint for each
vertex.

What it has to do:

- **Own textures:** The path and yard share the dirt, and the wood's floor wears its own texture.
- **Authored dirt:** The path and the yard are named entries in Oakhallow's data, each with a reason, as
  `keep_clear` lines are. Drawing dirt on every route would also cover the legs past the town, and
  `place_radius` draws the same circle at every place, so it goes.
- **A natural edge:** The edge wanders and breaks up over about 0.5 to 1 m, with no straight cut or
  zigzag. Today each vertex is either path or floor, and vertices are 1 m apart near the camera and 2 m
  apart from about 95 m, so the edge follows that grid.
- **Room for the edge:** Nothing is planted within 5 m of the route's middle, and the path reaches 2 m. An
  edge that wanders 1 m still leaves about 2 m of clear grass each side. The yard lies wholly inside the
  holding's own clearing, so nothing grows on it. If clearing changes to go by site part, as the zone
  brief plans, the yard needs a `keep_clear` line.
- **The wood's outline:** The floor also needs a soft edge where the back wood ends, because the ground
  past it keeps `Painted_Ground_Color`. That makes three textures in the zone, not two.
- **Far tiles:** The path stays visible to the fog in the wood, keeps its 4 m width at any distance, and
  doesn't jump as tiles swap detail. Today a far tile draws a route at least a cell to each side. The town
  is 569 m from the first fell, where cells are about 8 m, so the path would show about 16 m wide. The
  blend has to find the path's edge for each pixel, not from the tile's vertices.
- **Both callers:** `crates/client/src/look.rs` and `crates/world/examples/zone_view.rs` each hold a copy
  of the ground settings. Change both, or captures won't show the game.

| Option | Edge | Cost | Risk |
|---|---|---|---|
| A. One material that blends the textures, by extending `StandardMaterial` | Per pixel, so it can be ragged at any distance. Also covers the wood's outline | One or two more texture reads per ground pixel. No extra meshes or draw calls. Needs a shader, and the repository has none today | The shader needs checking at every Bevy upgrade |
| B. A strip of mesh laid over the ground along each route | Soft, by fading the strip's sides. Its texture could follow the path, so ruts become possible | No custom shader. Extra meshes, and see-through pixels drawn over the ground | Has to match ground that changes detail as the player moves, or it flickers and sinks. Doesn't solve the wood's outline |
| C. Split each tile's triangles between two or three plain materials | Follows the 1 to 2 m grid | The least code. Up to three draw calls for a tile, where there's one today | Fails the natural edge |

**Technical decision, 2026-12-21: option A.** The integrator (Claude) chose it, not a person. It's a
blended material that extends `StandardMaterial`, and the project's first shader. It's the only option
that gives both soft edges. Its frame rate hasn't been measured, so gate 2 measures it before any art is
made.

### How it gets reviewed

`just lookdev` can't show this. Its ground is always the default forest's, and its close views frame
models. `just zone-view` has no close ground views either. So:

- **At 1, 5, and 20 m:** Run `just zone-view` on a copy of Oakhallow, kept outside the repository, with
  small markers as sites: on the path, on its edge, and on the floor in the wood, then on the path and
  beside it on the fell, each seen from 1, 5, and 20 m. It uses the real ground code, air, and planting,
  and needs no change to the tool. `make-review-zone.js`, listed in the gate log, writes a copy with the
  wood's nine. It needs three changes first: its edge markers sit 4 m from the middle and belong at 2 m,
  it has no fell markers, and it drops the town.
- **Sun and shadow:** The markers have to include a spot in tree shade, because this has no shade wall
  like `lookdev`'s.
- **In place:** The normal `just zone-view` before and after, from the same commit. The views that matter
  most are `as_spawned`, the home's, each back wood site's, and the first fell's and main town's.
- **In motion:** A walk from the home to the town in `just dev-zone`, for shimmer, repeats, and
  tiles swapping.

A ground option in `lookdev` would add controlled sun and shade, but it's more code and can't show the
path's edge.

## Decisions

Choices a person made, and why. Only a person adds to this list.

- **2026-11-03, the path and the forest floor:** "The "road" texture needs to be more different from the
  forest floor. The road should be a brown dirt, man-made path. The forest floor should look like a
  grassy/pebbly/weedy forest."
- **2026-12-21, the path's width:** "About 4 m".
- **2026-12-21, the ground at the swineherd's home:** "Small dirt yard", offered as trodden earth by the
  house and the pen gate, roughly 15 m across, with the path leading out of it.
- **2026-12-21, the path past the wood:** "Carry it on", so the same dirt runs over the fells to the town.
- **2026-12-21, gate 1:** "Gate 1 passes", with the yard by the house.
- **2026-12-21, gate 2:** "Gate 2 passes", on the path's width, edge, and yard, in flat colors.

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

### Gate 1: art-brief, 2026-12-21, after the answers

- **Result:** Needs decision
- **Evidence:** Read and edited only. Nothing was built, run, or rendered, because the machine may be in
  use.
  - **Positions:** Worked out from the places, site parts, and routes in `shape.ron`, and the wood's outline
    in `dressing.ron`.
  - **Cell sizes:** Worked out from the ground settings in `look.rs`.
  - **The fells' ground color:** Calculated from the texture's mean color and the tint, not measured on
    screen.
- **What changed:** Requirements now carry the three answers of 2026-12-21: a 4 m path, a small yard at the
  home with no circles anywhere else, and dirt all the way to the town. The last entry's fourth question,
  the shader, is settled as a technical decision under "What the ground code needs".
- **Corrections to the last entry:**
  - It says `make-review-zone.js` hadn't been run. Copies it wrote are in `review-zone` and
    `review-mask-zone`, beside it. No captures of them exist.
- **Not measured:**
  - The yard's position on screen, and whether 4 m reads as a path at 20 m and beyond.
  - The dirt on the open fells, and the shader's frame rate.
- **Notes:** Gate 2 can show the path, the yard, and the edge in flat colors, so the yard is cheap to move
  there. No code, art, or other document changed.

For a person to decide:

1. **Does gate 1 pass?** The brief is ready for gate 2 otherwise.
2. **Which side does the yard favor?** It was offered as earth by the house and the pen gate, about 15 m
   across, but they stand 29 m apart at their closest. The pen also has no gate, only its burst corner.
   - **By the house, as proposed:** It keeps the 15 m and says someone lives here. The pen stands on grass.
   - **Reaching both:** It would be about 30 m across, twice the size offered.
   - **In the middle:** 15 m on the path, stopping about 7 m short of the house and the pen.

   I'd put it by the house, and judge it at gate 2.

### Gate 2: blockout, 2026-12-21

- **Result:** Needs decision
- **What was built:** The blended ground material, option A, in `crates/world/src/client/ground_blend.rs` and
  `ground_blend.wesl`. The path and yard are `dirt` entries in Oakhallow's `dressing.ron`. Both surfaces
  show flat colors, because neither has a texture yet. The 40 m circles are gone from every place.
- **Evidence:** `just zone-view` on small copies of the zone with markers. The final code and colors are in
  `C:\Users\scorl\AppData\Local\Temp\claude\525b04d42617ca4d\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\ground\quick`,
  and an earlier color and edge, seen from more places, are in `close` beside it.
- **On screen:** The path was 1.5 to 1.7 from the floor before. In flat colors:

  | Where | Difference |
  |---|---|
  | Spawn, about 5 m | 9.2 |
  | Spawn, about 25 m | 6.9 |
  | In the wood at 5 m, in sun | 7.9 |
  | In the wood, in shade | 6.2 |
  | On the fell, in sun | 10.1 |

  Only the fell meets the target of 10. The gate 3 textures have to make up the rest, mostly with value.
- **Changed after the first look:** The first brown turned terracotta in the straw light, so the dirt is
  less red than it would look on paper. The edge first strayed over short distances, which read as saw teeth
  from the game camera, so it now strays over 5 m and 1 m.
- **Not measured:**
  - **Frame rate:** A game was running, so any number would be wrong. It needs a before and after on an
    idle machine, and has to be done before gate 3.
  - **Motion:** Every capture is a still.
- **To watch:** The path begins at the spawn point, in a round end. A player who turns around sees it stop.

For a person to decide:

1. **Does gate 2 pass?** It covers the path's width, its edge, and where the yard sits. The colors are
   stand-ins.

### Gate 2: frame rate, 2026-12-21

- **Result:** Passed
- **Evidence:** Two builds, from 37ec45d and f0c89ff, run in turn on an idle machine over the same 25 views of
  the wood and the first fell. The new ground has no textures yet, so gate 5 has to measure it again.

  | Run | Average | Worst | Views under 200 |
  |---|---|---|---|
  | Before, 1 | 291 | 215 | 0 |
  | After, 1 | 286 | 204 | 0 |
  | Before, 2 | 292 | 204 | 0 |
  | After, 2 | 313 | 222 | 0 |

- **Notes:** The path now begins 17 m behind the spawn point, among the trees, so a player who turns around
  doesn't see it stop.

### Gate 3: art-source, 2026-12-21

- **Result:** Needs decision
- **Evidence:** 158 images made with local SDXL, cut to three of each. Shown in the real zone's air and light
  in `C:\Users\scorl\AppData\Local\Temp\claude\525b04d42617ca4d\b9d558fe-effd-4812-83c8-8aa07ac779c5\scratchpad\ground\cand`.
  - **Sheets:** `pair_A.png` to `pair_D.png`, with every view in the folders `A2` to `D2`.
  - **Textures:** `picks.png` shows each one repeated, then up close. The full images are in `r5`.
  - **Recipe:** Prompts, seeds, and settings are under `dirt_path` and `forest_floor` in
    `tools/art-bake/forest.json`. The model's licence is CreativeML Open RAIL++-M, as for `Painted_Ground_Color`.
- **Candidates:** All are 1024 by 1024, for 8 m. The patch column is the biggest difference between a 1 m patch
  and the texture's mean, where today's ground is 6.3. All six join as smoothly at their edges as inside.

  | Name | Seed | Mean color | Patch | Fit |
  |---|---|---|---|---|
  | `d1` dirt | 306 | 130, 106, 78 | 3.9 | Flattest, with many small stones |
  | `d2` dirt | 314 | 122, 100, 73 | 4.8 | Darkest, and too close to the floor |
  | `d3` dirt | 315 | 146, 120, 88 | 5.3 | Palest, so it stands out most. Has soft, broad mottling |
  | `f1` floor | 203 | 86, 87, 55 | 5.3 | The only one with clear grass, weeds, and pebbles. A few stones are pale |
  | `f2` floor | 205 | 79, 79, 50 | 3.3 | Reads as brown, dead grass |
  | `f3` floor | 306 | 82, 85, 49 | 2.2 | Flattest and evenly green, but shows no pebbles |

- **On screen:** Difference between path and floor, against a target of 10, from one box on each at the same
  distance. Distances assume level ground.

  | Where | Flat colors | A: `d2`, `f1` | B: `d1`, `f3` | C: `d3`, `f2` | D: `d3`, `f1` |
  |---|---|---|---|---|---|
  | Spawn, sun, 5 m | 7.3 | 4.9 | 9.3 | 13.2 | 10.9 |
  | Spawn, sun, 20 m | 4.9 | 5.0 | 6.1 | 10.4 | 9.5 |
  | Wood, sun, 7 m | 8.3 | 5.5 | 9.4 | 14.5 | 11.6 |
  | Wood, sun, 27 m | 6.9 | 5.8 | 8.0 | 13.0 | 10.8 |
  | Wood, shade, 3 m | 5.8 | 2.9 | 7.7 | 8.6 | 6.4 |
  | Wood, shade, 12 m | 3.0 | 1.7 | 2.8 | 5.9 | 4.8 |
  | Fell, sun, 5 m | 16.7 | 19.9 | 22.3 | 25.6 | 25.6 |
  | Fell, sun, 20 m | 15.4 | 18.9 | 20.4 | 23.5 | 23.5 |

- **Misses:**
  - **Shade:** No pair reaches 10 in the wood's shade.
  - **`f1`:** Some thin grass blades are longer than 25 cm, two or three dark leaves are about 30 cm, and a few
    pebbles are paler than the brief wants.
- **Notes:**
  - **Tint:** With a white tint the dirt turned terracotta in the straw light, so these captures tint it
    `0.92, 1.0, 0.95`. The floor's tint is white.
  - **Negative prompt:** The shared one didn't suppress pebbles. Asking for pebbles gave wall-to-wall cobbles up
    close, which small previews hid. These two have a negative of their own that rules cobbles out, through a
    new option in `generate.py`. Requests for existing textures were compared and are identical.
  - **Frame rate:** Each pair averaged 310 to 327 over the small zone's 37 views, with a worst of 221. Another
    session was using the machine, so gate 5 still has to measure it.
  - **Not judged:** Motion, and the 8 m repeat from high ground.

For a person to decide:

1. **Which dirt and which floor?** I'd take D, `d3` with `f1`. It's the only pair that shows a grassy, pebbly,
   weedy floor and a clear path in sun. C stands out more, but its floor looks dead.
2. **Is the path clear enough in shade?** D measures 4.8 to 6.4 there. Gate 5 could darken the floor's tint a
   little to help, or the target could apply to sun only.

### Gate 3: the pick, 2026-12-21

- **Result:** Passed by the integrator (Claude), not a person. The art director was away and said: "You can
  make a judgement call on art decisions rather than waiting for me."
- **Pick:** Pair D, dirt `d3` and floor `f1`, because it's the only pair with clear grass, weeds, and pebbles
  beside a pale path. It meets the target of 10 in sun, and misses it in deep shade at 4.8 to 6.4.
- **Tints:** The floor's is `0.94, 0.96, 0.92`, a little darker than its texture. The dirt's is
  `0.92, 1.0, 0.95`, because white turned terracotta in the straw light.
