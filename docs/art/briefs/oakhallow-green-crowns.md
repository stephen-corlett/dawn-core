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
