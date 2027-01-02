# Art pipeline

What's specific to this game about making art: who decides, how it's checked, and the tools that
build it. [The art bible](art/bible.md) says how things look, and [docs/assets.md](assets.md) says
what we may use. General technique isn't covered here.

## What a person decides

The human is the art director, and picks the direction. For new art, show two or three options in the game or
`just lookdev`, and let them pick. Skip this if they've already said what they want.

Changes to a zone's light, fog, or palette count as art. The art bible only changes with their agreement.
The agent accepts or rejects the result, which a person handed over on 2026-12-22 and can overrule.

Write a brief from [the template](art/brief-template.md) only for work that spans sessions or adds a
kit. A new kit starts with three models, and the rest wait until those pass.

## Accepting art

Art is done when it passes every row in the real game. Rework anything that fails before showing it as
finished, and say plainly when something can't be tested.

| Test | Pass |
|---|---|
| Side by side | It holds up next to similar shots from [the reference games](art/bible.md#reference-games), at 1, 5, and 20 meters |
| Fresh eyes | A reviewer that gets unlabeled shots from both, and isn't told that any are ours, doesn't rank ours lowest or call it unfinished |
| Movement | No shimmer, popping, or sliding feet in frames captured along a walk |
| Speed | It meets the frame rate in [the technical spec](#technical-spec) |

- **Use a new reviewer each time:** One that has seen our art before can recognize it. Shuffle the shots, give
  them neutral names, and match their size.
- **Expect a hint of bias:** A subagent is given this repository's instructions, and our shots share the same
  assets, so it can guess which are ours. Show one of ours at a time among the references.
- **Record the verdict:** Say what the reviewer said against it, not only whether it passed.
- **Still for a person:** How controls and combat feel, how sound comes across, and whether it's fun.

### Comparing in pairs

Compare two versions in pairs, not by scores out of 10. On 2026-12-23, AI reviewers were tested on pairs with a known
answer. They got every clear difference right. On close ones, every mistake was a vote for the picture on the left.

- **Swap the sides:** Give half the reviewers each pair with left and right swapped. A picture wins only if reviewers
  choose it on both sides.
- **Let them say "same":** Ask for A, B, or same, and a confidence from 50 to 100. Count a split vote as a tie, and also
  one where most answers are under 75. No answer above 72 was wrong in the test.
- **Include identical pairs:** Add at least two to every set. A reviewer who sees a difference in one is guessing, so
  don't count their other answers under 75. Change a few pixels invisibly in one copy, because reviewers compare files.
- **Measure shadow depth and color strength:** Reviewers missed slightly crushed shadows and slightly strong color, so
  check both with a script.
- **Don't track progress with scores:** A change of a point or less, such as 5 to 5.5, says nothing. Use a ranking only
  for the "Fresh eyes" test.

This finds flaws and clear gaps. It hasn't been shown to tell good art from great art, and every reviewer was the same
model, so they can share a blind spot.

## Proposing changes

The acceptance test says whether art passes, not what to change. When art fails it, or the same complaint comes back
twice, run this review before building anything. Its reviewers propose the changes, and don't only name the faults. They
know which art is ours, because they need the details.

1. **Pick one part.** Review the roof, not the house.
2. **Find references of that same part.** Use at least one from [the reference games](art/bible.md#reference-games) for
   style where they have one, and photographs for how the real thing is made. If no reference game shows it, say so in
   the brief. Keep them all out of the repository.
3. **Capture ours to match.** Take 1, 5, and 20 meters, from places a player can stand, at the full size of the game's
   window. Measure its color before any light too, from the texture, because a gold sun hides whether the art is too
   gold.
4. **Write down how it's built.** Give the real sizes from the Blender file, such as how thick a straw is, what Blender can
   change, and what has to stay. A reviewer can't propose a change that fits without them.
5. **Ask two new reviewers, separately,** with the brief below. Give them file paths, and none of your own opinions or
   fixes.
6. **Check every claim.** Look at the place they name, and measure it. Reviewers misjudge size in perspective.
7. **Build what both propose,** largest first, at the sizes they give. Where their sizes differ, start between them.
   Leave a change that only one proposes, unless you can measure the fault. If you build something else instead, write
   down why. Keep the rest of the part as it was, because rebuilding all of it can lose what already worked.
8. **Compare the old and new versions.** Give four new reviewers both, unlabeled, [in pairs](#comparing-in-pairs), two of
   them with the sides swapped. Ask which is better and why, and what they'd change next in the one they chose. Keep the
   change only if at least three pick it, and it isn't a tie under those rules. Then run the acceptance test.

If two rounds don't move the result, change the method, not the settings.

The brief to send:

> You're the art director for one part of a building in a game: the *part*. Propose the changes that would improve it
> most. An artist will build exactly what you write, without asking you anything, so be specific. Don't praise.
>
> - The style we're aiming for: *path to the art bible*
> - Ours, with the distance of each: *paths*
> - References of the same part, and what each is for: *paths*
> - How ours is built, with its real sizes: *list*
> - What has to stay as it is: *list*
>
> First describe how the part looks in the references, from large shapes to small: overall form, layers, edges, size
> of the smallest detail, color, contrast, and shine. Then propose up to six changes, in the order you'd make them.
> For each, give:
>
> 1. The fault it fixes: the image, where in it, and the cause, such as shape, size, texture, color, or light.
> 2. The change: what to add, remove, move, or reshape, with its size in centimeters, count, angle, position, or color.
> 3. The reference it comes from, and what to copy. Say so if it's your own idea.
> 4. What we'd see in the same image once it's done, so that we can check it.
> 5. What it could spoil, and how to avoid that.
> 6. How much it helps at 5 meters: a lot, some, or a little.
>
> Follow the art bible where a photograph disagrees with it, because the photographs are for how things are made, not
> for style. List anything that already works and mustn't change. Say which proposals you're unsure of, and what other
> image would settle them. Keep it under 1,000 words.

The idea of asking for the place, the size, the fix, and how serious each fault is comes from
[claude-modeling-skills](https://github.com/colinurbs/claude-modeling-skills).

## Checking art

- **Look at it:** Compare before and after from the same view, and open the images at full size. Tests
  and logs don't show that a change reached the screen. If two views have identical files, or the frame
  rate is surprising, suspect the capture first.
- **Look at each asset:** Check it at 1, 5, and 20 meters, in sun and in shadow, then in the real game.
  Stills can't show shimmer, so move the camera or say that motion is unchecked.
- **Judge against the bible:** More detail or fewer dark pixels isn't better by itself. Fix a weak
  surface with shape, value, sculpted normals, and roughness, not with scan noise.
- **Find the cause first:** A flat surface might have no texture, a bad one, no normal or roughness map, too
  low a resolution, or a filtering problem.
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

- A model changes in its Blender file in `art/`, and a texture changes in `assets/`. See [Making art](#making-art).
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
| Frame rate | At 1440p with no upscaling, an average of at least 80 frames per second, with 1% lows of at least 60. |
| Shadows | Two layers at 2048 pixels, reaching as far as the fog, so that nobody sees them appear. Zones with long views use three, so each layer covers more ground and detail falls with distance. Resolution costs the most, and distance costs almost nothing. |

The frame rate is for the real game on the development machine, and a person set it on 2026-12-22. It allows
12.5 ms a frame. Later, they want an average of 200 at 1440p with DLSS. That isn't a target yet, so don't turn
art down for it. DLSS draws fewer pixels, so it won't help with costs that resolution doesn't change, such as
the number of trees and shadows. Report the frame rate at 720p too, so that those costs stay visible.

Measure frame rate on a focused window on the main monitor. A window on the 59 Hz second monitor is
capped at 60, and Bevy limits an unfocused window to 60 too. An agent's windows open behind the others,
so an agent has to set `BACKGROUND_WINDOWS=false` for this. Trees cost far more than anything else,
so check the frame rate after adding any.

## Making art

A person decided on 2026-12-31 that art is made and kept in Blender, not built by scripts. Each model lives in one Blender file
that we keep changing. The file in `art/` is the original, and the model in `assets/` is sent from it. Never edit a sent model,
because the next send replaces it.

| File | Holds | Sent to |
|---|---|---|
| `art/human_male.blend` | The lumberjack, his clothes, his skeleton, and his clips | `assets/characters/human_male` and `assets/animations/human_male.glb` |
| `art/weapons.blend` | The felling axe | `assets/weapons` |
| `art/cottage.blend` | The swineherd's cottage | `assets/kits/rural_human` |
| `art/rural_buildings.blend` | The other cottages, the barn, the hall, the longhouse, and more | `assets/kits/rural_human` |
| `art/rural_props.blend` | Fences, the cart, the haystack, crops, sacks, signs, the practice post, and other farm things | `assets/kits/rural_human` |
| `art/old_wood_trees.blend` | The oaks and the hazel | `assets/kits/old_wood` |
| `art/old_wood_plants_and_stones.blend` | Ferns, herbs, grass, boulders, and what lies on paths | `assets/kits/old_wood` |
| `art/fell.blend` | What the felling gangs left | `assets/kits/fell` |
| `art/oakhallow.blend` | The landmark oak, the palisade, the city, and the beast's marks | `assets/kits/oakhallow` |
| `art/threats.blend` | What the enemies left and built | `assets/kits/threats` |
| `art/nature.blend` | Quaternius's nature kit, with our textures | `assets/nature` |

### Changing a model

1. Open its file in Blender 5.2 LTS and change it, by hand or with a few lines of Python run on the file. Change only what
   needs it.
2. Photograph it: `just photo cottage ../shots/cottage`. Name models after that to take only those.
3. Send it to the game: `just send cottage`. Name models after that to send only those.
4. Run `just cook`, and look at it in the game.

`just` runs whichever Blender the `BLENDER` environment variable names, or `blender` if that isn't set. From a change to a
picture must take under 5 minutes, which is a limit a person set. Sending every model in the game takes about 5 seconds, and
cooking them takes about as long.

- **Collections are models.** A collection with a `sent_to` property is sent as a model with the collection's name, to that
  folder in `assets/`. To add a model, add a collection with that property.
- **Models stand in rows.** Each hangs on an empty named `stand_...`, which only spreads them out. The game gets each model at
  its stand's origin, so move a stand freely, but not the model on it.
- **Names inside matter.** The game hides the parts of the lumberjack that clothes cover by their mesh names, and hangs the
  cottage's smoke on the empty named `Chimney`.
- **Tints go over 1.** A kit material multiplies its texture and its vertex colors by the `Color Factor` node, often by 1.6.
  Change the tint there.
- **Vertex colors hold the shade** where parts meet, so paint them when you move a part.
- **Clips** are the file's actions. The skeleton's `clips` property holds their order, because the game asks for them by number.
  Add a new clip to the end.
- **Views** are cameras named `view_...`. Add one for a close-up that you'll need again.
- **One at a time.** A Blender file can't be merged, so only one person or agent changes it at once. Commit it with what was sent
  from it. Git keeps the older versions.
- **Python is a tool, not the original.** It can still help to make something new, such as hanging cloth or a hundred straws.
  Bring the result into the file once, delete the script, and change the model there from then on.
- **One false warning.** Blender says `More than one shader node tex image used` for every texture that holds more than one map.
  Nothing is wrong.

### Changing a texture

A texture's original is the picture in `assets/`. Blender files point at it and never keep a copy, so every model that wears it
changes at once. Paint on it in Blender and save the picture, then run `just cook`.

- **For a new surface,** sculpt it in a Blender file, then bake its color, normal, and occlusion there. Trees share one sheet of
  bark, and thatch, stone, and timber share theirs, to save memory.
- **Normal maps point up.** Green is up the picture. A patch that's baked the other way round looks lit from below on any other
  model.
- **Generated colors** come from ComfyUI. `tools/art-bake/forest.json` and `common.json` hold their prompts and seeds, which
  [docs/assets.md](assets.md) needs for the licence record. Once a picture is in `assets/`, change it there.
- **Repainted scans** are Poly Haven's CC0 scans with firm brushwork. `tools/art-bake/scans.sh` records how each was made.
- **The cart ruts and the shader agree.** `ground_blend.wesl` finds each rut's shadow and fills its lowest places with water, so it
  holds the lowest point and range of height in `Cart_Ruts`. Change them together.

### Sharing an open Blender window

To work in a window that a person has open, so that both of them see each change at once:

1. Install Blender's own MCP add-on once: `mcp-<version>.zip` from its
   [release page](https://projects.blender.org/lab/blender_mcp/releases). A person has to download it.
2. Open the file with `blender --no-window-focus --online-mode art/human_male.blend`. The add-on only starts when Blender may go
   online, though it only listens to this computer.
3. Send changes with `tools/blender/live.py`, which needs Python and nothing else. Each script is one step to undo.
4. Look at the window with `live.py --picture <file.png>`. Save only when the change is right, and after asking a person who has
   been changing the file too.

The add-on runs any code it's sent, with no protection, so close Blender when nobody is using it this way. The larger helper program
on the same page isn't needed.

## What reviews taught us

### Bare earth

- **Draw earth as firm, flat shapes.** Grit from a scan read as a blurred photo beside crisp grass, however it was
  smoothed.
- **Slope the plates gently.** Steep edges catch the sun as thin bright lines, which look like crazy paving or wrinkled
  film.
- **Keep the banks as damp as the hollows.** The sun already brightens them. Paler earth there looks like piping, even in
  shade.
- **Break up each lip.** Let banks slump, chip, and change depth, but don't let a rut pinch shut or fade out.
- **Give puddles one level.** Water fills whatever is below it, so its edge follows the mud.
- **Let turf crumble into the path.** Use tufts of different sizes that lean over the edge, not an even fringe or a fade.

### Grass

Grass is four things that have to agree:

- **The floor:** The `Cropped_Turf` and `Oak_Litter` textures show short turf and fallen oak leaves.
- **The blades:** `turf.rs` grows tall patches, small tufts, and short blades between them.
- **The join:** `ground_blend.wesl` gives the floor each region's turf color, and shades it where a tuft stands. It works out
  where the tufts are for itself, so change the constants that both files share together.
- **The lie of the land:** `lawn.wesl` says where grass is lush or pale, and which way small bumps tip it. The floor and the
  blades both read it, so a patch never changes one without the other.

What the reviews taught us:

- **Keep broad light and dark out of the texture.** Anything wider than a hand repeats with the tile, and shows as ripples
  across a lawn. The ground shader adds it instead, where it never repeats.
- **Build small patterns from many waves.** Six made a lattice that looked woven from a few meters off. Seventy didn't.
- **Turn broad patterns away from the world's axes.** Rows of noise that line up with a view stack into bands.
- **Give turf no centers.** Blades that fan out from a point read as stars, and the eye finds the same one again.
- **Slope tall grass down to the lawn.** Lower its height and thin it by whole tufts. A sudden edge looks like a border
  someone planted.
- **End a tall patch in small tufts.** Give them shared roots, and let their height fall toward the lawn. Never scatter
  single blades there. They look stuck in one by one, and fray the patch's outline.
- **Tip the light, not only the color.** A low sun hits level turf equally everywhere, so it turns into one flat sheet. Gentle
  bumps in the normals make it roll.
- **Keep lush patches soft.** Dark ones with sharp edges read as stains, most of all across leaves or soil.
- **Fade small patches and bumps with distance.** Past about 45 m the small ones are thinner than a pixel, and would shimmer.
- **Root every tuft in short grass.** Shade its foot, mix its blade lengths, and grow short blades all round it. A tuft on a
  bare floor looks stuck on.
- **Tint shade on the grass itself.** Use `SHADE` in `lawn.wesl`, which changes only the sky's light and the bounce on the
  blades and the ground's grass. Don't warm the whole wood's light for it, because that washed out the scene and turned
  trunks and the fence pink. Keep the saturation when you lift the shade: raising blue along with red and green greys it.

### Trees

The first three are for a trunk as wide as the great oak's.

- **Fill the grooves between the strands.** Left open, they twist up the trunk like carved wood. Fill
  any narrower than 0.4 m, which leaves the outline alone, then press in the same broad folds as the other oaks have.
- **Lay one sleeve of bark on the whole trunk.** A sleeve for each strand twists the grain. The trunk's goes by height,
  runs down and out over the foot, and goes six times round, so that the bark is the same size as on the other oaks.
  Each time round starts higher than the last, or the sheet's knots stand in a ring.
- **Say which points each sleeve may cover.** A sleeve smears across anything past the end of its line. The limbs take
  over above the crotch, and the roots only well out from the trunk.
- **Keep painted contrast low.** Relief makes the cracks in bark. Dark and light paint looked fine alone, and like
  zebra stripes in the zone.
- **Give every mass of leaves its own bough.** Fork thick boughs off the limbs, leave sky between the masses, and build
  each mass from a few rounded clumps. One even skin of leaves reads as a mat.
- **Mix sprays that lie on a clump with sprays that grow out of it.** The second kind draws the outline. Without them,
  a crown's edge is torn slivers, because every sheet there is seen from the side.
- **Leaf sheets vanish edge-on.** `edge_on.wesl` hides them, so that none shows as a spike. Single bent leaves and fronds
  are the exception.
- **Look at it in the zone too.** Stand it in a real place for a capture before calling it done.
- **Start bark from a real surface.** Bark drawn from noise was tried twice, and read as camouflage, then as giraffe
  spots. The repainted scan worked the first time.
- **Break up a scan's landmarks.** A knot that repeats up a trunk shows at once. Cover it with plain bark from the same
  strip of the scan, because strips differ in color.
- **Keep the wood dark.** New trees that were lighter and greener than the old ones lost a blind comparison, though their
  shapes were better.
- **Widen a limb where it leaves the trunk.** Start it at about a third over its own width, and bend it gently at first.
  Otherwise it looks like a pipe pushed in.
- **Turn a tree to its best side.** A limb that comes straight at the camera hides its own joint, and looks stuck on.
- **Look for moved trunks after planting.** Adding a stand reshuffles every later region. Place a new kind of tree by
  hand, where a random one stood, and compare lists of the solid trees from before and after.

### Ferns and field plants

- **Draw a whole frond on one card.** Big cards of single leaflets look like folded paper.
- **Give each fern a clear crown.** Use 7 to 11 large fronds, with a dark heart and lit tips.
- **Start leaves and stems in the soil.** Let small plants and grass cross their feet.
- **Build seed heads from small, separate clusters.** One tall card doesn't work.
- **Keep single leaves from vanishing.** Bent leaves and fronds must skip the edge-on hiding that flat tree sprays need.
  List their texture's name in `FoliageConfig::fronds`.

### Buildings

- **Judge thatch from where players stand.** Straw blurs into a smear across a field, and evenly
  spaced bundles read as shingles. Scatter their feet, and keep each step between them soft.
- **Make straw stiff.** Stalks are straight, blunt, and one width all the way down. Curved locks that narrow to a point
  look like fur. Lay the top coat in long, wide bundles that follow the roof, because short ones look like shingles.
- **Keep long straw on the slope.** Real thatch shows one coat of short tips, but here that read as felt or carpet,
  and three of three reviewers rejected it. Long straw running downhill, in a few soft, uneven layers, is what reads
  as thatch.
- **End thatch in two layers.** Let a loose, ragged fringe hang over a deep face of cut straw. Lay the cut straw at
  one scale both ways, because stretched ends look like scales. If the ends are too small, the face looks like cork.
- **Make moss a low mat.** Smooth domes look like cabbages, and scraps of straw tips look like dead leaves. Let thin
  edges sink into the straw and take its color.
- **Keep materials apart by color.** Straw, oak, stone, and soil all drift to the same warm tan under a gold sun. Make
  the oak greyer and the stone cooler than looks right on their own.
- **Stand the frame out from the plaster.** Posts level with the wall look painted on. Heavy ones that stand proud, and
  brackets under the eaves, show what carries the roof.
- **Put props where someone works.** Barrels by the trough and a chopping block by the woodshed tell a story. The same
  things spaced evenly along a wall look like a display.
- **Don't shade what's tucked in.** Baked shade turns the hidden edges of overlapping straw black, and they show as
  slits.
- **Cut tool marks across the grain.** Adze strokes wider than they are long leave ridges across a beam. Long ones, or
  sharp steps between them, look like cracked rock.
- **Sculpt each kind of stone.** Blocks, wedges, cobbles, and flags need their own shapes. Don't stretch a small stone
  into a step, because it reads as a plank. A few large faces look like stone, and many small ones look like crazy
  paving.
- **Give an edge its real thickness.** Eaves, broken plaster, and planks look like paper without it.
- **Model damage, and give it a cause.** Breaks painted into a repeating texture look like stickers. Put a few of
  different sizes where rain and mud would get in.
- **Stand a building in the ground it's on.** Fit the model to the zone's real slope, and lay the earth against it in the
  ground's own texture, at the same scale and position. A smooth collar of soil looks like part of the model.
- **Put the heavy end of a post at the bottom.** Sculpted timbers narrow at one end. Choose which end carries the load,
  and don't leave it to chance.
- **Give each part its own random seed.** When stones and timbers share one, changing a stone reshuffles the frame.
- **Vary the big stones most.** A few large squares, evenly spaced, look like tiles. Mix long flat ones with small ones,
  and keep the joints tight.
- **Darken plaster where it meets timber.** Clean edges make the panels look like paper laid behind the frame.
- **Fill in behind every opening.** Gaps at roof corners, gables, and wall holes show daylight.
- **Slanted surfaces need finer filtering.** Every model's textures now use it, so a roof stays sharp at a distance.

## Look development scene

`just lookdev` shows the hero assets under the game's real mood. The arrow keys change the
model, 1 to 3 change the distance, 4 shows the whole model, and Tab swaps sun and shadow. The window's title names the
view.

`just lookdev --capture <folder>` saves every view at 1, 5, and 20 meters and of the whole model,
in sun and in shadow, and then exits. Keep the folder outside the repository. Name models after the options to show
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

## Balancing sun and shade

The game has three lights: the sun, the blue sky, and `bounce`, which stands in for light thrown back by sunlit ground and
leaves. All three are in a zone's `dressing.ron`.

1. Capture a view with a shadow edge across one material, such as grass.
2. Capture it again with the sun near 0, and again with `sky_light` at 0, to see what each light does alone. The sky is lit by
   the sun, so it goes dark along with it.
3. Compare the material's hue on both sides of the edge. Oakhallow's grass was about 40° apart on the color wheel, and read as
   two species. Reviewers still called 26° a split. It's now about 15°.
4. Close the gap with `bounce`, in a warm color, and take the same amount of light out of the sky. Don't make the sun less
   gold to do it. Reviewers missed the gold every time.
5. Then check brightness. Bounced light also fills the shade, and the sun looks weak once the two are close. Open the exposure,
   and turn `sky_light` and `bounce` down by the same share, so only the sun gets brighter. Lit grass is now more than twice as
   bright as shaded grass.

- **Bounced light has no direction.** It puts a flat, pale sheen on anything wet or glossy. The ground shader holds it back in
  puddles, and a new glossy material needs the same.
- **A pale plant may be shiny, not pale.** Full shine adds as much light as a dark leaf has color, and turns it cream. Tree leaves
  get theirs from `LEAF_REFLECTANCE`, and kit plants from their material's `Specular IOR Level` in Blender.
- **Odd colors far off may be the trees, not the light.** The old kit's leaves are fully saturated and its bark is orange, so
  blue haze turns them mint and salmon.
- **Check the rest of the zone.** Every region shares one sun. New trees on the sunny side of a path can also shade it.

## Letting sun through trees

A crown modeled to look full casts one solid shadow. In Oakhallow, only 6 to 12% of the sun got through, against a target of
about 20%. Don't thin the leaves to fix it, because the crown then looks bare. The sun's view leaves some leaves out instead,
and players still see all of them.

- **How much:** `gaps` in `FoliageConfig` is the share of a crown left open, from 0 to about 0.4. The game uses 0.2. Trunks,
  branches, and anything under 2.5 m keep their whole shadow.
- **The pattern:** it lives in `sun_gaps.wesl`. Clean ovals read as polka dots, and large smooth gaps read as cut-outs. Small
  clusters with ragged edges read as leaves.
- **Haze follows shadows:** Bevy adds the sun's glow in the haze only where a surface is sunlit, so gaps turned the shaded side
  of crowns orange. `foliage.wesl` holds the glow back there. Any new shader that changes shadows needs the same check.
- **Too much glow bleaches trees:** `sun_in_air` in `dressing.ron` turned far trees tan against blue hills at 0.2. It's now 0.1.

## Known problems

- **Most art predates the target.** The art director changed the target on 2026-12-22. Of 385 materials,
  27 have a normal map and 3 have a roughness map, and the ground's normal map is blank.
- **SDXL recipes only make color.** Normal, roughness, and occlusion for a tiling surface come from a
  repainted scan instead.
- **The spawn view hasn't passed.** It failed seven outside reviews on 2026-12-22, and the last five all scored 5
  out of 10. Its light and grass were praised, and its trees, cottage, and near path weren't. The great oak,
  cottage, wood's trees, near path, and grass have been rebuilt since, and the whole view hasn't been scored again. The
  other buildings are still scripted. Hero shapes need sculpting, not more tuning of the scripts.
- **The cottage is close to a hero building, but hasn't passed as one.** Its lower half was rebuilt on 2026-12-22 from
  what two reviewers both proposed. Three of three reviewers chose it over the old one without knowing which was which,
  but the acceptance test didn't move: 7.5 out of 10 from both sides, third and fourth of seven, against buildings
  from the reference games. One said it holds up as a hero, "narrowly", and the other said "nearly". Both now name even, clean
  timber and plaster, props lined up like a display, and thatch with too even a surface. Small fixes made after those
  reviews haven't been reviewed. It hasn't been compared with the references at 1 meter.
- **Work on the cottage has stopped.** The last five rounds all scored from 7 to 8, so more changes to its recipe are
  unlikely to settle it.
- **The cottage's cut eave is still its weakest thatch.** The roof was rebuilt on 2026-12-22, and two of three
  reviewers preferred it to the old one without knowing which was which. The cut straw, ridge edge, rods, and moss
  changed again after that vote, and no one has compared the result with the old roof. One reviewer still saw the cut
  straw as pebbles or cork, and the other wanted longer straw and fewer, larger layers on the slope.
- **The great oak passes, but its leaves are its weak part.** On 2026-12-22, two outside reviews of the reworked model
  each ranked it first of seven among trees from the reference games, at 7.5 out of 10, and said it holds up as a hero.
  Both said its leaves read as evenly crumpled clumps. It needs more variety in clump size, and leaf shapes that can be
  read. Its bark has been changed to the other oaks' since, and no outside review has seen that.
- **The wood's trees pass, with faults to fix.** The first new set lost a blind comparison with the scripted trees, two
  reviewers to one. After new bark, tones, joints, and trunks, three new reviewers chose the new trees in 14 of 15 pairs.
  Bushes, tall trunks, and one bough changed again after that. Then two more reviewers each ranked the result second of
  six among the reference games, at 7 out of 10, and called it shippable. They still named:
  - Pole-like trunks with little flare at the foot, most of all in the background.
  - Rounded clumps of leaves that are all about one size.
  - Too much open sky for a close, dim wood. Closing it means changing the planting or widening the crowns.
  - Leaves close up that read as maple or ivy.
  - Dots along the edges of far crowns, where one model fades into the next. The scripted trees had them too. The
    simpler model has matched the real one far better since 2026-12-24, but no one has checked for dots since, and
    the stand-ins haven't changed.
- **The cart track passes, narrowly.** Three new reviewers chose it over the old track in 9 of 9 pairs on 2026-12-23. Two
  more each ranked its ground second of six among the reference games, at 7 out of 10, and called it shippable. The best
  one scored 9. The shadow in its ruts was softened a little after that, and no one has reviewed the change. They still
  named:
  - A thin, dark, jagged line down the shaded side of each rut, which reads as a crack. A gentler bank helped in
    sunlight, but made the ruts look soft in shade.
  - Mud that's a little smooth, like clay, close up.
- **The grass passes.** Four new reviewers each ranked its ground second of six among the reference games on 2026-12-23, at 7,
  7, 7, and 8 out of 10, and called it finished or good enough to ship. The best reference scored 9. It includes the view
  straight down. Patch edges changed after that, and four new reviewers scored its ground 7 each, second of six in all four
  rankings. These faults are still open:
  - A step in height from tall grass to the short turf. It's smaller than before, but some reviewers still want more blades
    of middle height.
  - A few lone blades on flat turf.
  - Tall clumps with a little less body and root shade than before. Close up, the old ones looked fuller.
  - Short turf that looks like a flat, painted mat close up and in the middle distance. Close up, sparse, stiff blades
    stand on it, and reviewers marked that down in every close picture.
  - Blades that are wide, stiff, and alike close up.
  - Leaves that lie flat, like decals.
  - Thin rows of blades with dark bases between the ruts of the track.
- **The back wood's light passes, with faults to fix.** On 2026-12-23, after the sunlit grass was changed, four new reviewers
  scored it 7 each. They ranked it third, second, third, and third of six. Three called it finished and one good enough to ship.
  Before the change it scored 6, 6, 6, and 7 in the same views. The shaded grass was tinted after that, and four new reviewers
  scored it 7, 7, 6, and 7, third of six in all four rankings. These faults are still open:
  - Roots of grass in cast shadow that are very dark. Two of the three last pair reviewers also wanted the shade a little
    warmer or lighter.
  - Sunlit tall grass that's a little pale and yellow.
  - Far hills and clouds that look like flat cutouts, and far trees that look tan against them.
- **Shade outside the wood is nearly black.** It shows at the wood's far end and on bushes on the open fell. The wood's own light
  fades out there, and the zone's has no bounced light.
- **The wood has some speed to spare, and characters will need it.** On 2026-12-23, nine views among the trees ran at 80 to 103 frames a second at
  1440p, against a target of 80, in the capture tool with no characters. The scripted trees ran at 99 to 117. The real
  model now gives way to the simpler one at 58 m, not 112 m. The simpler one was changed on 2026-12-24 to stop
  crowns and limbs changing shape there, and its frame rate hasn't been measured. After the light, shadows, and grass changed, four views near the
  swineherd's home ran at 80 to 111. Temporal anti-aliasing then took three wide views there to 74 to 77. Leaving depth to
  the prepass brought them to 91 to 94 on 2026-12-24, which leaves about 1.5 ms a frame at 80 for characters.
- **A crowd of 40 fits in the time left for characters.** On 2026-12-26, the new human male in shorts was measured by the swineherd's home,
  at 1440p in a release build of the real game. With nobody in view it ran at 91 frames a second. One added 0.1 ms a frame, 12
  added 0.5 ms, and 40 running added 1.1 ms, which left 83. Rare slow frames came with and without characters: the slowest 1% ran at 31 to 74.
  They were in that one view, wore only shorts, and weren't sent over the network, so measure again with full outfits.
- **A gust takes a whole plant at once.** Gusts cross the land one after another, with lulls between. Each plant takes
  the gust from its root, leans downwind, swings back past upright as the gust dies, and settles. It leans more toward
  its top, bark and leaves alike, so nothing comes apart. Tall plants lean farther and swing slower. Sprays of leaves
  then tremble at their free ends, each in its own rhythm. `wind.wesl` works it all out from the time and place, and
  `plant.wesl` places each point for the color, depth, motion, and shadow passes alike.
- **Models are marked as they load.** `sprays.rs` fills the second set of texture coordinates with each point's share
  along its spray, from 0 where it's joined on, and with the plant's height and the spray's number. A plant is a model
  with leaves or blades, found by its texture names, or by file name for grass with no texture. The joined end of a
  spray is the bottom of its picture, so draw new leaf textures with the twig at the bottom. A model that already has a
  second set, such as a cabbage with a second UV map in Blender, keeps it. How far across the map a point lies is its share
  of all movement, from 0 for still.
- **Low plants part round characters.** Grass, ferns, weeds, herbs, tufts, and the low sprays of shrubs bend away from
  anything with `PlantStirrer`, keep their length, and spring back after it has gone. Tree crowns and wood don't. The
  client app puts that on characters. `stir.rs` sends the nearest 12 to every plant material in one buffer. Parting is
  only a picture: it changes nothing about walking.
- **A material that discards pixels has to leave depth to the prepass.** The graphics card can't skip hidden pixels while
  such a shader also writes depth, so every hidden leaf gets shaded in full. A new material extension with a prepass
  should call `leave_to_prepass` in `depth.rs` from its `specialize`, as foliage, turf, ground, and far trees do.
- **Nothing is drawn until all of it can be.** Bevy compiles each new mix of material and mesh in the background, one pass
  at a time. Until 2026-12-24, a mesh with depth but no color yet showed as a black shape for up to a second. Now `ready.rs`
  leaves it out until both are ready, and keeps the window empty until everything first in view is. So a new kind of
  material or mesh appears a moment late the first time it's seen, and starting the game takes longer with each one. A
  shader that fails to compile leaves its meshes out of the picture, so look for the error in the log.
- **The wood is too slow for the later DLSS goal.** The spawn point took 6.1 ms a frame at 720p and 9.7 ms at
  1440p on 2026-12-22, in the capture tool, with no characters. That suggests about 5 ms that resolution
  doesn't change, which is all the time there is at 200 frames per second.
- **DLSS isn't in the game.** It needs an NVIDIA RTX card and Vulkan. The build also needs NVIDIA's SDK, which has its
  own licence and stays out of this repository.
- **Rocks don't hold up close.** They're too simple in shape as well as soft, and have no normal map. Each
  also uses only 5 to 8% of its texture, so most of the detail is wasted. In a trial on 2026-12-22, new
  normal and roughness maps barely changed one. They need new models with new UVs, not only a detail layer.
- **Some art doesn't match yet.** Ferns, tall weeds, low herbs, and cabbages are ours. Mushrooms, bushes, and dead trees
  are still the kit's art, and bark still uses the kit's normal maps.
- **Grass and leaves are a little soft.** Temporal anti-aliasing keeps fine leaves and blades whole and steady, but shows less
  fine detail than SMAA did. It needs to know where a moving vertex was a frame ago, so a shader that moves vertices needs a
  prepass shader that says, as `foliage_prepass.wesl` and `turf_prepass.wesl` do. That puts blades in the depth that
  ambient occlusion reads, which takes each for a solid thing, so grass takes only a share of it: `OCCLUDED` in
  `lawn.wesl`.
- **Motion is unjudged.** The ground's bright flecks may look like a pattern while walking.
- **The sky hasn't been judged.** Bevy's atmosphere is physically based, so it needs testing
  against the mood.
- **Art and gameplay layout are tied together.** Model paths and plantings live in
  `crates/protocol/src/forest.rs`, which the server also uses. Adding a planting anywhere but the
  end of the list moves everything after it, including solid trees. Separate these before adding
  many models.
- **The world sandbox has its own lighting.** Its mood differs from the game's, so look
  development has to use the game's real settings.
