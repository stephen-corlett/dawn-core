# Art pipeline

What's specific to this game about making art: who decides, how it's checked, and the tools that
build it. [The art bible](art/bible.md) says how things look, and [docs/assets.md](assets.md) says
what we may use. General technique isn't covered here.

## What a person decides

The human is the art director. Work freely between these points, and don't pass one for them:

1. **The direction:** For new art, show two or three options in the game or `just lookdev`, and let
   them pick. Skip this if they've already said what they want.
2. **The result:** Show the finished art in the game. It isn't done until they've accepted it.

Changes to a zone's light, fog, or palette count as art. So does anything that departs from the art
bible, which only changes with their agreement.

Write a brief from [the template](art/brief-template.md) only for work that spans sessions or adds a
kit. A new kit starts with three models, and the rest wait until those are accepted.

## Checking art

- **Look at it:** Compare before and after from the same view, and open the images at full size. Tests
  and logs don't show that a change reached the screen. If two views have identical files, or the frame
  rate is surprising, suspect the capture first.
- **Look at each asset:** Check it at 1, 5, and 20 meters, in sun and in shadow, then in the real game.
  Stills can't show shimmer, so move the camera or say that motion is unchecked.
- **Judge against the bible:** More detail or fewer dark pixels isn't better by itself. Fix a painted
  surface with shape, value, and light, not with scan noise.
- **Find the cause first:** A flat surface might have no texture, a bad one, too low a resolution, or a
  filtering problem.
- **Report misses:** Don't change a target to pass it.

## Putting art in the game

- **Looks:** How things look belongs in `crates/client/src/look.rs`, or in a zone's `dressing.ron`.
  Game modules take paths and tuning as configuration.
- **Forest plantings:** `crates/protocol/src/forest.rs` is shared with the server. Add a planting only at
  the end of the list, because anywhere else moves every later prop, including solid trees.
- **Solid things:** Ask before moving anything a player can collide with.
- **Tests:** CI checks out Git LFS pointers instead of assets, so a test that reads a model or texture has
  to handle one, and still check something useful there.
- **Running games:** Ask the person to close a running game. Don't stop it yourself, or use
  `--target-dir`. To run the server by hand, set `DAWN_ENV=development`.
- **Working files:** Keep captures, candidates, and downloads outside the repository.

## Architecture

```text
assets/        Source art, as downloaded or authored
    | cook: mipmaps, compression, density and budget rules
    v
imported_assets/   What the game reads. Generated, not committed.
```

- Every change to an asset is a committed recipe in the pipeline, never a patched file.
- Blocking rules: missing mipmaps, unknown licence, over budget, and missing files.
- Warning rules: texel density outside the range for that asset class.

`just cook` runs the cook, and `just cook --fresh` throws away the last cook first, which a change to
the cook's own code needs. The game, `just lookdev`, `just zone-view`, and the sandboxes all read
`imported_assets/`, and cook first. The cook is `crates/client/examples/cook.rs`, and its rules are
`crates/client/src/cook.rs`:

- **Textures** are compressed to BC7 in KTX2 files, with every mipmap level, using Bevy's asset
  processor. A texture's role comes from the last word of its name: `_Normal` is a normal map, and
  `_Roughness`, `_ORM`, `_Metallic`, and `_Occlusion` are linear data. Everything else is color. A
  model that uses a texture against its name is blocked. Alpha stays as painted, because materials
  here cut leaves out with a mask and never blend.
- **Everything else** is copied as it is.
- **Licences** come from `assets/SOURCES.md`. A row covers the files named in backticks before its
  first colon. A texture that a covered model uses is covered by the model's row.
- **Texel density** is measured on each model's own meshes, before any scale the world plants it at.
- **CI** lints the cook but doesn't run it, because it has no assets.

## Technical spec

| Rule | Starting value |
|---|---|
| Texel density | At least 100 pixels per meter on large props. The ground has about 128. |
| Texture size | As `docs/assets.md`: 1K, or 2K for things seen up close |
| Mipmaps | Required on all 3D textures. The cook builds every level and blocks any texture without them. |
| Texture values | Neutral, so that lighting carries the mood |
| Frame rate | An average of at least 200 frames per second in the real game, at 720p on the development machine. Report 1% lows as well. |
| Shadows | Two layers at 2048 pixels, reaching as far as the fog, so that nobody sees them appear. Zones with long views use three, so each layer covers more ground and detail falls with distance. Resolution costs the most, and distance costs almost nothing. |

