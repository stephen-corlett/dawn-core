# Zone pipeline

What's specific to this game about building zones: who decides, how a zone is checked, and how its
data works. [The world bible](world/bible.md) is the target, [the atlas](world/atlas.md) says how zones
fit together, and [the art pipeline](art-pipeline.md) covers a zone's art. General level design
technique isn't covered here.

Zones are open land that players explore by sight. Advice written for linear levels, such as a critical
path, keys and doors, or a steady rise and fall in intensity, only fits a dungeon or set piece inside one.

## What a person decides

The human is the design director. Work freely between these points, and don't pass one for them:

1. **The premise:** The theme, the threads, and the zone's place in the atlas, on one page. Offer
   options that are really different from each other.
2. **The layout, in grey:** Terrain, landmarks, routes, and sites as plain shapes in the real game,
   walked by them. If a place is dull in grey, fix its shape, because dressing won't rescue it.

The agent accepts the finished zone, with [the acceptance test](art-pipeline.md#accepting-art), and a person can
overrule it by walking it.

Start with the whole zone's large shapes and sight lines, then add detail from where players arrive.
Keep the plan in a brief, from [the template](world/zone-template.md). When a build changes a landmark,
change the brief too.

## Checking a zone

- **Measure:** `just zone-check` finds long gaps, blocked sight lines, and places that can't be reached.
  Passing doesn't prove that a place is good.
- **Look from a player's eye:** `just zone-view` captures each named place. Open the `in_game` capture too,
  because the real camera can hide a sight behind the player or push it off the top of the screen.
- **Walk it cold:** Give an agent only the zone's name, its starting place, and `zone-view`, and ask where
  it would go. Where that differs from the plan, the plan isn't working. It can't feel pace or see motion.
- **Give each placement a reason:** Remove anything without one. Nothing that lures or rewards a player
  comes from scatter.
- **Report misses:** Don't change a target to pass it. Only a person can agree a change.
- **Keep secrets out:** The repository is public. Spawn tables, rewards, and hidden logic never go in a
  brief, or in anything clients read.

## Classic starting zones

We measured all six World of Warcraft Classic starting zones from [pfQuest][pfquest]'s public tables of
creature and quest positions, and read each zone's [wiki page][classic-wiki]. The distances are ours, and
take running speed as 7 yards, or 6.4 m, a second from memory. One zone's hub didn't resolve, so hub
distances cover five.

- **The hub is central.** It's 0.4 to 1.3 km from where a player starts, 1 to 3.5 minutes. Most places are
  400 to 1,000 m from the hub, in every direction, and few are past 1,500 m.
- **Places are spaced, not packed.** From one place to its nearest neighbor is about 320 to 490 m. Wildlife
  fills the ground between, so the gap between creatures is about 10 to 24 m.
- **Each enemy family holds several places.** They get harder farther out, and end at a named foe.
- **Each family is a local problem.** Troggs and trolls in Dun Morogh, furbolgs and harpies in Teldrassil,
  quilboar in Durotar and Mulgore, and the Scarlet Crusade in Tirisfal Glades each have a reason to be there.
- **Mostly ordinary.** Beasts and people carry the first levels, with a few small fantastical creatures.

## Architecture

```text
assets/zones/<zone>/      Shape and dressing, as text. Clients and the server may read shape.
  shape.ron               Terrain strokes and blocked land. Both sides need these.
  dressing.ron            Mood, regions, and what grows. Clients draw it, and both sides plant it.
Server-only data folder   Spawns, quest rewards, and anything clients must never see.
docs/world/zones/<zone>.md  Why everything is where it is.
```

- **Three kinds of data:** Shape and dressing are shared, and quest secrets are server-only. Only
  clients draw dressing, but trunks and rocks stop players, so the server plants it too and keeps the
  solid things. Clients predict movement, so both sides must agree on every trunk. This also solves the known problem that art and gameplay layout are tied together in
  `crates/protocol/src/forest.rs`.
- **Terrain is a recipe:** The shape file is RON, read by `ZoneShape::parse` in `world`, which takes
  text so that the game and tools can each supply it. It's an ordered list of named strokes along
  lines. `Raise` adds height, or cuts with a negative height, and `Level` blends to one height for
  towns and roads. Fine noise is added on top, and both sides build the same result.
- **Reasons are enforced:** The parser rejects a stroke or blocked area with no reason, and reports
  every problem at once.
- **Blocked land is real:** Outlines stop movement directly, however gentle the ground looks, because
  there's no slope rule and the scarps planned so far aren't steep enough to read as walls.
- **Tools live in `world`:** `xtask` can't depend on game crates, so zone checks belong in a `world`
  example, run from `just`.
- **New crates pass the tests:** Quests and NPCs each have to pass "What makes a game module".
- **Dressing is a recipe too:** `dressing.ron` sits beside `shape.ron`, read by `ZoneDressing::parse`
  in `world`. It holds the zone's mood, and for each region its outline, ground, air, and stands, with
  named lines kept clear. Routes, sites, and places clear themselves. A shape with no dressing beside
  it is a blockout.
- **The first region wins:** Regions can overlap, and ground belongs to the first one listed that holds it.
  A region with a `band` only plants that close to the regions before it, for woods that are only seen.
- **What dressing can say:** Besides regions, it holds the sky, the `dirt` people wore, and columns of
  `smoke`. A region can have `turf`, and `dry` picks between the green and the straw floor. `clumps`
  gathers turf into tall patches with a lawn of short grass and small tufts between them, and `litter` scatters dead
  leaves over the lawn.
- **Smoke belongs to its chimney:** A column of `smoke` `rises` from `Chimney(site: "...")` or from
  `Ground(at: ..., from: ...)`. A chimney's smoke hangs on an empty node named `Chimney` in the site's model, so it
  follows the building when that's moved, turned, or remodeled. `Ground` is for open fires, and for buildings whose
  model has no such node.
- **A region can have its own light:** `light` sets the camera's exposure, sky light, bounced light,
  saturation, and contrast, and fades in with the region's air. A dark wood needs it, or its shade goes black.
- **Bounced light is written, not worked out:** `bounce` is what sunlit ground and leaves throw back into the shade. Without
  it, only the blue sky lights the shade. [Balancing sun and shade](art-pipeline.md#balancing-sun-and-shade) says how to set
  it.
- **Dirt can be worn:** `ruts` cuts two wheel tracks with puddles in their low spots, and `bend` lets a
  path stray from its line, in meters. Plants keep off the dirt where it's drawn, apart from tufts of turf that creep
  over its edges and along the crown between the ruts.
- **Models:** A site part or landmark names its `model`, whose front faces +z before its `turn`. Without
  one, it's a grey block.
- **Boxes where circles won't do:** A site part is solid as one circle, or a row of them. A building
  needs closer than that, so a part can list `boxes`. Any `Wall` or `Step` replaces its circles, while
  a part that lists only shapes for the camera keeps them. Each has an `at` and a
  `size` along the model's own X and Z, and turns and scales with the part. A `Wall` stops players at
  any height. A `Step` is walked up onto, with its top `height` above the ground at the part's middle
  and a short slope round its edges. Only walking feels a step: the drawn ground, turf, and props stay
  on the terrain. Leave no gap between walls narrower than a body, or overlap them.
- **Shrubs stop players at the wood:** A stand or a site part can give `stem_radius`, how far a shrub's
  woody stems reach from its middle at the model's own size. Players can't walk through that circle, and
  the leaves past it brush by. A site part keeps it even when it's `walkable`. Measure it from the wood
  in the model, between the ground and about 1 m up, and go by where most of the wood is, not the tip of
  every cane. Don't use `solid_radius` for a shrub: that also keeps it out of sight lanes and small plants
  out of it, so everything planted after it moves. Ferns, weeds, herbs, and grass have neither.
- **Low solids have a top:** A brush pile, a fallen limb or a cut trunk can be walked or jumped over, so a
  stand lists `solid_boxes`, each a `StandBox` with an `at` and a `size` along the model's own X and Z, a
  `top` above its foot, and a `turn` for a limb that forks off at an angle. They turn and scale with each
  plant, and like `stem_radius` they change nothing about what grows. A site's part lists `Low` boxes with
  the same `at`, `size` and `top`, in metres above the ground at the part.
  - A top no more than `step_height` above a player's feet is ground, and they walk up onto it. A higher
    one blocks like a wall, until a jump brings their feet within a step of it. Then they can stand on it,
    cross it or walk off.
  - A stump or a rock stays round. Its stand gives `top`, how high the circle of `solid_radius` rises,
    and for a dome, `peaks`: smaller, higher circles within it. Where a rock's stone reaches past
    `solid_radius`, it gets a wider, lower circle in `peaks`, which can sit off the middle. Don't widen
    `solid_radius` for this: it also decides what grows where, so plants would move. A site's part
    lists `LowRound` with an `at`, a `radius` and a `top`. These change nothing about what grows.
  - Everything with no top blocks at any height. Give a top only to something a player could stand on
    without opening a way over a fence or a wall.
  - Follow the model to within about 0.2 m across, and 0.1 m up on a flat top or 0.2 m on a rock. Leave
    thin parts out, overlap shapes that meet, and give a mound a low rim round a higher middle.
  - The camera ignores them.
- **What stops the camera:** The camera doesn't test meshes, so a building says what blocks it. A
  `Wall` with a `height`, such as `Some(3.4)`, blocks the camera up to there, and one with none, such
  as a bench, doesn't block it. Four more shapes block only the camera: `Mass` is a box `from` one
  height to another, `Round` is the same for a round trunk, `Gable` is a roof with its ridge along X, which can have hipped ends, and `Shed`
  is a roof with one slope. A `Gable` with a `shell` has open air under it, for a roof that overhangs
  an end wall. Cover a roof to within about 0.3 m. Plants and props don't block the
  camera, apart from a trunk so wide that it fills the view where players often are.
- **Lures stay open:** `lure_clearance` keeps tall plants off the line from each site to where it's first
  seen.
- **Dressing streams:** Models exist only near the camera, in cells of one stand each, and load farther
  off than they're drawn, so loading never shows.
- **Detail falls in steps that fade:** A plant is its real model, then a simpler one that `simpler.rs`
  cuts down from it once it has loaded, away from the main thread, then a merged stand-in for trees or
  nothing for the rest. Each fades into the next by its own distance, never a cell at a time. The fade
  is a dot pattern, which shows wherever two versions differ, so a simpler model has to keep its
  outline, and a tree's has to keep its clumps, gaps, and limbs too. A tall tree keeps every spray of
  leaves as one triangle, and its wood loses points without moving the ones left.
- **Turf thins out:** Each blade goes at its own distance, and the ones left widen to cover for it, so
  a field has no edge. The ground takes on the turf's color over the same stretch.
- **A model's fade can't change:** Adding or removing a `VisibilityRange` on something already drawn
  made near trees vanish in Bevy 0.20.1, so each model keeps the one it's spawned with.
- **Air follows a place:** A region can have air of its own, which takes over across a set depth in
  from its edge. Fog distances blend by ratio, so the change feels even from 120 m to 9 km.

## Rendering limits

From [the scale test](world/scale-test.md), unless noted:

- **Trees are the limit:** Real trees cross 200 frames per second at about 5,000 in a view. Ground detail
  and stand-ins cost almost nothing.
- **Shadows:** Three layers reach 3 km at a cost of 5 to 10%. Two lose the trees' shadows, and four miss the
  target. If margins get thin, drop small things from distant shadows first.
- **Seeing over forest:** Seeing over 15 m trees takes about 190 m of open ground for a 240 m tentpole, and
  375 m for a 120 m one.
- **Large coordinates:** 32-bit floats are accurate to about 1 mm at 10 km and 8 mm at 100 km, so zones
  joined into one world may need a floating origin.

## What's built

| Tool | What it does |
|---|---|
| `just dev-zone <shape>` | Walks a zone in the real game. The forest is still the default. |
| `just zone-view <shape> <folder> [views]` | Captures a zone. Name views to capture only those. `x,z,to_x,to_z` is a player's view from a spot, and a fifth number looks that high above the target. `walk,x,z,to_x,to_z` saves frames along a walk, for finding things that appear suddenly. |
| `just zone-check <shape>` | Counts landmarks, sites, and vignettes. Fails a site that crowds a place, cuts a sight line, or can't be reached. Says where each route's longest gap starts, and finds the longest walk and the open ground with nothing in view. |

Not built yet:

- **Sound at a point:** Needed for lures that are heard. The workspace turns Bevy's audio off.
- **Seamless joins between zones:** Needed by the second zone.
- **NPC and quest game modules:** Needed for playable quests, but not for placing them.

A person hasn't judged ground tile changes or tree stand-ins in motion.

[pfquest]: https://github.com/shagu/pfQuest
[classic-wiki]: https://warcraft.wiki.gg/wiki/Elwynn_Forest_(Classic)