Measure frame rate on a focused window on the main monitor. A window on the 59 Hz second monitor is
capped at 60, and Bevy limits an unfocused window to 60 too. Trees cost far more than anything else,
so check the frame rate after adding any.

## Art recipes

Generated art is rebuilt, never patched. `tools/art-bake/forest.json` holds each texture's prompt
and seed, and `forest.sh` generates them through a local ComfyUI and bakes them into `assets/`:

- The ground and bark use the generated texture directly.
- Rocks get a texture of their own, with stone projected onto them in 3D, so that nothing joins at
  UV edges.
- Leaves keep the kit's shapes exactly, with generated brushwork inside them.
- A leaf texture in another color is a `recolored_leaves` entry in the recipe. It keeps the kit's
  shapes, alpha, shading, and brushwork, and only swaps the color. An entry with no color yet is
  skipped, so its candidates can be recorded before a person picks one. Its `worn_by` models get
  copies, named with its `copy_suffix`, that wear it and share the originals' `.bin` and bark.

Running the recipe reproduced every texture it was checked against, pixel for pixel. ComfyUI
sometimes crashes partway through. The recipe skips finished textures, so run it again.

### Kit models

Buildings, props, and Oakhallow's landmarks are built from code in `tools/art-bake/kit`, with no modeling
program. `bash tools/art-bake/kit.sh` generates their materials, and `build.py` builds the models with any
Python that has numpy. Name models after it to build only those, then run `just cook`.

- `shape.py` has the building blocks: boxes, beams, round lengths, sheets, and soft shapes, with shade
  baked into the points.
- `buildings.py`, `farm.py`, `camp.py`, and `oak.py` have one function per model.
- `far_leaves.py` bakes the leaves that far trees wear.

To change art, change the recipe and run it. Keep the installation itself out of the repository.

## Look development scene

`just lookdev` shows the hero assets under the game's real mood. The arrow keys change the
model, 1 to 3 change the distance, and Tab swaps sun and shadow. The window's title names the
view.

`just lookdev --capture <folder>` saves every view at 1, 5, and 20 meters, in sun and in shadow,
and then exits. Keep the folder outside the repository. Name models after the options to show
those instead, such as `just lookdev --capture ../shots nature/Fern_1.gltf`.

The scene takes the default forest's mood. To judge art for one zone, add `--zone` with its shape
file, and `--region` with a region's name for the air deep inside it, such as
`just lookdev --zone assets/zones/oakhallow/shape.ron --region "'the back wood'"`. A name with spaces
needs both sets of quotes, because `just` passes its arguments on as one line. Only the light and air
change, and the ground stays the forest's.

- **Distances are real.** They're measured from the surface the camera faces.
- **Captures repeat exactly.** Two runs of the same view match pixel for pixel, so any difference
  between a before and an after comes from the change.
- **It doesn't show everything.** Characters stand in their rest pose, nothing moves, and the
  ground is bare and flat. Shimmer and how art sits in the forest still need the real game.

## Known problems

- **Rocks are soft up close.** They hold up at 5 meters, but not at 1. A detail layer or a small
  shader is the likely fix.
- **Some art doesn't match yet.** Grass, ferns, mushrooms, bushes, and dead trees are still the
  kit's art, and bark still uses the kit's normal maps.
- **Motion is unjudged.** The ground's bright flecks may look like a pattern while walking.
- **The sky hasn't been judged.** Bevy's atmosphere is physically based, so it needs testing
  against the mood.
- **Art and gameplay layout are tied together.** Model paths and plantings live in
  `crates/protocol/src/forest.rs`, which the server also uses. Adding a planting anywhere but the
  end of the list moves everything after it, including solid trees. Separate these before adding
  many models.
- **The world sandbox has its own lighting.** Its mood differs from the game's, so look
  development has to use the game's real settings.
