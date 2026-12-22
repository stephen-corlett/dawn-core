# Zone brief: Oakhallow

The human starting zone, levels 1 to 10. Older gate log entries call it `first-zone`. See
[the zone pipeline](../../zone-pipeline.md). Keep this short, because a brief that needs reading
twice won't be followed.

## Premise

Gate 1, passed. This is premise D, the half-cut oak, changed as the Decisions say.

- **Request:** "Design the first zone of the game." This is where a new player starts, on foot at
  6.4 m/s, with a 15 to 30 minute natural route. The signed-off art bible already has a forest mood
  (warm low sun through haze, muted greens, warm earth), so at least one premise should use it, but
  the options don't all have to. The bible's high fantasy, grounded tone applies. Because no zone is
  before it, it also has to establish the world and show a player that following what they see pays
  off.
- **Theme:** Peasants struggle with hunger, theft, and fearsome creatures. The army is away at war
  and has no time for trouble at home, so aspiring adventurers step in.
- **What happened here:** These hamlets have always lived off the wood, fattening pigs on acorns and
  grinding acorn flour in lean years. Three years ago the crown's timber gangs came for keels and
  siege engines, stripped the oaks from the hillsides, and hauled them to the city. Then they started
  on the great oak, the oldest tree anyone knows of, and were marched to the war before they finished.
  - **What the felling left:** Ragged fells of grey stumps and bramble on the hillsides, between dark
    blocks of standing wood. Rotting log stacks that nobody came back for. An empty felling camp.
  - **What the hauling left:** The log road, rutted deep, running out of the wood towards the city.
  - **What the unfinished cut left:** One huge wedge in the great oak's trunk, with the scaffolds
    still against it.
  - **What the lost acorns left:** Broken pens, and empty smokehouses. Ground rooted up along the
    wood's edge by pigs that were let go because nobody could feed them.
- **What's happening now:** The great oak bears the last big crop of acorns, and every hamlet depends
  on it. Stores are low, the road to the city isn't safe, and no help is coming.
- **Threads:** Each stands alone, in any order.
  - **Hunger:** Pigs turned loose have gone wild and grown huge, and they're rooting up the last seed
    patches. A swineherd wants her best sow back before she's lost for good.
  - **Theft:** Deserters from the timber gang live in the felling camp, and raid hamlets for what
    little is stored.
  - **Creatures:** The felling drove a troll out of the old wood, and it now sleeps by the log road and
    takes a pig a week. Wolves came down after the pigs, the stumps are waking, and boggarts have the
    mill. See [Enemies](#enemies).
  - **People:** Children gathering acorns around the great oak have to go farther each day, and one
    family's haven't come home.
- **The way through:** A new character starts at a swineherd's home at the back of the wood, about as
  far from the city as the zone goes. It's one house and a broken pen, not the main town. Pig bells
  and a worn path lead to the first fell, which shows the great oak and, in the fold below, the smoke
  of the main town, which is small. The zone then runs across the fells, up to the oak's high ground,
  and down the log road. A player reaches the city near the far end.
- **The tentpole:** The great oak, a plain old tree with no glow, about 120 m tall on high ground. A
  player steps out of dim wood onto a bright felled hillside and sees it standing alone across the
  fells. The wedge in its side only shows on the walk up.
- **The city:** A distant shape, with only a direction and a rough size. It lies past the zone's far
  end, the way the log road runs, and it's about 1 km across with walls and towers about 60 m tall. It
  first shows from the oak's high ground, as a long, low band with smoke.
- **The question:** How will the people living under the great oak get through the winter?
- **Who lives here:**
  - **Hamlet families:** They want to reach spring. They've fenced seed patches among the stumps, and
    worn paths from each hamlet to the oak.
  - **Deserters:** They want food, and not to be sent back to the war. They've left smoke over the
    camp, broken stores behind them, and a red rag wherever they've claimed something.
  - **Wild pigs:** They want food, and root up the wood's edge and the seed patches.
  - **Wolves:** They want the pigs and the last flock, and den at the top of the first fell.
  - **Stumplings:** The stumps of the felled oaks, waking small and spiteful. They want their acorns back.
  - **Boggarts:** They want still water and to be left alone, and the silted mill gave them both.
  - **The troll from the old wood:** It wants a new home, and has made the log road dangerous.
- **The feeling:** People need you here, and the world is bigger than you knew. It goes from shelter
  in the wood, to loss on the fells, to awe at the oak, to the pull of the city ahead.
- **Place in the world:** The first human zone, with a fixed level range, 6.4 m/s on foot, and the
  human city at its far end. The proposed row in [the atlas](../atlas.md) is in the gate log.
- **Mood:** The art bible's forest: warm, low sun through haze, deep but readable shadow, muted greens,
  and warm earth. Standing wood is dim and close. Fells are brighter, with grey stumps, bramble, and
  thinner haze so the far view works, which needs fog that follows a place. Haze stays warm, because
  [the art bible](../../art/bible.md) rejected white, even light.

## Skeleton

Gate 2, laid out again on 2026-12-22 from the enemies outward. The integrator (Claude) did it, because a
person asked for it to be solved independently, and a person has since passed the layout. The gate log
entries of that date say why, and older entries use older positions.

It's still layout 2, the bent valley. What changed is that nothing useful was more than a walk past
empty ground, so the empty ground came out, and the troubles went in. Positions are in meters, with x
east and y north. `shape.ron` has the exact ones, and `just zone-check` measures it.

![Map of Oakhallow, showing which enemy holds which part, with routes, signposts, and blocked land](oakhallow-skeleton.png)

- **Way in:** Swineherd's home, 384, 690, at the valley's dead top end.
- **Way out:** Shut gate, 2624, 2798, where the log road meets the crown's palisade. It stays shut until
  there's a city to open it onto, so a player turns back or recalls here. The brow, 2624, 2757, hides the
  city until a player is nearly on it.
- **The city:** Outside the zone, the way the road runs. It moved with the zone, so it's still about
  1.5 km from the brow.
- **Tentpole:** Great oak, 2035, 1547, 120 m tall, on the end of the spur in the valley's elbow.
- **Major landmarks:** The felling camp in its side valley, by its smoke. The stump knoll,
  1695, 618, with a watchtower and black smoke. The cross-spur, which bends the north leg.
- **Hub:** Main town, 1175, 720. It kept its full size. Seven of the ten places enemies hold are within
  850 m of it, and lie on three sides.
- **Regions:** Back wood, upper fells, valley floor, oak spur, log road, and last rise, with the same kits
  as before, plus `threats` wherever an enemy is.
- **Routes:** Seven, and the last three are new. They make loops, so a player who walks out one way has
  another way back.

| Route | Goes | Length | Time |
|---|---|---|---|
| The natural route | Home, first fell, town, crest, oak, landing, gate | 4.1 km | 10.7 minutes |
| Round the bend | Town, the valley road, the bend, the landing | 2.1 km | 5.4 minutes |
| The camp's haul road | The bend to the deserters' hideout | 0.6 km | 1.4 minutes |
| Up the knoll | Town to the lookout | 0.5 km | 1.4 minutes |
| The wolves' hill | First fell, the fold, the den | 0.7 km | 1.8 minutes |
| Along the ridge | The den, the snarl, the crest | 0.6 km | 1.7 minutes |
| The low ground | Town, the mill, behind the knoll, the wallow, the bend | 1.5 km | 3.9 minutes |

- **Blocked land:** The old wood on the spur, the scarps on the south and east, and now the thick of the
  back wood on both sides of the path, and the wood on both sides of the last climb. None
  of that had anything in it.
- **Always something in view:** From 90% of the open ground, a site, a signpost, or smoke is in view. Three
  things do that work:
  - **Marks on the skyline:** The den's crag, the snarl, the watchtower, and smoke. Black smoke means
    trouble, and pale smoke means someone's cooking.
  - **Signposts:** Nine, one wherever a path forks. Each board points at the real place, and has a
    picture and no words: a roof, an oak, an axe, a wheel, a crown, or a wolf between two red bars.
  - **Trails:** Bones uphill to the den, moved stumps up to the snarl, reed men towards the mill,
    flattened fences to the wallow, red rags to the hideout, and stripped trees down the log road.

## Enemies

Which creatures live here, what trouble each makes, and where. No enemy is built yet, because there's no
combat or creature module. These are the places they go. Spawn counts, abilities, and rewards never go
here, because the repository is public. Levels are a guide for the module that will own them.

Each family starts near the hub and gets harder farther out, and ends at a place with a named one.

| Family | Levels | The trouble it makes | First sign | Then | Its home |
|---|---|---|---|---|---|
| Gone-wild pigs | 1 to 6 | They eat the seed that spring depends on | The torn collar and the rooted ground, in the back wood | The seed fields, the byre, and the pig run | The wallow, where the lost sow is |
| Wolves | 2 to 8 | They followed the pigs down, and are taking the last flock | The wolf board on the first fell's sign | The shepherd's fold, then the ewe on the hill | The den, on the skyline over the town |
| Stumplings | 3 to 7 | The felled oaks are waking. They take acorns, tools, and anything on wheels | The seed patch, and the stump that walked | The stopped cart and the children's hide | The snarl, on the ridge |
| Boggarts | 5 to 8 | They hold the mill, so there's no acorn flour | The reed men, facing the town | Black pools where there were none | The silted mill |
| Deserters | 4 to 9 | They tax the road, burned the log yard, and rob the hamlets | The black smoke on the knoll, from the first fell | The toll, the ransacked yard, and the rag on the haul road | The hideout, in the old felling camp |
| The troll | 10 | It takes an ox or a pig a week, and shuts the log road | The bell tree | The ox road, two stripped trees, the lost wagon, and the cracked bones | Where it sleeps |

- **Fantasy, kept low:** Half the families are animals or people. Stumplings and boggarts are small and
  local, and the troll is the only big creature.
- **They touch each other:** The pigs drew the wolves. The felling woke the stumps and moved the troll. The
  boggarts' mill and the pigs' digging are both why people are hungry, and hunger is why the deserters
  steal. The trapper's stand sits where a player can see both the den and the snarl.
- **Empty ground is on purpose:** Most places an enemy holds are 230 to 530 m from the nearest
  other one, and the troll's lair is 1.2 km from any. Between them there's
  room for wildlife and a small scene or two, so the walk is quiet but points somewhere.

## Sites

Gate 4. One row per site or vignette.

| Name | Region | Kind | Lures from | Reward | Story it shows | Quest it starts |
|---|---|---|---|---|---|---|
| The swineherd's holding | Back wood | Site | The spawn point, with the house 28 degrees left of the path and the pen on the right | Knowing what she lost, and that the way on is the way it went | A house with someone in it, and a pen burst from inside at the corner facing the path | The lost sow |
| The torn collar | Back wood | Vignette | The path 52 m short of it, by the sound of a bell swinging, since the wood hides anything far | Proof the path is the right way | Something heavy ran up the path, caught on a snag, and tore free | None. It's a step on the lost sow |
| The smokehouse | Back wood | Site | The path 78 m short of it, by a chimney in a gap of light, 55 m to the left | A first look at how little is left, and a second thread | Its door forced and its bar snapped, with dropped sacks trailing back to the path | Who forced the smokehouse |
| The rooted ground | Back wood | Vignette | The path 59 m short of it, where the ground starts to climb | The first sense of how big the pigs have grown | Long furrows, past a trunk rubbed bare at shoulder height | None. It's a step on the lost sow |
| The last stump | Back wood | Vignette | The path 59 m short of it, by the light at the wood's edge | The reason for the bright, empty hillside ahead | A last stump and a trunk cut and left, beside an oak marked for felling and never cut | None |

The Reward column says only what a player gets from going and looking. No item, spawn, or quest reward
is named here, because the repository is public.

The bible's "from 200 m" doesn't apply here, because "Forest is enclosed" does. Every lure in the back
wood works from under 85 m, inside today's forest fog, and uses light, sound, or the path.

The integrator placed the rest on 2026-12-21, after a person asked for a finished zone and delegated
the art decisions, and added the enemies' places on 2026-12-22. Nobody has signed them off. The distance
is how far off a player first sees each. A waymark is a signpost, and counts as neither a site nor a
vignette.

| Name | Region | Kind | First seen | Story it shows |
|---|---|---|---|---|
| Oakhallow town | Valley floor | Site | 117 m | The hub: a square with a well under a meeting hall, fifteen roofs, and smoke from every hearth that still has something to cook. Two stalls stand nearly bare, so a player sees the hunger before anyone says it |
| The seed fields | Valley floor | Vignette | 107 m | The last seed in the valley, fenced with everything they had. One corner is rooted up from outside, by something that went under the rails |
| The gang's leavings | Upper fells | Vignette | 31 m | The first thing on the first fell: good oak cut, stacked, and left to rot for three years. Someone wanted this very badly, and then didn't |
| The seed patch | Upper fells | Vignette | 48 m | A family's patch among the stumps, fenced to the knee. The rows are pulled up by the root and dragged off, and two of the stumps beside it weren't there last week |
| The crest camp | Upper fells | Vignette | 31 m | A cold fire and a lean-to at the top of the walk, where children gathering acorns wait for each other. One basket's worth is spilled and nobody has come back for it |
| The knoll's lookout | Stump knoll | Vignette | 43 m | A tower of rough poles on the only hill in the valley, with a red rag on top. It shows from the first fell, the town, and the road, so a player knows they're being watched long before they know who by |
| The byre nobody rebuilt | Valley floor | Vignette | 85 m | A byre with its fence pushed flat, all of it one way. The pigs came down off the knoll side and went through, and the family took what was left to town |
| The shuttered farm | Valley floor | Site | 149 m | A farm with its shutters closed and its wall kept up. They meant to come back, so the hay's stacked and the cart is under cover |
| The deserters' toll | Valley floor | Site | 27 m | The gang's bogged wagon, with sharpened stakes either side of the road and red rags over them. It's the first place a player meets the deserters, and it says what red cloth means before they see it anywhere bigger |
| The bend farm | Valley floor | Site | 86 m | The last farm on the valley floor. Its barn is empty and its door is barred, but there's smoke, so someone is watching from inside |
| The ransacked yard | Valley floor | Site | 72 m | Where the hauling turned north. The town's last sawyers were still working it until this week. Two stacks are burnt and one still smokes, the crates are split, and red rags are up. The black smoke shows from the knoll and the oak |
| The deserters' hideout | Felling camp | Site | 104 m | Rows of slack tents round one live fire, behind a wall of stakes and a watchtower. Everything taken in the valley ends up here, and the sacks by the biggest tent have the town's knots in them |
| The wound | Oak spur | Site | 98 m | The wedge they cut before they marched, big enough to stand a house in, with the scaffold still against it. People leave sacks under it, because the tree still drops acorns |
| The landing stacks | Log road | Vignette | 52 m | Six years of an oak wood's growth, stacked by the road and gone soft. Moss has taken the ends |
| The old boundary | Upper fells | Vignette | 29 m | A field wall older than the road, broken through where the road was driven. The hamlets' land used to run this far |
| The last look back | Oak spur | Vignette | 41 m | A bench somebody carried up, turned to the valley they came from. It's the end of the fells, and the first step under the oak |
| The acorn children's cart | Oak spur | Vignette | 32 m | A child's cart by the track, half full of acorns, and small sacks set in a row. Nobody's here. A drag mark crosses the track below it |
| The charcoal burner's | Log road | Vignette | 71 m | A lean-to beside a clamp of smoking earth. Whoever tends it keeps out of sight, but the fire's been fed today |
| The bell tree | Log road | Vignette | 138 m | Where the road goes in under the trees, people have hung what's left of their herds: collars and bells, one for each pig that walked in and didn't walk out |
| The wrong-way scarecrow | Stump knoll | Vignette | 42 m | A scarecrow on a bare hill with nothing to guard. It faces the town, and from the top of the knoll it looks like a sentry |
| The spilled load | Log road | Vignette | 48 m | A load that got away from its team on the last of the hill. The trunks lie where they rolled, and one of them went through the wall at the bottom |
| The split pine | Log road | Vignette | 39 m | A pine split top to root, and the brush round it flattened one way. It's the first sign on the road that something big comes through here |
| The lost wagon | Log road | Vignette | 16 m | A trader's cart on its shafts across the ditch, with the goods pulled out and the traces chewed through. Something took the ox and left everything else |
| Where it sleeps | Log road | Site | 45 m | The troll's lair: whole pines torn up and leaned together with their roots in the air, hung with the collars and bells of what it has eaten. Trees lie flattened outward from it, under the spur's nose |
| The crown's milestones | Log road | Vignette | 41 m | Two marked trunks set up as gateposts where the road leaves the narrows, with the crown's mark cut deep. They're the only thing on the road that's been looked after |
| The tally post | Last rise | Vignette | 43 m | The first of the crown's posts along the road, with marks for every load that passed. The last week has only three |
| The tally fence | Last rise | Site | 45 m | The crown's fence, built to count its oak out, and barred from the city's side. People have waited here. The city shows through the bars, and it's no use to anybody |
| The shepherd's fold | Upper fells | Site | 96 m | The last flock in the valley, walled in stone with pelts hung out as a warning. One wall is down and the drag marks run uphill. It shows where the wolves come from, and that people are losing |
| The ewe on the hill | Upper fells | Vignette | 95 m | Bones and wool strewn uphill of the fold, in a line. A player who follows the line is already walking to the den |
| The den | Upper fells | Site | 152 m | A split crag at the top of the fell, where the old wood starts, with a low black gap under it and bones trodden into the ground. The wolves came down off the high wood after the pigs. It stands on the skyline over the fold and the town, so the howling has somewhere to come from |
| The trapper's stand | Upper fells | Vignette | 85 m | A lean-to on the ridge between the den and the snarl, with more pelts than one trapper can carry down and a fire just lit. Whoever sits here can see both |
| The stump that walked | Upper fells | Vignette | 59 m | An empty hole, a scrape across the grass, and a stump at the end of it standing on its own roots. It's the first proof that the fells aren't only stumps |
| The stopped cart | Upper fells | Vignette | 57 m | A family's cart on the way to the oak, with roots grown round its wheels overnight. Nobody was hurt. The acorns are gone |
| The snarl | Upper fells | Site | 142 m | Roots of a hundred stumps, knotted into a crown as tall as a barn, with a way in. Rakes, wheels, and fence rails hang where they were taken. The felled oaks are waking small and spiteful, and they gather here with everything they've pulled up |
| The reed men | Valley floor | Vignette | 89 m | Figures of reed and bone, stood in the wet ground beyond the last fields and turned to face the town. Nobody in town made them |
| The silted mill | Valley floor | Site | 142 m | The hamlets ground their acorn flour here until the race silted up and the pool went black. The wheel has dropped off its axle, the roof is half gone, and there are lights in it at night. Boggarts have moved in, so there's no flour, and that's half the hunger |
| The pig run | Valley floor | Vignette | 38 m | Two fences and a hedge bank gone through in one straight line, as if they weren't there. The line points at the wallow |
| The wallow | Valley floor | Site | 146 m | A hollow churned to soup, ringed with trunks rubbed bare to a man's shoulder. The gone-wild pigs of every hamlet lie up here, and the swineherd's sow is the biggest of them. The bare trunks stand up white from the farm and the knoll |
| The rag on the haul road | Valley floor | Vignette | 92 m | A red rag over a cart lying on its side, halfway up to the camp. It's a warning, and nobody's hiding it |
| The children's hide | Upper fells | Vignette | 50 m | A lean-to under the oak's far side with acorns laid out in rows, small enough that no grown hand did it. It's the last place the missing children were, and the ground round it has been pulled about by roots |
| The lookout's back way | Stump knoll | Vignette | 78 m | A red rag at the foot of the knoll's blind side, with sacks waiting to be carried up. This is how the tower gets fed without the town seeing |
| The ox road | Log road | Vignette | 30 m | A trader's cart with its shafts bitten through, the bones of the ox that pulled it, and a tree beside them stripped higher than any pig could reach. It's the troll's first mark, and it stands where the road leaves the farms |
| The second stripped tree | Log road | Vignette | 70 m | The same marks as by the ox's cart, a little higher, with a collar hung on the stub. It isn't only passing through |
| The cracked bones | Log road | Vignette | 61 m | Bones by the road in a heap, licked clean, and a pine broken off at the height of a roof. The lair is round the next bend |
| The first fell's sign | Upper fells | Waymark | 27 m | Where the path out of the wood opens. The town is one way, the oak another, and somebody has added a wolf |
| The fell lane sign | Valley floor | Waymark | 63 m | Behind the town, where the lane starts up the hill |
| The valley road sign | Valley floor | Waymark | 28 m | At the town's east end, where the road and the fields part |
| The mill turning | Valley floor | Waymark | 73 m | Halfway to the knoll, where carts used to turn off for the mill |
| The fold sign | Upper fells | Waymark | 69 m | Where the track from the town meets the track from the wood |
| The crest's sign | Upper fells | Waymark | 38 m | The top of the first climb, with the oak ahead and the ridge behind |
| The bend's sign | Valley floor | Waymark | 62 m | Where the valley turns north |
| The crown's last sign | Last rise | Waymark | 74 m | On the bare rise, where the road can be seen but not where it goes |
| The landing's sign | Log road | Waymark | 49 m | Where the track from the oak meets the log road |

## Quests

Gate 4. Only the hook: where it starts, and which existing places it uses. Rewards, spawns, and
anything else clients must never see stay out of this file, because the repository is public.

| Hook | Source | Starts at | Uses | Thread |
|---|---|---|---|---|
| The lost sow | NPC at her home | The swineherd's holding | The torn collar, the rooted ground, and the first fell, where the trail leaves the wood | Hunger |
| Who forced the smokehouse | Situation, found by exploring | The smokehouse | The dropped sacks, then the first fell and the main town, where the question can be asked | Theft |
| Seed for spring | NPC in the square | Oakhallow town | The seed fields and the seed patch, both rooted up from outside | Hunger |
| Whose sacks are these | Situation, found by exploring | The knoll's lookout | The lookout's back way, the toll, and the deserters' hideout, where the sacks have the town's knots in them | Theft |
| The empty yards | NPC at the bend farm | The bend farm | The byre nobody rebuilt and the shuttered farm | Hunger |
| Late with the acorns | NPC under the oak | The wound | The crest camp, the children's hide, the acorn children's cart, and the snarl | Creatures |
| What took the ox | Situation, found by exploring | The lost wagon | The ox road, the bell tree, the stripped trees, the cracked bones, and where it sleeps | Creatures |
| No flour | NPC in the square | Oakhallow town | The mill turning, the reed men, and the silted mill | Hunger |
| The last flock | NPC at the fold | The shepherd's fold | The ewe on the hill and the den | Creatures |
| The sawyers' yard | Situation, seen by its smoke | The ransacked yard | The rag on the haul road and the deserters' hideout | Theft |
| The stump that walked | Situation, found by exploring | The seed patch | The stump that walked, the stopped cart, and the snarl | Creatures |

The integrator proposed all but the first two. They wait for a person, and for the NPC and quest modules.

- **Directions a person would give:** "She went up the path towards the light." The pen, the collar, and
  the furrows all lie along that way, so nothing needs a marker.
- **A stuck player:** Each hook stands alone. A player stuck on the sow has the smokehouse's question,
  which leads to the town rather than the fells, and the hub's threads are there after that. The wood
  has one way out, so both threads pass the first fell, and it's where they first go separate ways.
- **Not used:** The notice board in the square has pictures on it, and no quest yet.

## Dressing

Gate 5. Every region is dressed, in `dressing.ron`, which gives each one's reason. A person chose the
straw haze, the thinned shrubs, the dirt path, and the grassy floor. The integrator chose the rest.

- **Kits:** `common` (building materials), `rural_human` (buildings and farm things), `fell` (what the
  gangs left), and `oakhallow` (the oak, the fence, the city, and the beast's marks). Models are built by
  `tools/art-bake/kit`.
- **Regions:** The back wood, felling camp, stump knoll, upper fells, valley floor, oak spur, log road, and
  last rise are walked. The thicket, old wood, and country around are only seen.
- **The thicket:** Bramble and fallen trunks, 26 m deep, where the old wood starts. It tells a player from a
  distance that there's no way through, so blocked land never looks open.
- **Lures:** Nothing tall grows within 7.5 m of the line between a site and where it's first seen. Small
  sites off the path have a worn trail to them.
- **Scatter:** Shrubs and tall grass are sparse and small, so fights have room.
- **Mood:** Open air `(0.79, 0.72, 0.58)` from 150 m to 8 km, and wood air `(0.68, 0.62, 0.46)` from 14 to
  190 m. It's the straw a person chose, brightened by the integrator, because shadows were crushing to
  black. The log road's air is greyer and closer.

### Art requests

Each is a starting point for `art-integration`. A new kit starts with a calibration batch of three
models, so each group's first three are its batch.

| # | Request | Purpose | Kit | Size | Seen from |
|---|---|---|---|---|---|
| 1 | Green twisted-tree crowns and bushes. Done, see [its brief](../../art/briefs/oakhallow-green-crowns.md) | Replaces the red that fights the brief's muted greens | Forest biome | A texture, or new model files that use it | 5 m to the fog |
| 2 | Far tree | Reads as a wood, not as separate shapes | Forest biome | 11 to 17 m tall | 110 m to 3 km |
| 3 | Swineherd's house | Someone lives here | Rural human culture | 9 by 7 by 5 m | 40 m at spawn, then 5 m |
| 4 | Pen rails, whole and burst | It burst from inside, at the corner facing the path | Rural human culture | 16 m and 7 m runs, 1.1 m tall | 40 m, then 5 m |
| 5 | Smokehouse | The first look at how little is left | Rural human culture | 5 by 5 by 4 m, with a 7.5 m chimney | 78 m through fog, then 5 m |
| 6 | Forced door and snapped bar | Someone forced it | Rural human culture | 2.2 m door, 1.6 m bar | 12 m |
| 7 | Sacks, whole and split | A trail back to the path | Common | 1 by 0.7 m | 30 m, then 5 m |
| 8 | Torn bell collar | Tells the story once a player is there | Signature | 0.7 m | 12 m, then 2 m |
| 9 | Rubbed trunk | The marks are too high for any pig | Signature | A standing tree, bare from about 1.5 to 2.6 m | 59 m |
| 10 | Tree with the crown's mark | It was marked and never cut | Signature | A standing tree | 59 m |
| 11 | Furrows and scrape | Something heavy passed, and pigs have been here | Signature | 6 to 9 m long, under 0.5 m tall | 59 m, and 12 m for the scrape |
| 12 | Oak stump | The felling stopped here, and it's the fells' main shape | Fell biome | 1.8 m wide, 1 m tall | 59 m, and hundreds on the fells |
| 13 | Cut trunk | Left in the middle of the job | Fell biome | 10 m long, 1 m tall | 59 m |
| 14 | Bramble | The fell starts at the wood's edge | Fell biome | About 1 m tall | 50 m |
| 15 | Bell | The collar's lure | Sound | One swinging bell | 52 m by ear |
| 16 | Town smoke | The first fell's second sight. Waits on the valley floor | Effect | 40 m column | 570 m, 61 pixels |
| 17 | Hero oak | The tentpole. Waits on the oak spur | Signature | 120 m tall, 100 m crown, wedge 11 m wide | 1.8 km, and the wedge from 270 m |
| 18 | Dirt path and forest floor | The path reads as man-made, and the floor as grassy, pebbly, and weedy | Forest biome | Two tiling ground textures, about 8 m a tile | Underfoot to the fog |

Everything here is done except request 15, the bell. No approved library offers sound, and the
workspace turns Bevy's audio off. Until it exists, a trail leads to the torn collar instead.

## Targets

Copied from [the world bible](../bible.md), plus any change a person has agreed for this zone.

| Target | Value | Measured |
|---|---|---|
| Natural route | 15 to 30 minutes | 10.7 minutes, 4.1 km between stops in straight lines, a miss. The zone was shrunk on purpose, with a person's leave. The other six routes add 15.6 minutes one way |
| Blocked share of the footprint | 40% to 60% | 27.0%, a miss. `zone-check` measures a square round everything authored, including the country past the fence. Not measured on the walkable zone's own footprint |
| Longest gap with nothing new to notice | 60 to 90 seconds, 385 to 575 m | 61 seconds on the natural route, 60 on the ridge, and 46 or less elsewhere. `zone-check` can't see trees |
| Longest gap between sites | 3 to 5 minutes, 1.2 to 1.9 km | 2:36 on the natural route and 2:39 round the bend, so closer than the range |
| Longest gap between changes of region | 8 to 10 minutes, 3.1 to 3.8 km | Under the range, because the zone is smaller |
| Places with no next thing in view | None | `zone-check` lists the main town, because it counts the roofs round the square. The oak shows from the square in a capture |
| Longest walk with nothing ahead | 20 seconds, `zone-check`'s own limit | 24 seconds on the log road and 22 on the oak path, both misses. 12 or less elsewhere |
| Open ground with something in view | 90%, `zone-check`'s own limit | 90.2% |
| Frame rate | 200 on average at 720p | 220 to 410 in the last captures, one view at a time. Not measured with other players or creatures |

## Decisions

Choices a person made, and why. Only a person adds to this list.

- **2026-11-01, rejecting premises A to C:** "I should have pointed out that our game structure will
  be leveling based like wow. The enemies in zones will be relative to your level. We're building the
  starting zone for humans. This zone will be set near to the city of the humans (TBD). Near to the
  city the problems are small scale. The military is off fighting wars and doesn't have the time for
  the small problems at home. Please take another stab at this. I'm thinking zones will have a theme
  like this but not a singular story line. I'm thinking zones will have themes in this case the
  peasants of this zone struggle with hunger, theft, and fearsome creatures. As aspiring adventurer
  we need to step in help the people out."
- **2026-11-01, premise:** "D: The half-cut oak".
- **2026-11-01, levels:** "Fixed zone ranges".
- **2026-11-01, first steps:** "We shouldn't be near the city. The player should arrive at the city
  near the end of the zone. We should start at a small encampment or home, not the main town of the
  zone or anything."
- **2026-11-01, the city:** "Distant shape only".
- **2026-11-01, the oak:** "Make it smaller", around 120 m, on high ground to help it read.
- **2026-11-01, the name:** "Oakhallow". On the first list: "It's the friendly zone of the humans
  bordering the city gates. It wouldn't be named after current conflicts its facing."
- **2026-11-01, the far end:** "A road ending at a rise".
- **2026-11-01, the city:** "Its own place" in the atlas.
- **2026-11-01, levels and gate 1:** Levels 1 to 10. "Yes, gate 1 passes".
- **2026-11-01, layout:** "2: The bent valley".
- **2026-11-01, the road's end:** "Climb to the brow". This replaces stopping below the rise.
- **2026-11-01, the barrier:** "Crown palisade and gate".
- **2026-11-01, the palisade:** "80 m past the crest", with a barred gate.
- **2026-11-01, why it's shut:** "Keep the tally fence". The gangs built it to count crown oak out, and
  barred it from the city side when they marched to the war.
- **2026-11-01, the zone's end and gate 2:** "Yes, for now". The view of the city counts as the next
  thing, and gate 2 passes. Players turn back or recall until the city exists.
- **2026-11-01, the long stretch:** "Yes, regroup it". The bare rise joins the upper fells.
- **2026-11-02, the calibration slice:** "Grow to hold the oak".
- **2026-11-02, the slice's edge:** "Add a temporary bank", removed when the slice grows.
- **2026-11-02, the knoll view:** "Gate 5 keeps the valley clear". Dressing leaves the line from the
  first fell to the knoll open.
- **2026-11-02, hills in `zone-check`:** "Yes, count hills".
- **2026-11-02, the first walk's fixes:** "Yes, make all three": facing the route, drawing routes and
  places, and a lower starting camera.
- **2026-11-02, the zone's size:** "So one thing I'd say is for a starting zone 5km might be too long.
  Maybe we should be looking more at 3km." Then "Yes, scale to 60%".
- **2026-11-02, gate 3:** "Gate 3 passes", at 60%. That also accepts gate 2's numbers at the new size.
- **2026-11-02, the back wood's sites:** "Keep all five". That keeps the two sites and three vignettes as
  placed, with the smokehouse forced by deserters, the house in view at spawn, and site names floating
  over the blocks for the walk.
- **2026-11-02, gate 4:** "Gate 4 passes", for the back wood.
- **2026-11-02, the red crowns:** "New green texture", on new copies of the models, so the default
  forest and its signed-off images don't change.
- **2026-11-02, the wood's air:** "Straw", so the open air is `0.66, 0.57, 0.42` and the wood's is
  `0.50, 0.44, 0.33`, with the sun at 26 degrees, as it was.
- **2026-11-03, the twisted trees' far shapes:** "Leave for request 2". With green crowns, the far shapes
  past 160 m read brown in the straw air, and request 2, the far tree, fixes how they're lit and fogged.
- **2026-11-03, the back wood's shrubs:** "The shrub density is a bit too much. We may want fewer shrubs
  and to make some smaller variants as well. This density would get hectic when we introduce more
  enemies."
- **2026-11-04, the thinned undergrowth:** "Looks right", at bushes 10, ferns 60, and `Plant_1` 15 a
  hectare, tall grasses 100 and 80, and no purple `Plant_7`. Every wood view then held over 200 fps.
- **2026-11-03, the path and the forest floor:** "The road should be a brown dirt, man-made path. The
  forest floor should look like a grassy/pebbly/weedy forest." Today both are the one painted ground
  texture, only tinted differently.

## Gate log

Add one entry per job, and never edit an old one.

### Gate 1: zone-premise, 2026-11-01

- **Result:** Needs decision
- **Evidence:** No maps or views yet. These are paper options. The measurements are from the world
  bible's reading rule (869 pixels divided by the distance, per meter, at 720p) and the sun in
  `crates/client/src/look.rs`.
- **Notes:** The three options, the proposed atlas row, and what a person has to decide are below.
  The labels are for comparing options, and aren't names.

#### Premise A: The held evening

Forest, using the signed-off mood.

- **What happened here:** In a winter that wouldn't end, three centuries ago, the valley's
  sun-wardens raised a needle of black stone and pinned the sun above it. It has been the same late
  afternoon here ever since. Thirty years ago the needle's shadow began to creep, a hand's width a
  year.
- **What the pinning left:** The needle. A dead-straight strip of bare ground where its shadow lay,
  running out through the forest. Every tree leaning the same way, towards the sun. Lit slopes that
  are orchards all year, and slopes facing away locked in frost-bound woods nobody can enter, which
  give the zone its blocked land.
- **What the creep left:** Dated tally posts stepping sideways across the strip. Saplings along one
  edge, and trees dying along the other.
- **The tension:** Orchard families need the sun held. People on the cold side want it to move.
- **The question:** Why has the sun stopped, and what happens when it moves?
- **The sight:** The bare strip running straight through the trees to a black needle. Then, on
  reaching the end of its shadow, the sun sitting exactly on its point.
- **How it teaches:** Forest hides everything, so the strip is the one long view, and it's a line a
  player already wants to walk. Its posts lead to the hub, and a player who looks at them sees them
  step sideways, so the first thing they notice is also the zone's story.
- **What it says about the world:** People once commanded the sky, and their descendants live with
  what they did.
- **Costs and open issues:**
  - It reuses the forest look, trees, and rocks, and needs new needle, orchard, and settlement kits.
  - A held sun means no day and night here, and walking into the next zone has to move the sun.
  - At today's sun, about 26 degrees up, a 240 m needle throws about 485 m of shadow. A 3 km shadow
    needs a sun about 5 degrees up, which changes the signed-off look. Otherwise the strip is bare
    ground, and only its last 485 m is in real shadow. The sun sits on the point either way.
  - A needle 20 m wide is 6 pixels at 3 km, so it needs a broad, wedged base to read.

#### Premise B: The carcass town

Burned pine uplands, not the forest mood.

- **What happened here:** Forty years ago a dragon came down burning across these hills and died on
  the high ground, with an iron bolt as big as a mill tower through its neck. Nobody here fired it.
  People came to strip the body the way whalers strip a whale, and their camp became the town.
- **What the fall left:** A burned furrow about 4 km long through the pines, now grey snags and
  fireweed. A trench too deep to cross. A river that runs rust below the body.
- **What the stripping left:** Ribs on the skyline, cut away in steps. Smoke from the rendering
  pits. A cart road worn from the carcass to the town.
- **What the bolt left:** The bolt itself, still in the neck, pointing back the way it flew.
- **The tension:** The town lives on bone, and the bone is running out. The hill clans lost their
  grazing to the burn, and say the body is poisoning their river.
- **The question:** What could kill that, and is it still out there?
- **The sight:** A ribcage on the skyline, taller than any tower, with cranes and smoke working on
  it.
- **How it teaches:** The furrow is a wide scar that a player can't miss, and it runs towards the
  thing that made it. Following it brings the ribs over a crest, then the town's smoke. Lining up
  the bolt later points at the next zone, so the same habit pays off twice.
- **What it says about the world:** Dragons are real, something out there kills them, and ordinary
  people turn wonders into work.
- **Costs and open issues:**
  - It reuses the pines and rocks, and needs new burned land, town, and carcass kits.
  - It needs its own clear, cold mood: slate sky, ash, bone, and rust, with little haze.
  - The body's whole outline does the work at 3 km, at about 170 pixels for 600 m. A 15 m rib is
    only 4 pixels, so it needs a few huge ribs, not many thin ones.
  - To stay Grounded it has to be bone, timber, and smoke, with no gore.

#### Premise C: The sea that left

The floor of a dead sea, not the forest mood.

- **What happened here:** Three generations ago the sea drew out in one night and never came back.
  Ships settled where they were, a port was left on its cliff, and the city of a swimming people
  lay open to the sky, empty. The lighthouse on its rock kept burning.
- **What the draining left:** The old sea cliff and its tide-marked terraces, which block and shape
  the land. Salt flats and dry trenches. Giant kelp dried into a pale standing wood. Wrecks with
  their bows all pointing the way the water went.
- **What the exposure left:** A city with doors in its roofs and no stairs. A port with its piers
  hanging in the air, and ladders down to the salvage.
- **The tension:** The port lives on salt and salvage from the city. The old harbor families still
  keep the tide tables and say the water is coming back. Nobody admits to tending the lamp.
- **The question:** Who is still lighting a lighthouse for a sea that's gone?
- **The sight:** Looking up from the seabed at a town on a cliff, with its piers overhead.
- **How it teaches:** A player arrives on the sea floor, and the nearest wreck is an odd shape
  that's close enough to reach at once. Walking to it shows the next hull and the piers above, so
  the hub is found from below. Wrecks that all point one way become a compass the map doesn't have.
- **What it says about the world:** Older peoples lived here, and the world can change overnight.
- **Costs and open issues:**
  - It reuses no land art, so it needs new sea-floor, port, and sunken-city kits, and a new mood.
    The light has to stay warm and low, because the art bible rejected white, even light.
  - It's the only option with no forest and no water to draw, so its far view is likely the
    cheapest. That's unmeasured.
  - Flat land shows everything at once, so reefs and terraces must do the hiding that "Reveal, don't
    list" asks for.

#### Comparing them

| | A: The held evening | B: The carcass town | C: The sea that left |
|---|---|---|---|
| Land | Enclosed forest, one long view | Hills, open burn, pine edges | Wide open basin, cliffs |
| Feeling, arrival to far end | Golden wonder, then doubt | Awe, then dread | Loneliness, then a strange hope |
| When it happened | Centuries ago, and still happening | Living memory | Grandparents' time |
| Kind of question | What happens next? | What's out there? | Who is doing this? |
| First thing to follow | The bare strip | The burned furrow | The nearest wreck |
| Existing art reused | Forest look, trees, rocks | Pines, rocks | None |
| Main open issue | Held sun, and how low it sits | Reading at 3 km | Hiding things on flat land |
| 3 km calibration slice | Strip, hub, needle | Furrow, town, ribs | Sea floor, port, one wreck |

None of the three needs the world to change for one player. Each tentpole is meant to reach the
bible's 120 to 240 m, and all sight lines are unverified until gate 3.

#### Proposed atlas row

| Zone | Order | Level range | Travel speed there | Connects to | Kits | Brief |
|---|---|---|---|---|---|---|
| first-zone | 1 | Not decided | 6.4 m/s, on foot | The next zone, not designed | Depends on the premise | `zones/first-zone.md` |

The chosen tentpole is also the candidate for the atlas's first world-scale landmark, seen from the
next zone. Don't add either to the atlas until a person agrees.

#### For a person to decide

- Which premise to take, or what to change or combine.
- The zone's level range and name. The bible uses level ranges, but nothing sets one yet.
- For A only: whether this zone may go without day and night, and whether the sun may sit lower than
  the signed-off forest look.

### Gate 1: zone-premise, second round, 2026-11-01

- **Result:** Needs decision
- **Evidence:** No maps or views yet. These are paper options. Sizes use the world bible's reading
  rule (869 pixels divided by the distance, per meter, at 720p), and open ground over forest uses the
  pipeline's rule (15 m trees, so 190 m for a 240 m tentpole). A search of `crates`, `assets`, and
  `libs` finds no water in the game yet.
- **Notes:** This round follows the Decisions entry, so premises A to C and their ideas are gone. The
  labels carry on from D, to keep the two rounds apart, and aren't names. The theme below is the given
  one in all three. Only the land, the reason for the hunger, and the threads change.

#### What all three share

- **Theme:** Peasants struggle with hunger, theft, and fearsome creatures. The army is away at war
  and has no time for trouble at home, so aspiring adventurers step in.
- **Scale:** Each thread is a small story about a few people, in any order. Nothing needs solving for
  the zone to make sense, and no player's work changes the land for anyone else.
- **Hub:** A player finds it on the way in, and doesn't start in it. It's small, because this is
  farm country near a city, not a town of its own.
- **Tentpole:** It's in the zone, and isn't the city. Each is meant to be the first world-scale
  landmark in the atlas, and all sight lines are unverified until gate 3.
- **The city:** It sits behind the arrival as the place a player left, and shows again from the high
  or open ground named in each option. Nothing here sets its name or details.
- **Reading the city:** At 6 km, 1 km of city is about 145 pixels wide, but a 60 m wall and towers
  are only 9 pixels high. So it reads as a long, low band with smoke, unless it stands on high ground
  or has something about 240 m tall. That's fine for a distant landmark, and it's why it can't be the
  tentpole.

#### Premise D: The half-cut oak

Oak forest and felled hillsides, using the signed-off mood. **The hunger:** The food came from the
trees, and the trees were cut.

- **What happened here:** These hamlets have always lived off the wood, fattening pigs on acorns and
  grinding acorn flour in lean years. Three years ago the crown's timber gangs came for keels and
  siege engines, and stripped the oaks from the hillsides. Then they started on the great oak, the
  oldest tree anyone knows of, and were marched to the war before they finished.
- **What the felling left:** Ragged fells of grey stumps and bramble on the hillsides, between dark
  blocks of standing wood. Rotting log stacks that nobody came back for. An empty felling camp.
- **What the great oak shows:** One huge wedge cut into its trunk, with the scaffolds still against
  it. It's the last big crop of acorns, and every hamlet depends on it.
- **What the lost acorns left:** Broken pens, and empty smokehouses. Ground rooted up along the wood's
  edge by pigs that were let go because nobody could feed them.
- **Threads:**
  - **Hunger:** Pigs turned loose have gone wild and grown huge, and they're rooting up the last seed
    patches. A swineherd wants her best sow back before she's lost for good.
  - **Theft:** Deserters from the timber gang live in the felling camp, and raid hamlets for what
    little is stored.
  - **Creatures:** The felling drove something big out of the old wood, and it now sleeps by the log
    road and takes a pig a week.
  - **People:** Children gathering acorns under the great oak have to go farther each day, and one
    family's haven't come home.
- **The sight:** Stepping out of dim wood onto a bright felled hillside, and seeing an oak standing
  over everything, higher than the hills, with a wound in its side.
- **How it teaches:** In the wood, pig bells and a worn path lead a player a short way, as the
  forest rule asks. The path opens onto the first fell, which shows the oak and, in the fold below,
  the hamlet's smoke. So the first thing a player follows pays off twice, and each later fell shows
  more. The city only shows from the highest fell.
- **How forests stay enclosed:** Standing wood shows nothing far away. Every long view is from a fell,
  and these are ragged patches on slopes, so they aren't a line to walk like premise A's strip.
- **Costs and open issues:**
  - It uses the signed-off look, trees, and rocks. It needs a hero oak, and new stump, hamlet, and
    camp kits.
  - At 220 m tall and 180 m wide, the oak is about 64 by 52 pixels at 3 km. A 40 m trunk is only 12
    pixels, so the crown does the work. Seeing it over 15 m trees takes about 205 m of open fell.
  - Its outline is close to Elden Ring's great tree. It has to stay a plain old oak, with no glow.
  - The fells need a clearer view than the 85 m fog of today's forest, so it depends on fog that
    follows a place.

#### Premise E: The Sower on the hill

Chalk downs and grain fields, not the forest mood. **The hunger:** Plenty grows here, and it's taken
away.

- **What happened here:** This is the city's breadbasket. Long ago the first farmers cut a giant
  figure of a sower into the chalk, and every village has scoured it clean each harvest since. Two
  years ago the crown's purveyors set a war quota. The ploughmen marched, and the grain that's left
  goes up the road for the army. The people who grow it are going hungry beside it.
- **What the old farming left:** The Sower. Stepped field banks along the slopes. Pits where chalk
  was dug to sweeten the fields, now steep white hollows.
- **What the quota left:** Barns with the crown's seal on their doors. A grain road rutted deep by
  carts. Half the fields gone to thistle, with ploughs left where they stopped.
- **What the missing hands left:** The Sower going green from the feet up, because too few people
  came to scour it. A player can see how bad things are from 3 km away.
- **Threads:**
  - **Hunger:** Gleaners have been ordered off the stubble by a quota clerk, and a widow wants help
    getting her family through to spring.
  - **Theft:** Grain is leaving a sealed barn at night. The old bailiff guarding it needs the thief
    caught, and the thief is one of his neighbors.
  - **Creatures:** Griffons have nested in the big chalk pit, and with no men on the down they take a
    lamb a day.
  - **People:** Rustlers are driving off a shepherd's flock through the dry valleys, and selling the
    meat at the city gate.
  - **Custom:** The few old women still scouring the Sower camp on the hill, and need someone with
    them when night comes.
- **The sight:** A pale giant striding across a green hillside, half gone under the grass, with the
  grain carts crawling along below it.
- **How it teaches:** The figure is visible from the first rise, and a player wants to know what it
  is. The grain road runs towards it, then bends away, and the hub is in a dry valley that the road
  doesn't enter. Its tower and smoke only show from the bend, so taking the side track is the first
  discovery. From the Sower's head, the city and every region of the zone are in view at once.
- **Costs and open issues:**
  - It reuses little: rocks, and trees for small hillside woods, which stay enclosed. It needs a new
    mood of straw gold and chalk under the same warm, low sun, and new farm and barn kits.
  - It's the cheapest tentpole, because it's painted on the ground. But the ground has to carry it,
    and that's unproven at this size.
  - On a 25 degree slope, a figure 350 m long rises about 148 m, so it's about 43 by 64 pixels at 3
    km for a 220 m width. A 30 m limb is only 9 pixels, so it has to be a filled shape, not an outline.
  - Downs are easy to walk on, so reaching 40% blocked land is the hard part. Chalk cliffs, a river
    with few crossings, and thick hillside woods have to do it.
  - The quota is the crown's doing, so this option says the most about how the kingdom treats its
    peasants. A person should say if that's the right tone for the human starting zone.

#### Premise F: The stopped mill

Drowned fen and reed beds, not the forest mood. **The hunger:** The fields are under water.

- **What happened here:** Generations ago, drainers turned this fen into the best black soil in the
  country, with dykes, straight channels, and a great wind-driven pump as tall as a hill. It took
  skilled hands to keep it running. Two winters ago the millwrights and dyke-reeves were called up.
  A storm broke a sail, nobody could fix it, and the water came back.
- **What the draining left:** The mill. Long dykes standing above the land, and the few raised roads
  that everyone now walks on.
- **What the water left:** Hedge tops and fence posts in lines across still water. Barns and
  farmhouses standing in it to their windows, a plough stranded on a bank, and a breached dyke with
  the water still moving through it.
- **What people did next:** Stilt huts and punts. Eel traps along old field drains. Rye growing on
  dyke tops, because that's the only dry soil left.
- **Threads:**
  - **Hunger:** An old farmer won't leave his flooded house, or the seed rye in its loft, and his
    daughter wants him and the rye out.
  - **Theft:** Thieves are stripping the mill's bronze fittings to sell in the city. The millwright's
    apprentice has stayed to guard it alone.
  - **Creatures:** The flood brought big, low, patient things up from the deep meres. One has taken a
    drowned farm, and the eel-catchers won't go near it.
  - **Toll:** Deserters hold the one causeway to the far dyke, and charge for it in food.
  - **People:** Someone is lifting the eel traps at night, and the catchers each blame a different
    family.
- **The sight:** A windmill as tall as a hill, stopped, with one sail broken, standing over miles of
  gold reed and still water, with the city a dark band on the horizon behind it.
- **How it teaches:** Reed paths are enclosed, and each climb onto a dyke opens the view, so a player
  learns that going up shows the next thing. The hub stands on a hump of old firm ground behind the
  reeds. Its smoke shows over them from the dyke, and reaching it means finding the way through.
  Hedge lines in the water give a player a route to read before they walk it.
- **Costs and open issues:**
  - There's no water in the game, and this option needs a lot of it. It's the largest new feature of
    the three, and it reuses only rocks.
  - It needs a new mood of pewter water and gold reed. Mist has to stay warm, because the art bible
    rejected white, even light.
  - At 195 m to the sail tip, the mill is about 56 pixels at 3 km. A 50 m tower is 14 pixels and a 25
    m sail is 7, so sails must be solid, and it needs testing that the broken sail reads.
  - Blocked land is easy, and easy to see, because it's water. Hiding is the hard part. Dykes, reeds
    taller than a player, and wet woods have to stop everything showing at once.

#### Comparing them

| | D: The half-cut oak | E: The Sower on the hill | F: The stopped mill |
|---|---|---|---|
| Land | Enclosed wood, open fells | Open downs, dry valleys | Flat water, dykes, reeds |
| Why people are hungry | The trees were cut | The crop is taken | The fields drowned |
| Feeling, arrival to far end | Shelter, then loss, then awe | Plenty, then unfairness | Stillness, then stubborn hope |
| Tentpole | A giant wounded tree | A hill figure on the chalk | A stopped giant windmill |
| Where the city shows | The highest fell | The Sower's head, and the road | Across the water, from the dykes |
| First thing to follow | Bells and a path | The figure, then the road | The next dyke |
| Existing art reused | Forest look, trees, rocks | Rocks, some trees | Rocks |
| Biggest new work | Hero oak, fog by place | Far ground, new mood | Water, new mood |
| Main open issue | Likeness to the great tree | Reaching 40% blocked | Hiding things on flat land |
| 3 km calibration slice | Wood, first fell, hamlet, oak | First rise, road bend, village | Reed path, dyke, hub, mill |

#### Proposed atlas row

| Zone | Order | Level range | Travel speed there | Connects to | Kits | Brief |
|---|---|---|---|---|---|---|
| first-zone | 1 | Starting levels, not decided | 6.4 m/s, on foot | The human city, the next zone | Depends on the premise | `zones/first-zone.md` |

The chosen tentpole and the human city are both candidates for the atlas's world-scale landmarks.
Don't add either to the atlas until a person agrees.

#### For a person to decide

- Which premise to take, or what to change or combine.
- The zone's name, and its level range.
- What "relative to your level" means. The world bible gives zones fixed level ranges, like World of
  Warcraft, but enemies that scale with each player are a different design, and it changes the atlas.
- Whether a player's first steps are out of the city gate, as these options assume.
- Whether the city needs to be more than a distant shape for now. A shape is enough for this zone,
  but it sets the city's direction and rough size early, before its details are decided.
- For D only: whether a tree this size is fine next to Elden Ring's.
- For E only: whether the crown should be the cause of the hunger.

### Gate 1: zone-premise, third round, 2026-11-01

- **Result:** Needs decision
- **Evidence:** No maps or views yet, so this is all paper. Sizes use the world bible's reading rule
  (869 pixels divided by the distance, per meter, at 720p). Open ground over forest uses the
  pipeline's rule (15 m trees). What held and how much contrast it had come from the grey spires in
  [the scale test](../../plans/scale-test.md), judged from stills. Nothing here is a capture of an oak.
- **Notes:** The Premise section is now filled in from D and the Decisions. The Request and all older
  entries are unchanged. The "first steps" Decision replaces the earlier wording that the zone is near
  the city, and round two's assumption that a player starts at the city gate.

#### What changed from premise D

From the Decisions:

- A player starts far from the city, at a small home, and the zone runs towards the city.
- The city moves from behind the player to ahead of them, as a distant shape.
- The oak drops from 220 m to about 120 m, on high ground. "Higher than the hills" is gone.
- Levels are a fixed range.

My own additions, for a person to reject if they're wrong:

- The start is a swineherd's home, because it puts broken pens in the first minute and gives the pig
  bells a reason. The Decision allowed an encampment too.
- The log road now runs to the city. It explains why the zone heads that way, and shows it on the land.
- The city first shows from the oak's high ground, not from "the highest fell", so climbing to the oak
  pays off twice.
- The city's size, about 1 km across and 60 m tall, takes round two's example numbers as a proposal.
- The wedge moves from the far sight to the walk up, for the reason below.
- The main town is still small, but because the country is poor, not because a city is close.

#### Does the oak read at 3 km?

Yes, by the bible's minimum, with no margin. The widths scale round two's oak, and the cut is
assumed to reach halfway into the trunk.

| Part | Size | At 3 km | A clear 35 pixels reaches |
|---|---|---|---|
| Oak, height | 120 m | 34.8 pixels | 2,980 m |
| Crown, width | 100 m | 29 pixels | 2,480 m |
| Trunk, width | 22 m | 6 pixels | 550 m |
| The cut, width | 11 m | 3 pixels | 270 m |
| Oak on a 100 m rise, height | 220 m | 64 pixels | 5,460 m |

- **It's on the bible's floor:** 120 m is the listed minimum, and a grey 120 m spire held at 2.9 km in
  open ground. A round crown hasn't been tried, and that spire was "about 120 m above its
  surroundings".
- **High ground is required, not just helpful:** On level forest, only 105 m stands above the 15 m
  trees, which is 30 pixels and under the minimum. The crown has to stand clear of nearby trees.
- **How high:** I'd propose a rise of about 100 m, with nothing tall left around the oak. Oak and hill
  are then the same 64 pixels as the old 220 m oak, and seeing the tip over 15 m trees takes the same
  205 m of open fell, rather than 375 m on the level. A 60 m rise needs 250 m. Seeing the oak down to
  its base takes 450 m on a 100 m rise, or 750 m on a 60 m one. All of that is from level ground, so
  a player high on a fell needs less.
- **What the hill can't do:** It lifts the shape, but the tree itself is still 35 pixels. Nothing near
  it gives a sense of scale at 3 km, so it may read as a big tree on a small hill, not a giant. Only a
  capture can settle that.
- **The wound doesn't read far:** It's 3 pixels at 3 km. It reaches a 17-pixel tick at about 560 m and
  a clear shape at about 270 m. So the far shape is a lone huge tree, and the wound is what a player
  finds on the walk up, which suits "Reveal, don't list".
- **Past 3 km it's gone:** The oak is 17 pixels at 6 km, the size of a tick that's easy to miss. Every
  planned oak view has to be 3 km or closer.
- **Fog matters more at this size:** At 2.9 km, with the far world left out of fog, the 120 m spire
  had 29% contrast where the 240 m spire had 52%. With the fog in place and held at 70%, it had 6%.
  Contrast against sky wasn't measured, so gate 3 has to capture the oak on its crest.

#### How the route fits

A 25-minute natural route is 9.6 km on foot, about 6.9 km in a straight line at the bible's winding
factor. That leaves room for about 1 km of wood, 3 km from the first fell to the oak, and 3 km from
the oak to the city. From there, 1 km of city is about 290 by 17 pixels, or 145 by 9 at 6 km, so its
width carries it, and its height alone wouldn't. These numbers are unverified until gate 2.

"Far from the city" therefore means about 4 to 8 km in a straight line, or 15 to 30 minutes' walk.
Going farther would break the bible's zone length. The 3 km calibration slice becomes the home, wood,
first fell, main town, and oak.

#### Proposed level range

Levels 1 to 10, fixed. That's about two or three levels for each of the bible's 3 to 5 regions. Nothing
sets a level cap or the pace of leveling yet, so nobody has tested this.

The zone's levels rise towards the city, which runs against "Scale grows farther from home". The
threads stay small, so no rule breaks. The deserters and the thing by the log road put the strongest
enemies on the way out, so the last stretch to the city can be quiet.

#### Proposed names

In alphabetical order, with no recommendation. None has been checked against other games.

- **The Felled Hundred:** A hundred was an old division of a shire.
- **Hangerwood:** A hanger is a wood on a steep hillside.
- **The Mastwold:** Mast is a wood's crop of acorns, and a wold is high, once-wooded land.
- **Oakfell:** Fell here is both a hillside and a felling.
- **Pannage:** The old right to feed pigs in a wood.

#### Proposed atlas row

| Zone | Order | Level range | Travel speed there | Connects to | Kits | Brief |
|---|---|---|---|---|---|---|
| first-zone | 1 | 1 to 10 | 6.4 m/s, on foot | The human city, at its far end. The next zone isn't designed. | Forest biome (today's art, not yet a kit). New: fell biome, rural human culture, first-zone signature | `zones/first-zone.md` |

The city is now the better candidate for the atlas's first world-scale landmark. At 120 m, the oak
fades past 3 km, so it's unlikely to read from another zone. Don't add either to the atlas until a
person agrees.

#### For a person to decide

- Whether this premise passes gate 1, or what to change, including my additions above.
- The zone's name.
- The level range.
- What a player finds on reaching the city. A distant shape can't be walked up to, so the far end
  needs something before gate 3, such as a shut gate and outer wall, or a road that stops at a rise.
  "Near the end" also leaves open what, if anything, lies past that point.
- Whether the city is part of this zone or its own row in the atlas.
- Whether about 100 m of high ground, cleared around the oak, is right.
- Whether the oak should look hurt from far away. A dying crown on the cut side would be about 10
  pixels at 3 km. It isn't in the premise, and it would add to the tree's cost.

### Gate 1: zone-design, 2026-11-01

- **Result:** Passed, by the design director
- **Evidence:** The Premise section and Decisions in this brief. All sizes and sight lines are paper
  until gate 3.
- **Notes:** The zone is named Oakhallow and added to the atlas, with the human city as its own row.

### Gate 2: zone-skeleton, 2026-11-01

- **Result:** Needs decision. No layout is chosen, so the Skeleton section stays empty.
- **Evidence:** Three map images, outside the repository:
  - `<scratch>\oakhallow\out\layout-1-bowl.png`
  - `<scratch>\oakhallow\out\layout-2-bent-valley.png`
  - `<scratch>\oakhallow\out\layout-3-hand.png`
- **How it was measured:** `model.js` and `layouts.js`, in the `oakhallow` folder above `out`, build
  rough terrain from each layout's strokes on a 20 m grid. Route lengths include a winding factor of
  1 to 1.25 on each leg, and times use 6.4 m/s. Sight lines are rays from a 1.7 m eye over 15 m trees,
  with pixels from the bible's reading rule. "Forest is enclosed" is forced: a viewer in a wood, or
  within 60 m behind its edge, sees nothing past 120 m. The maps mark where the oak reads clearly and
  where the city shows.
- **Notes:** All of this is a plan until gate 3 tests it on real terrain. No fog is modeled, so every
  long view depends on fog that follows a place, which isn't built. The rays use assumed heights: 30 m
  for town smoke, 46 m for camp smoke, 60 m for rock landmarks, and city ground 20 m above the land
  around it. Each map has its own origin, with x east and y north. Heights are ground height in meters.
  Layout labels are for comparing options, and aren't names.

#### What all three share

- **Way in:** The swineherd's home, in the back wood. It's within 200 m of the farthest walkable ground
  from the city in all three.
- **Way out:** The log road ends about 500 m short of a bare, blocked rise, with the city about 2 km
  past that. The rise hides the city completely from the road's end.
- **The city first shows from the oak's high ground:** Every other named place was tested and shows
  none of it. The exceptions are listed under each layout.
- **Hub:** The main town is in a fold below the first fell. It needs a brook, which is the only water
  in any layout. The game has no water yet, so none is used as blocked land.
- **Fells:** These are open slopes between blocks of walkable wood, with blocked land around the edge.

#### Layout 1: The bowl

Map: `layout-1-bowl.png`. A ring of wooded hills around a felled basin, with the oak on an island hill
in the middle. The zone looks inward, and has one way out. About 6.6 km across, 28.2 km², 44.6% blocked.

| Place | Position | Ground | Why it's there |
|---|---|---|---|
| Swineherd's home | 960, 1760 | 210 | High on the rim, opposite the notch, and above the fells that once fed her pigs |
| Road end | 6200, 4340 | 83 | Where the blocked road stops, just past the notch |
| Blocked rise | 6640, 4510 | 115 | Shuts the view and the way, 32 m above the road end |
| The city | 8190, 5080 | 65 | Past the only gap in the rim, the way the road runs |
| Great oak | 3300, 3300 | 179 | The basin's middle. An island hill was the hardest to reach, so it was cut last |
| Felling camp | 2700, 1620 | 103 | On the south-west fell, near the first slopes cut. Its smoke is the landmark |
| Old wood crag | 4600, 4950 | 150 | A rock at the edge of the uncut wood, where the fells stopped |
| The notch | 5884, 4241 | 93 | The one break in the rim, which is why the log road goes there |
| Main town | 1720, 3560 | 73 | In the west fold, on the brook, a short walk from the fells |

- **Regions:** Back wood, on the rim's inner slope, dim and close. Hamlet fold, with fields and fences.
  Felled ring, with grey stumps between dark blocks. Oak hill, cleared and bright. Log road, ruts through
  wood.
- **Natural route:** Home, first fell, town, north fell, oak, road end. 9.2 km, 23.9 minutes.

| Leg | Length | Time |
|---|---|---|
| Home to first fell | 1.5 km | 3:53 |
| First fell to main town | 0.8 km | 2:11 |
| Town to north fell | 1.7 km | 4:30 |
| Up to the oak | 2.2 km | 5:39 |
| Log road to its end | 3.0 km | 7:43 |

- **Other ways:** South, by the felling camp, 9.9 km, 25.9 minutes. Straight across, 7.1 km, 18.5
  minutes. By the old wood crag, 12.3 km, 32 minutes.
- **Longest stretch in one region:** 2.5 km on the natural route, and 2.9 km by the south.
- **Blocked land:** The rim's outer slope and the old wood are steep, thick with deadfall, and form a
  dark wall along the top of every fell. Worn paths are the only ways through.
- **Sight graph:**
  - **Home:** Nothing far. Pig bells and the worn path, close by, then light ahead.
  - **First fell:** The oak, 59 pixels at 1.7 km, and town smoke, 31 pixels at 760 m.
  - **Main town:** The oak, 63 pixels. Camp smoke, 12 pixels at 2.2 km. The north fell's edge, 9 pixels
    at 810 m. So three lures compete.
  - **North fell:** The oak, 55 pixels, and the crag, 19 pixels at 2.3 km.
  - **North-east fell:** The crag, 43 pixels at 920 m, and the oak, 55 pixels.
  - **Felling camp:** The oak, 58 pixels.
  - **Foot of the oak:** A belt of wood hides the top. The path and rising light lead on, and the wedge
    shows on the walk up.
  - **Oak crest:** The city, about 100 by 6 pixels at 5.1 km, and the notch, 20 pixels at 2.6 km.
  - **Log road:** The notch ahead, then the rise.
  - **Road end:** The rise, 33 pixels at 470 m.
- **Shape check:** Arrival, middle, and far end are all there, and the town leads to the ring's two
  sides and straight to the hill. The crest is the lookout.
- **Where it stands out:** It's the easiest to learn by heart, and the oak is the strongest here, at 55
  to 63 pixels from every fell.
- **Where it's weak:**
  - The oak reads clearly from 38% of walkable ground, so it risks listing rather than revealing, and
    a walk has few surprises. The other two are about 30%.
  - The city is the poorest view of the three. The notch crops it to about 100 by 6 pixels at 5.1 km.
  - The crag route spends 5.6 km in one region, past the 3.8 km limit, and takes 32 minutes.

#### Layout 2: The bent valley

Map: `layout-2-bent-valley.png`. One long valley turning a right angle round a great wooded spur, with
the oak on the spur's tip. The first leg walks at the oak, and the second is hidden behind it. About 6.9
by 6 km, 31.9 km², 58.9% blocked.

| Place | Position | Ground | Why it's there |
|---|---|---|---|
| Swineherd's home | 640, 1150 | 54 | The valley's dead top end, where the wood was never worth hauling from |
| Road end | 5620, 5780 | 38 | Low end of the north leg, where the road stops |
| Blocked rise | 5650, 6250 | 95 | Shuts the valley across, 57 m above the road end |
| The city | 5900, 7700 | 70 | Down the valley, the way the road runs |
| Great oak | 4380, 2820 | 172 | The end of the spur, in the elbow, about 120 m above the valley |
| Felling camp | 6200, 1650 | 97 | A side valley at the bend, by the road, with smoke |
| Stump knoll | 3600, 930 | 116 | A bald hill about 66 m above the valley floor, stripped to the top, breaking the long view |
| Cross-spur | 5620, 4500 | about 100 | Bends the north leg, and hides the city from the valley floor and the camp |
| Main town | 2300, 1200 | 38 | In a fold off the first leg, on the brook |
| The bend | 5100, 1800 | 50 | A log yard where hauling from the first leg turned north |

- **Regions:** Back wood, dim and close. Upper fells, on the spur's south flank. Valley floor, with the
  town, fields, knoll, and camp. Oak spur, cleared and bright. Log road, a long wood.
- **Natural route:** Home, first fell, town, upper fell, oak, road end. 9.4 km, 24.5 minutes.

| Leg | Length | Time |
|---|---|---|
| Home to first fell | 1.4 km | 3:38 |
| First fell to main town | 1.0 km | 2:43 |
| Town to upper fell | 1.5 km | 3:56 |
| Up the spur to the oak | 1.7 km | 4:19 |
| Down to the road | 1.3 km | 3:20 |
| Log road to its end | 2.5 km | 6:34 |

- **Other way:** Round the bend on the log road, not over the spur, 9.7 km, 25.2 minutes. It passes the
  camp's turning, and a player gets to the end without seeing the city.
- **Longest stretch in one region:** 2.9 km on the natural route, and 4.0 km of valley floor by the bend.
- **Blocked land:** The old wood on the spur, and scarps along the south and east, make about 59%. Each
  is plainly a wall, since the valley sides rise steeply on both hands.
- **Sight graph:**
  - **Home:** Nothing far. Bells, path, light.
  - **First fell:** The oak, 35 pixels at 2.9 km, and town smoke, 28 pixels at 950 m.
  - **Main town:** The oak, 39 pixels, and the knoll, 13 pixels at 1.3 km.
  - **Upper fell crest:** The oak, 77 pixels. The knoll, 20 pixels. The fell beyond it, 15 pixels.
  - **The bend:** The oak, 80 pixels, and camp smoke, 36 pixels at 1.1 km.
  - **Felling camp:** The oak, 48 pixels.
  - **Oak hill, south side:** Camp smoke and the knoll, looking back, 20 and 18 pixels.
  - **Oak crest:** The city, 175 by 11 pixels at 5 km, all of it, straight down the unseen valley.
  - **Log road:** Enclosed wood for 2.9 km. The next thing is the road itself, then the cross-spur
    turning it.
  - **Road end:** The rise, 23 pixels at 470 m.
- **Shape check:** Arrival, middle, and far end are all there. The town leads to the upper fells, the
  valley floor, and the bend. The crest is the lookout.
- **Where it stands out:** It has the strongest single reveal. The spur hides a whole second valley,
  and the climb shows it and the city together. The oak has a clear purpose, as the turn in the journey.
- **Where it's weak:**
  - It's the most linear, so it offers least choice, and the north leg is nearly 8 minutes of wood with
    no long view.
  - The oak is exactly 35 pixels at the first fell, with no margin. That's the moment the premise leans
    on.
  - Blocked land is 58.9%, against a 60% limit, so any added wall needs a matching opening.
  - The low east flank of the oak's hill shows a sliver of the city 845 m from the oak. A player could
    reach it from the road without climbing.
  - The valley-floor way runs 4.0 km in one region, past the 3.8 km limit.

#### Layout 3: The hand

Map: `layout-3-hand.png`. Three bare ridges fan out from the high ground like fingers, with a hamlet
fold between each. Worn paths climb to the oak at the palm, and one road leaves. About 7.2 km across,
34.6 km², 56.1% blocked.

| Place | Position | Ground | Why it's there |
|---|---|---|---|
| Swineherd's home | 900, 2550 | 45 | Low in the back wood, where the folds run out against the scarp |
| Road end | 7370, 4270 | 46 | The bottom of the wrist, where the road stops |
| Blocked rise | 7900, 4340 | 97 | Shuts the wrist, 51 m above the road end |
| The city | 9300, 4500 | 65 | Straight out from the wrist, the way the road runs |
| Great oak | 4700, 3900 | 191 | The palm, the top of the land, about 65 m above the ridges and 145 m above the folds |
| Felling camp | 2950, 1620 | 126 | On the south ridge, with smoke over its bare top |
| Finger-end tor | 1400, 6560 | 145 | Rock at the north ridge's end, the one thing out that way |
| The wrist | 6000, 2950 and 6000, 4950 | about 180 | Two wooded shoulders that frame the road, and hide the city from the ridges |
| Main town | 2500, 2500 | 45 | The south fold, on the brook, at the foot of its worn path |
| North hamlet | 1700, 4900 | 45 | The north fold. Its path is the same idea as the town's |
| The neck | 4300, 3180 | 126 | The low point beside the palm, where the log road starts |

- **Regions:** Back wood, dim and close. Fells, the three bare ridges. Hamlet folds, wood and fields.
  Oak palm, cleared and bright. Log road, the narrow wrist.
- **Natural route:** Home, first fell, town, south ridge, the neck, oak, road end. 9.4 km, 24.5 minutes.

| Leg | Length | Time |
|---|---|---|
| Home to first fell | 1.6 km | 4:04 |
| First fell to main town | 1.3 km | 3:29 |
| Town up to the south ridge | 1.1 km | 2:47 |
| Up the ridge to the neck | 1.8 km | 4:38 |
| The neck to the oak | 1.0 km | 2:29 |
| Down to the log road | 0.6 km | 1:34 |
| Log road to its end | 2.1 km | 5:26 |

- **Other ways:** Straight up the middle ridge, 7.5 km, 19.5 minutes. By the north hamlet and ridge,
  10.4 km, 27 minutes.
- **Longest stretch in one region:** 2.1 km on the natural route, and 2.4 km by the north.
- **Blocked land:** The scarp behind the folds, and the north and south walls, with steep faces between
  the ridges and the folds. The old wood fills the north wall.
- **Sight graph:**
  - **Home:** Nothing far. Bells, path, light.
  - **First fell:** The oak, 37 pixels at 2.8 km. Town smoke, 21 pixels at 1.2 km. The tor, 13 pixels at
    3 km.
  - **Main town:** The oak, 39 pixels, and camp smoke, 38 pixels at 990 m.
  - **South ridge:** The oak, 43 pixels, straight ahead up the ridge.
  - **Felling camp:** The oak, 36 pixels.
  - **Middle ridge:** The oak, 64 pixels.
  - **North hamlet:** The oak, 28 pixels, and the ridge's edge, 8 pixels at 890 m.
  - **North ridge:** The oak, 39 pixels, and the tor, 23 pixels at 1.7 km.
  - **The neck:** The oak above, and no city yet, so the last climb is what shows it.
  - **Oak crest:** The city, 194 by 12 pixels at 4.5 km, all of it.
  - **Log road:** The wrist's shoulders on both sides, and 2 km of wood.
  - **Road end:** The rise, 29 pixels at 540 m.
- **Shape check:** Arrival, middle, and far end are all there. The town leads to the fells, the folds,
  and the palm. The crest is the lookout.
- **Where it stands out:** It fits "worn paths from each hamlet to the oak" best, because the land
  itself does it. It offers the most real choice of ways, the ridges cross well and each is its own walk.
  The city view is the best of the three.
- **Where it's weak:**
  - The log road makes the least sense. The folds drain away from the city, so timber had to be dragged
    up to the neck before going down. The back scarp is the given reason, since the folds have no other
    way out.
  - Ridge walks need the fog work the most, and the first fell is only 37 pixels from the oak.
  - The straight middle ridge is the shortest way, and misses the town altogether.
  - The log road shows a sliver of the city about 1 km from the oak. It's past the oak's ground on the
    way down, so this only matters if a player walks from the neck straight onto the road.

#### Comparing them

| | 1: The bowl | 2: The bent valley | 3: The hand |
|---|---|---|---|
| Shape | Ring around a central hill | One valley with a right-angle bend | Ridges fanning from one high point |
| Natural route | 9.2 km, 23.9 min | 9.4 km, 24.5 min | 9.4 km, 24.5 min |
| Shortest way, skipping the town | 6.4 km, 16.7 min | 8.6 km, 22.5 min | 7.5 km, 19.5 min |
| Blocked | 44.6% | 58.9% | 56.1% |
| Home to road end, straight | 5.8 km | 6.8 km | 6.7 km |
| Home to the city | 8.0 km | 8.4 km | 8.6 km |
| Oak from the first fell | 59 pixels at 1.7 km | 35 pixels at 2.9 km | 37 pixels at 2.8 km |
| Walkable ground where the oak reads clearly | 38% | 29% | 30% |
| City from the oak's crest | About 100 by 6 pixels | 175 by 11 pixels | 194 by 12 pixels |
| Smoke height needed to show past the rise | 168 m | 231 m | 171 m |
| What a player feels | Always in sight of the oak | One long walk, one big reveal | Several ways up to one place |
| History fit | Good | Best | Good, but the road climbs |
| Main risk | Everything shows at once | Too linear | Needs the most far view |
| 3 km calibration slice | Home, first fell, town, oak | Home, first fell, town, knoll | Home, first fell, town, south ridge |

#### What misses, or nearly does

Nothing here changes a target.

- **The road end is a dead end, by Decision:** It has no next thing unless city smoke shows over the
  rise. That takes a plume 170 to 230 m tall, as in the table above. Otherwise a player turns back or
  recalls. The sight graph can't be fully clear of dead ends until a person accepts this.
- **Reading sizes:** Town smoke is 21 to 31 pixels, under the 35-pixel rule, but smoke is one of the
  bible's named ways to read. These landmarks are under 35 pixels at the place listed: camp smoke from
  the town in 1, the crag from the north fell in 1, the knoll from everywhere in 2, the tor in 3. Only
  the crag from the north-east fell, the camp from the bend in 2, and the camp from the town in 3 reach
  35 pixels, each from about 1 km.
- **Home to the city:** 8.0 to 8.6 km, a little over gate 1's 4 to 8 km guide. Home to road end is 5.8
  to 6.8 km, inside it.
- **Sites and vignettes:** Nothing is placed yet, so the 60 to 90 second and 3 to 5 minute gaps wait for
  gate 4. Only region changes were checked.

#### Additions for a person to reject

- What stops players at the rise. The rays only assume a bare hill, and the gentler rises need a real
  barrier. I'd propose a landslip that buried the road's cut after the gangs left, which fits a road
  nobody has used since. Nothing is drawn yet.
- About 105 m of high ground in 1, 120 m in 2, and 65 m above the ridges in 3. Gate 1 proposed about
  100 m, and nobody has decided.
- In 1 and 2, fells and fields that run down to the town, so that its smoke can be seen.
- A brook beside the town.
- The landmarks, other than the oak and the camp: the crag, notch, knoll, cross-spur, wrist, and tor.
- The city's ground, 20 m above the land around it.

#### For a person to decide

- Which layout to take, or what to change or combine.
- Whether a road end whose only next thing is smoke past the rise is acceptable.
- What blocks the rise.

### Gate 2: zone-skeleton, layout 2, 2026-11-01

- **Result:** Needs decision. Layout 2 is written into the Skeleton section, and the Targets table is
  filled in. The road end is still a dead end, so a person has to settle it before this gate can pass.
- **Evidence:**
  - Map: [oakhallow-skeleton.png](oakhallow-skeleton.png). It shows the layout after this round's
    fixes, so it differs from the round-one map a person chose from.
  - The model, outside the repository, with round one's files left unchanged:
    `<scratch>\oakhallow\round2`.
    `model.final.js` and `layouts.js` build `out`, and `final.log` holds the numbers.
- **How it was measured:** As in round one, except for hills. Round one stood an assumed height on top
  of the knoll (40 m) and the rise (20 m), and didn't list either. A hill now counts only the part of
  its own face above the line of sight, and the knoll, rise, and cross-spur numbers here use that. On
  the unchanged layout, this gives the knoll 0 pixels from the town and the upper fell, not 13 and 20.
- **Notes:** All of this is a plan until gate 3 tests it on real terrain. Sight lines are rays, no fog
  is modeled, and every long view depends on fog that follows a place, which isn't built. No target
  changed.

#### What changed from the map a person chose

| Thing | Round one | Now | Why |
|---|---|---|---|
| Stump knoll | 3600, 930, about 66 m high, wood on its north arm | 3500, 1030, about 92 m high, bald to its foot | It was hidden from the town and the upper fell |
| Town's fields | North only | Also east, out to the knoll | Trees at the clearing's edge hid the knoll |
| Log road, first leg | Straight past the knoll | Bows north, through 3400, 1620 | The knoll's arm now sits by the old line |
| Log road, north leg | Through 5180, 4420 | Through 5570, 4050 and 5300, 4450, about the same length | Runs straight at the cross-spur, so the road's cut shows it |
| Cross-spur | Nose 72 m high, never measured | Nose 84 m high | It showed from nowhere, and now reads from the crest and the road |
| Camp smoke | 46 m | 80 m | It was 20 pixels from the oak's south side |
| Town smoke | 30 m | 40 m | It was 28 pixels from the first fell |
| Road end | A 140 m clearing | Bare ground from there up to the rise | Nearby trees hid most of the rise |
| The landing | Not there | A 170 m clearing | The junction had one lure |
| East fell | A clearing on the spur | Removed | It had no stated reason, and showed the city from low ground |
| Oak hill's east flank | Cleared | A belt of wood | The city showed from ground at 52 m, 845 m from the oak |
| Region line, valley floor to log road | About 5500, 2500 | About 5320, 2200, at the narrows | The valley floor ran 4.0 km |

| Measure | Round one | Now |
|---|---|---|
| Natural route | 9.4 km, 24.5 minutes | 9.4 km, 24.5 minutes |
| Round the bend | 9.7 km, 25.2 minutes | 9.7 km, 25.3 minutes |
| Blocked share | 58.9% | 57.9% |
| Valley floor by the bend | 4.0 km | 3.74 km |
| Log road by the bend | 3.4 km | 3.75 km |
| Lowest ground showing the city | 52 m | 95 m |
| Walkable ground where the oak reads clearly | 29% | 26% |
| Smoke height needed to show past the rise | 231 m | 206 m |

#### What's resolved, and how firmly

- **Landmarks under 35 pixels:** All are fixed at the places the sight graph relies on, and none was
  removed. Three are close to the line: the oak from the first fell at 35.3, camp smoke from the oak's
  south side at 35.0, and the knoll from the upper fell at 35.5.
- **The knoll against the oak:** Growing the knoll further would have matched the oak from the first
  fell, so it moved instead. It's still 32 pixels there beside the oak's 35, which is nearly the same
  size at the moment the premise leans on.
- **The 3.8 km limit:** Both stretches pass, with about 50 m to spare. That comes from moving a region
  line 300 m, not from changing the land, so gate 5 has to make the change of region show. Near the
  knoll the road clips the edge of the upper fells for 357 m. That's a drawing artifact, so it's
  counted as valley floor.
- **The camp side trip:** Going to the camp and back takes the valley floor to about 5.9 km. It isn't a
  way through, so it's still over the limit.
- **The city's sliver:** The low east flank no longer shows it. The city now only shows from the oak's
  hill, and the bend way still reaches the end without seeing it.

#### For a person to decide

**How the road end works.** It has no next thing, and it's the only such place. Gate 2 can't pass
until one of these is chosen.

| Option | What a player gets | Cost |
|---|---|---|
| Stop below the rise, and accept it | The road ends at a barrier, and a player turns back or recalls | The dead end stays, and gate 2 passes only with a person's explicit agreement |
| City smoke past the rise | A reason to look ahead | The plume has to be 206 m tall. Moving the road end 300 m back makes that 154 m. Lowering the rise 20 m makes it 125 m, or 95 m with both, but the city then shows from walkable ground as low as 35 m |
| Let the road climb to the brow | The city at 591 by 35 pixels from 1.5 km, a second and nearer look | 470 m more walking, so 25.7 minutes. The bend way's log road run becomes 4.2 km. No region line fixes that, because its two runs would total 8 km, and a sixth region breaks the bible's five. The city's shape has to hold up at 1.5 km |

I'd take the brow, because it ends the zone on the pull of the city, which the premise builds to. Its
region miss is on the alternative way, not the natural route, but only a person can accept it.

**What blocks the rise.** It has to run the whole north edge, about 1.9 km, not just cross the road.
The rise's face is only about 12 degrees, and a search of `crates` finds no walkable slope rule, so a
hill alone stops nobody.

| Option | How it reads | Fit and cost |
|---|---|---|
| Landslip, round one's proposal | Raw earth and roots across the face | It shuts the road for everyone, which sits badly with the premise's unsafe road. The model has no cut for it to bury |
| Steep scarp, with a log jam at the road | A plain wall of land, with rotting logs jammed where the road meets it | Uses the premise's abandoned stacks. It needs a real cliff in the shape data, and doesn't suit a road to the brow |
| Thorn and deadfall belt | A dark band of bramble and fallen trunks | Uses the fell and forest kits, but the rise stops being bare, and it reads poorly from far away |
| Crown palisade with a shut gate | A fence along the rise, and a gate across the road | The clearest to read, and it can open once the city exists. It needs a reason the crown spared people to build it. Round three's shut gate at the city wasn't chosen |

I'd take the palisade with the brow, or the scarp and log jam if the road stops below the rise.

**Smaller things to accept or reject:**

- The knoll beside the oak from the first fell. Moving the first fell 200 m east would give the oak
  about 38 pixels, by the reading rule.
- This round's changes above, and round one's additions, which nobody has ruled on. Those include
  about 120 m of high ground, the brook, and the city's raised ground.
- Smoke of 40 and 80 m, which is now a requirement for later gates, not an assumption.
- How linear the layout is. The log road still has about 480 m round the cross-spur with nothing in
  view.
- Home to the city at 8.4 km, a little over gate 1's guide of 4 to 8 km.

#### For gate 3

No choice is needed, but round one's "plainly a wall" doesn't hold in the model. The steepest blocked
ground is about 31 degrees, and 0.8% of it passes 25 degrees. So the scarps need steeper shapes or
solids, and the game needs a walkable slope rule.

### Gate 2: zone-skeleton, layout 2, third round, 2026-11-01

- **Result:** Needs decision. The road now climbs to the brow, with the palisade and gate, as the
  Decisions chose. The Skeleton section, Targets table, and map match. The three choices at the end
  of this entry are all that's left before a person can pass this gate.
- **Evidence:**
  - Map: [oakhallow-skeleton.png](oakhallow-skeleton.png).
  - The model, outside the repository, with earlier rounds' files left unchanged:
    `<scratch>\oakhallow\round3`.
    `patch.js` builds `model.js` and `layouts.js` from round two. `final.log` holds the numbers,
    `fence-probe.js` the fence positions, and `regionfix.log` the region lines.
- **How it was measured:** As in round two, plus the palisade, which blocks rays as a 5 m fence on
  the ground it stands on. The gate is a 12 m gap in that fence, because a viewer sees between its
  bars. Fence positions were tested with exact heights, not the 20 m cells.
- **Notes:** All of this is a plan until gate 3 tests it on real terrain, and no fog is modeled. No
  target changed, and no landmark was added. The Targets table has a new row for region gaps, copied
  from the bible, so the miss below has a place. The natural route's longest gap stays 1.5 km: the
  climb adds 970 m from the rise reading clearly to the city showing.

#### What changed

| Measure | Round two | Now |
|---|---|---|
| Natural route | 9.4 km, 24.5 minutes | 10.0 km, 25.9 minutes |
| Round the bend | 9.7 km, 25.3 minutes | 10.3 km, 26.7 minutes |
| Footprint | 31.9 km², 6.9 by 6 km | 32.5 km², 6.9 by 6.3 km |
| Blocked share | 57.9% | 57.0% |
| Log road, natural route | 2.9 km | 3.5 km |
| Log road, round the bend | 3.75 km | 4.3 km |
| Places with no next thing | 1, the road end | 0, on paper |
| City from the road | Never | The last 120 m, 594 by 36 pixels from the brow |
| Walkable ground where the oak reads clearly | 26% | 25% |

- **Footprint:** Its north edge moved from the foot of the rise to the palisade.
- **The bend route sees the city:** It did not before. A player on this route sees it first from the
  brow, not from the oak's high ground as the premise says. The natural route still matches.

#### Where the palisade has to stand

On the crest it would undo the reason for climbing. A player's eye is 1.7 m above the ground, so a
5 m fence just ahead cuts off everything behind it.

| 5 m fence, distance past the crest | City showing from the brow, of 60 m |
|---|---|
| 20 to 40 m | 0 m |
| 60 m | 42 m |
| 80 m or more | 60 m |

So the palisade stands about 80 m past the crest, where the ground has dropped about 7 m.

- **What that costs:** The fence can't be seen from the road below. It shows only in the last 40 m of
  the climb, together with the city, so the rise reads as a bare hill until then. That suits "Reveal,
  don't list", but a player gets no warning of the barrier.
- **Why the gate has bars:** A solid gate hides the city for the last 20 m, leaving a player at the
  end of the zone facing a wall with nothing to see.

#### Who built the palisade, proposed

The timber gangs built it in their first season, as a tally fence, not a defence. Every log belonged
to the crown, so each load had to be counted out through one gate. The rise is too gentle to stop a
cart going round a lone gate, so they ran a fence between the steep ground on either side, using oak
they were already cutting.

Carts stopped on the level top to be counted, then ran downhill through the gate, which is why it
stands just past the crest. When the gangs were marched to the war they left through the gate, and
barred it behind them from the city side, to keep anyone carting off the crown's stacked oak. Nobody
has been back. It took no soldiers, and nobody guards it now, so it fits "no help is coming".

#### The miss

The bend route's log road runs 4.3 km, or 11:13, past the bible's 3.8 km. That's about 510 m over.
The natural route passes at 3.5 km. No target changed, and neither fix below is applied. The miss
doesn't stop this gate, whose test is the layout and the sight graph.

Round two said no region line could fix this. That only holds with two regions on the stretch, which
total 8.1 km against a limit of 7.6 km. A third region on the stretch fixes it, with no sixth region:

| Fix | Bend route's log road | Natural route's log road | Weakness |
|---|---|---|---|
| Make the bare rise part of the upper fells, from where the wood stops at about y 5650 | 3.6 km, then 0.7 km of fell | 2.8 km, then 0.7 km of fell | Gate 5 has to dress it as fell, and the same region then sits at both ends of the zone |
| Give the landing's clearing to the oak spur | 1.1 km, 0.3 km of spur, then 2.9 km | 0.3 km, 0.3 km of spur, then 2.9 km | The change of region is only about 340 m long, so it may not read as one |

I'd take the first, because the land already changes there. The line can sit anywhere from the
wood's edge to the foot of the climb, and any farther north it misses again.

#### For a person to decide

| Choice | What's proposed | What's the catch |
|---|---|---|
| Where the palisade stands | About 80 m past the crest, with a barred gate | The barrier can't be seen from below. On the crest it would be seen, and would hide the city |
| Who built it | The gangs' tally fence, shut as they left | Nobody in Oakhallow can reach the city. That goes further than the premise's "the road to the city isn't safe" |
| Whether a next thing a player can't reach counts | Yes, because the city is an unvisited thing in view, so the sight graph has no dead ends | The walk still ends in turning back or recalling. The bible warns that a player who finds nothing at an odd shape stops trusting the world, so the gate has to read as shut for a reason |

I'd accept all three. The third is what lets the gate's "no dead ends" test pass.

#### For gate 3

No choice is needed.

- **The view from the brow:** It's the nearest look at anything past the zone, so it needs about 1.4
  km of real ground and a city shape that holds up at 594 pixels wide.
- **The climb:** The road averages 12%, and reaches 21%, or about 12 degrees, near the middle. That's
  steep for loaded log carts, so the road may need easing.

### Gate 2: zone-design, 2026-11-01

- **Result:** Passed, by the design director
- **Evidence:** The Skeleton section, the Targets table, `oakhallow-skeleton.png`, and the paper
  model's rounds in this log.
- **Notes:** The rise was regrouped into the upper fells after the last model run, so the map's region
  labels and the 3.6 km gap are by hand, not remeasured. All sight lines stay a plan until gate 3.

### Gate 3: zone-blockout, calibration slice, 2026-11-02

- **Result:** Needs decision. The slice is ready for a person to walk, and it has misses. This job
  can't walk the game, so the gate's walk hasn't been done, and nothing here claims it.
- **Evidence:**
  - Shape: `assets/zones/oakhallow/shape.ron`.
  - `just zone-check assets/zones/oakhallow/shape.ron` runs, and exits with a failure for the dead ends
    below.
  - Captures, outside the repository:
    `<scratch>\oakhallow\gate3\final2`.
    `just zone-view` remakes all 31 from the shape. All 31 views were opened. The last change only
    moved the knoll, so the 15 views that show it were opened again on the final shape.
  - The probe, in the `gate3` folder above `final2`: `probe.js` reads the shape and answers what
    `zone-check` can't, using the paper model's 15 m trees and clearings from `round3\layouts.js`. It
    leaves out the 2 m ground detail.
- **How it was measured:** Route times, the blocked share, and standing shapes are from `zone-check`.
  Hill faces, tree cover, slopes, and the flood fill are from the probe, so they're ray tests and paper
  tree cover. No trees exist in the game yet, so every view is bare ground.
- **Notes:** No target changed, and the Skeleton's positions and heights are unchanged. Only the natural
  route's first three legs are real ground.

#### What was built

- **Size:** Walkable ground is 3.4 by 2.1 km and 5.6 km², inside a 3.72 km square footprint, so it's
  a little over the 3 km asked for.
- **Positions:** A point at x, y in this brief is (x, -y) in the shape, because the game's north is -z.
  `zone-view` uses that north too, so its map matches the Skeleton's. Using y directly would have
  mirrored the valley and swapped every compass label.
- **Arrival:** A zone starts players at its first place, so the swineherd's home is listed first.
- **Heights:** Within 2 m of the Skeleton: home 54, first fell 69, town 38, upper fell crest 66, and the
  knoll 142, which is also the real top of the hill. These are from the probe, before ground detail.
- **Upper fell crest:** It wasn't in the scope. It's included because the natural route goes there
  from the town, and it gives a second view of the knoll.
- **Not built:** The log road, the brook, and everything from gate 4 on, such as the house and pen.

#### The oak doesn't fit

The natural route from home to the oak is 5.6 km, or 14:36, against about 3.84 km for 10 minutes. The
oak stands 3.7 km east of home, before counting its hill. So the stump knoll stands in for it, as the
nearest landmark to the first fell.

The first view of the oak is what the premise leans on most, and this slice doesn't test it. It also
doesn't test the 35 pixels the Skeleton gives that view, or the step out of dim wood onto the fell.

#### Terrain that differs from the paper model

The Skeleton doesn't list these strokes, so no Skeleton entry changes. They come from gate 2's paper
model, and only the positions and heights above carry over exactly.

- **Walls:** The paper's south wall ran at y -400 and its west hills at x -400, and its blocked ground
  was too gentle, at 31 degrees and 0.8% over 25. The slice's walls stand along the walkable edge
  instead. Blocked land now reaches about 50 degrees, with 13.9% over 25 and 10.1% over 35. The steepest
  walkable ground is 22.5 degrees, by the knoll's arm.
- **Why the walls use `Level`:** `Raise` strokes add up where they cross. On the first builds this
  stood hills about 105 m above the walls at two corners, which the captures showed and `zone-check`
  didn't. The same thing moved the knoll's top about 100 m north and up to about 150 m. Later strokes
  need the same care.

#### Results

| Measure | Result | Target |
|---|---|---|
| Calibration route: home, first fell, town, knoll | 3.4 km, 8.8 minutes between stops. About 3.8 km, 9.8 minutes with the paper's winding | About 10 minutes |
| Natural route's start: home, first fell, town, upper fell crest | 3.5 km, 9.2 minutes between stops. About 3.9 km, 10.3 minutes with winding | None of its own |
| Blocked share | 59.4% of the 3.72 km square | 40% to 60% |
| Longest gap, by `zone-check` | 337 and 363 seconds | Misses 90 seconds |
| Dead ends, by `zone-check` | 4 of 5 places | Misses none |
| Crossing blocked land | None | None |
| Frame rate at 720p | 487 to 542, averaging 519, with no trees, characters, or network | 200 |

| Place | Frames a second, across its six views |
|---|---|
| From above, one view | 488 |
| Swineherd's home | 487 to 531 |
| First fell | 513 to 542 |
| Main town | 505 to 530 |
| Upper fell crest | 515 to 533 |
| Knoll top | 490 to 529 |

`zone-check` measures straight lines between stops, so it will always be short of a real walk. The
winding figures use the paper's factors, and only a walk can confirm them.

#### Sight lines, and what they depend on

`zone-check` doesn't model trees, so the first column is bare ground. The second uses the paper's 15 m
trees and clearings. Every line here also depends on fog that follows a place, which isn't built.

| Sight line | Bare ground | With 15 m trees | Open ground it needs |
|---|---|---|---|
| First fell to town smoke, 948 m | 37 pixels | 37 pixels | The town's clearing, and the fell running down to the fences. Wood on the strip gives 17 pixels, and on the clearing 23 |
| First fell to the knoll, 2.1 km | 39 pixels | 33 pixels, a glimpse | Clear valley floor. Trees there cut it below the 35-pixel rule, so it reads only on open ground |
| Main town to the knoll, 1.2 km | 56 pixels | 56 pixels | The town's east fields. Wood on them gives 19 pixels |
| Upper fell crest to the knoll, 1.2 km | 60 pixels | 55 pixels | The knoll's bald ground, which is worth 6 pixels |
| Upper fell crest to town smoke, 1.4 km | 23 pixels | 23 pixels | Under 35 pixels either way |
| Knoll top to town smoke, 1.2 km | 23 pixels | 23 pixels | A ray test only. The capture shows a faint smudge, so it doesn't read |

Each viewer also has to stand in the open, so wood on the fells or the town's clearing ends every line
above. Nothing shows from the back wood in the paper's cover, which matches "Forest is enclosed".

- **The town smoke:** `first_fell_to_the_town_smoke.png` shows it, but as a thin pale spike about 5
  pixels wide, and only because the dark scarp is behind it. A grey cone says little about smoke.
- **The knoll:** `first_fell_to_stump_knoll.png` shows a long, low hill. It reads, but it's the weaker
  shape, because the south scarp behind it is bigger and darker.
- **The upper fell's view:** The Skeleton gave the knoll 35.5 pixels here, and the probe gives 55 with
  trees. That difference isn't explained yet, so don't lean on it.
- **Along the route:** On bare ground the knoll reads from 860 m and the smoke from 1.1 km. With trees
  the knoll waits until about 2 km, when the player is nearly at the town.

#### Misses

Each of these stands. Nothing was changed to pass one.

- **`zone-check` fails, with four dead ends:**

| Place | Why | Is it real? |
|---|---|---|
| Swineherd's home | The Skeleton plans nothing far here, only bells, path, and light, which the tool can't count | Planned. But the wood isn't drawn, so these views show the far valley, which trees will hide |
| Main town | The next thing is the knoll, and the tool counts only what stands on the ground, not a hill's face | No. The capture shows the knoll, 56 pixels by the probe |
| Upper fell crest | The same | No. The capture shows the knoll, 60 pixels by the probe |
| Knoll top | Nothing else in the slice reads from here. The oak would be the next thing | Yes, for the slice. Whether the oak fixes it is unmeasured |

- **The knoll's marker:** It's a real 1 m stump, so that no false shape stands on the hill. Round two
  rejected counting a 40 m shape on it for the same reason. So `zone-check` never sees the knoll. A
  place beside the stump passed falsely, so the knoll top stands exactly on it.
- **Longest gap:** 337 and 363 seconds, against 90. Even counting the knoll, the last new thing is the
  smoke at 1.1 km, so the last 5:57 of the route has nothing new. Vignettes wait for gate 4.
- **The east edge doesn't look blocked:** It's the slice's edge, not the skeleton's, and the shape's
  reason says so. It's a 100 m dark strip on level ground, and the plain carries on past it, so it looks
  like a low ribbon rather than a wall. `upper_fell_crest_east.png` shows it. A player will stop at an
  unseen wall there. The south scarp's cut end shows behind the knoll for the same reason.
- **The old wood has no wood:** The top of the fells stops at a dark line, with no trees to explain it.
- **Town smoke as a solid:** It's a 12 m cone standing on the town's point, so a player can't stand
  there, and the town's views show its inside as a dark shape at the foot of the frame.
- **Two captures show nothing:** `main_town_to_the_town_smoke.png` is from inside the cone, and
  `knoll_top_to_stump_knoll.png` looks straight down at the stump. Neither is a sight line.
- **Region gaps and sites:** Not measured. The route is too short for the first, and gate 4 places
  the second.

#### The walk

A person needs to run `just dev-zone assets/zones/oakhallow/shape.ron`. This job didn't run it, so the
slice has never loaded in the real game. `zone-view` reads the shape through the same parser, and the
code puts a player at the swineherd's home.

A flood fill on 20 m cells reaches every walkable cell from home and doesn't leak, so the outlines are
closed. That doesn't show that nothing traps a player. A walk should check:

- That nothing traps a player, especially at the outlines' corners.
- That blocked land looks blocked, apart from the east edge above.
- How long the route takes at a natural pace.
- Whether tile changes show in motion, which nobody has judged.

#### For a person to decide

- **The oak:** Accept that this slice can't test the first view of the oak, or extend the slice to
  hold it. That adds about 1.8 km of route and about 1 km to the footprint, so it stops being a 3 km
  slice.
- **The knoll from the first fell:** 39 pixels on bare ground and 33 with trees, where the Skeleton said
  32 and called it a glimpse. Gate 5 can keep the valley clear to its foot, or a person can accept a
  glimpse. Growing it isn't the fix, because round two moved it to stay smaller than the oak there.
- **`zone-check` and hills:** The knoll and the cross-spur are hills, and so is the rise, and the tool
  can't see any of them. They'll report as missing until it can. That's a code change a person should
  agree first.
- **The east edge:** Leave it, since it goes when the slice grows, or add a temporary bank so it reads
  as a wall for the walk.

### Gate 3: zone-blockout and zone-design, slice grown to hold the oak, 2026-11-02

- **Result:** Needs decision. It's ready for a person to walk, and nobody has walked it yet.
- **Evidence:** `just zone-check assets/zones/oakhallow/shape.ron`, and `just zone-view` with 43 views
  at 454 to 523 frames per second, with no trees, characters, or network. The real server and client
  loaded this shape and spawned a player, with no warnings.
- **Notes:** The job was cut off by a usage limit after finishing the shape and the Dressing and
  Targets sections, so `zone-design` checked its work and wrote this entry. The bank and edge named
  temporary aren't part of the zone. No target changed.

| Measure | Result | Target |
|---|---|---|
| Route as far as the oak | 5.2 km, 13.5 minutes between stops | None of its own |
| Blocked share | 41.5% of the 4.8 km square, or 54.2% of what's authored | 40% to 60% |
| Longest gap, by `zone-check` | 337 and 623 seconds, because only landmarks count until gate 4 | Misses 90 seconds |
| Dead ends | The swineherd's home only, as planned, since the wood hides everything | One miss |

- **First view of the oak:** It reads, at 36 pixels from the first fell on bare ground. The capture
  shows a clear spire on its hill, ahead of the knoll. The ray test gives 35.5 pixels, with or without 15 m trees,
  so the valley's trees don't hide it, but it has less than 1 pixel of margin.

### Gate 3: zone-design, after the first walk, 2026-11-02

- **Result:** Needs decision. A person walked the slice and couldn't find the oak.
- **Evidence:** Screenshots from the real client at the spawn point, and `just zone-view` with 58 views
  at 490 to 537 frames per second. Those now include `as_spawned` and one `in_game` view per landmark,
  framed by the real camera.
- **Notes:** The oak was being drawn. The player spawned facing north, with the oak 66 degrees to the
  right, and the camera's 0.3 radian tilt put the horizon in the top 10% of the screen. Looking straight
  at the oak with a level camera put the character's head over it. The earlier captures were aimed at
  the oak from eye height, so they couldn't show any of this. The person chose these changes:

  - New players face along the first route, which puts the oak ahead and slightly right.
  - The game's starting camera tilt drops to 0.15 radians everywhere, not just in zones.
  - Routes and places are painted on the ground, and place names float over them. A first try used
    posts, which stood where the player stands and blocked the view, so nothing solid marks a place.

### Gate 3: zone-design, scaled to 60%, 2026-11-02

- **Result:** Passed. A person walked the slice at this size and passed the gate, as the Decisions say.
- **Evidence:** `just zone-check assets/zones/oakhallow/shape.ron`, and `just zone-view` with 58 views,
  57 at 450 to 549 frames per second and one at 230, which was not investigated. The first fell's
  `in_game` capture shows the oak as a clear spire. The paper model was rerun at the new size for
  everything past the slice, and it redrew the map. The tree sight test was rerun for the knoll and
  the town's smoke, but not for the oak.
- **Notes:** The land's positions and widths shrank to 60%, and its heights shrank by the same amount
  towards the 50 m valley floor, so slopes barely changed: the steepest on the route is 41%, up from
  38%. Heights alone left at full size gave 66%. These kept their size, because they stand on the land
  rather than being part of it: the oak, the smoke columns, the palisade, the level ground under the
  town and the home, and the city, which also stays 1.5 km past the brow. Moved with the land, the city
  nearly filled the screen from the brow and showed from the log road.
  - **The palisade:** The decision said 80 m past the crest. It's now about 50 m, in proportion, and
    that's unproven until the slice reaches it.
  - **The gate 2 pass:** It was given to the larger layout. The layout is the same, but the numbers
    are new, so a person should say whether it still stands.

| Measure | Before | Now | Target |
|---|---|---|---|
| Route as far as the oak | 5.2 km, 13.5 minutes | 3.1 km, 8.1 minutes | None of its own |
| Whole natural route, on paper | 10.0 km, 25.9 minutes | 6.0 km, 15.5 minutes | 15 to 30 minutes |
| Footprint, on paper | 6.9 by 6.3 km | 4.1 by 3.8 km | About 4 to 8 km across |
| Oak from the first fell | 36 pixels | 59 pixels | 35 pixels |
| Knoll from the first fell | 39 pixels | 39 pixels, or 25 with trees on the line | 35 pixels |
| Longest gaps, by `zone-check` | 337 and 623 seconds | 231 and 402 seconds | Misses 90 seconds |

### Gate 4: zone-sites, back wood, 2026-11-02

- **Result:** Needs decision. The back wood's sites are placed in grey, and a person has to walk them.
- **Evidence:**
  - Shape: `assets/zones/oakhallow/shape.ron`, with 2 sites and 3 vignettes.
  - `just zone-check assets/zones/oakhallow/shape.ron` exits with success. It reports no site crowding
    a place, no site cutting a sight line, no site on blocked land, and no dead ends.
  - Captures, outside the repository, 73 views at 544 to 596 frames per second, with no trees,
    characters, or network:
    `<scratch>\oakhallow\gate4\final`.
  - The real server and client loaded this shape and spawned a player, with no warnings.
- **How it was measured:** `zone-check` now counts sites and vignettes. Each part of a site is checked
  as a solid on the ground: a place must have 8 m clear around it, which is past the real camera's 6.5
  m, and a site that lowers anything a place can read counts as cutting that sight line. `zone-check`
  still can't see trees, so enclosure comes from the paper's tree cover in `oakhallow\scaled`. The leg's
  own numbers come from a scratch copy of the shape, `gate4\leg.ron`, whose only route is that leg.
- **Notes:** No target changed. No terrain, place, landmark, or route moved. The route step in
  `zone-check` dropped from 100 m to 20 m so a vignette isn't walked past between samples, which moved
  the old gaps from 231 and 402 seconds to 236 and 407. `zone-view` gained each site's lure and a close
  view, which wasn't in the agreed code changes but is how step 6's lure views get made.

#### Where a player stops

The walk is `gate4\walk`, from a scratch shape with stops along the leg. The route is straight from the
home to the first fell, so the path has no turn of its own.

| Along the path | What the land does | What's placed there |
|---|---|---|
| 0 m | Level ground, with the path leaving between two sides | The holding |
| 170 m | Level, and nothing else in the wood to break it | The torn collar |
| 275 to 330 m | Level, about halfway | The smokehouse, 55 m off the path |
| 450 m | The ground starts to climb | The rooted ground, seen from 475 m |
| 590 m | The paper's wood stops | The last stump, 600 m along |
| 726 m | The first fell, where the route turns | Nothing, so its view stays clear |

The land is level for the first 450 m, so the things placed there make the stops. The holding, the
smokehouse, and the wood's edge are three clusters with quiet stretches between, not a steady beat.

#### Results

| Measure | Result | Target |
|---|---|---|
| Sites and vignettes in the region | 2 and 3 | Ceilings of 16 and 50 for the whole zone |
| Longest gap on the back wood's leg | 43 seconds | 60 to 90 seconds |
| Longest gap between sites on the leg | 83 seconds | 3 to 5 minutes |
| Solids on the painted path | None. The nearest stands about 10 m to the side | None of its own |
| Oak from the first fell | 59 pixels, unchanged | 35 pixels |
| Knoll from the first fell | 39 pixels on bare ground, unchanged | 35 pixels |

The first fell's `in_game` captures show the oak and the knoll with nothing in front of them. Every
site's `in_game` lure and close views were opened, and so were `as_spawned` and the first fell's. The
other views were not, because no site stands near those places.

| Lure | Distance | Pixels, bare ground | What the `in_game` capture shows |
|---|---|---|---|
| The holding | 40 m | 108 | The house left of the path and the pen right of it, both in frame at spawn |
| The torn collar | 52 m | 37 | A post beside the path, which reads as something and not yet as what |
| The smokehouse | 78 m | 84 | A hut and chimney, with sacks in a line leading back towards the path |
| The rooted ground | 59 m | 38 | A post and four long low shapes, with the path climbing beside them |
| The last stump | 59 m | 95 | A tall post with two low shapes beside it, ahead and left of the path |

The pen's corner was checked from the path ahead of it, in `gate4\pen`. It reads in grey: rails stop
short of the corner, and two lie outside it, pointing away.

#### Misses

Nothing was changed to pass one.

- **Some stories don't read in grey:** The pen and the smokehouse do. The collar reads as a post and a
  slab, and the furrows as low planks. The rubbed trunk, the snag, and the spared oak are all plain
  posts, so three vignettes share one silhouette until they have art. I judged the chain of events
  from what's placed, not from a capture, so gate 5 has to prove these three.
- **Enclosure is unproven:** No wood is drawn, so every capture shows the far valley and each lure's
  pixels are bare ground. By the paper, four of the five stand in wood with their viewers in wood, and
  the last stump stands just past the edge. Each lure is under the paper's 120 m and the forest fog's
  85 m. The first try judged the smokehouse from 97 m, past that fog, so its lure moved to 78 m.
- **The lures depend on gate 5:** The smokehouse's light and side track, and the collar's bell, are
  plans. Neither exists, so on the plan the collar is seen only by walking within 52 m. The Dressing
  section lists what's owed.
- **`zone-check` passes the home for two weak reasons:** It's not a dead end because the oak shows at 42
  pixels, which only happens on bare ground and which the wood has to hide, and because the holding
  shows at 108 pixels. The holding is what a player is standing in, not somewhere new. The real next
  things at the home are still the pen's broken corner, the path, and the bell, as the Skeleton plans.
- **The sight line test is narrow:** It checks the line to each sight's middle, so a site could cover a
  sight's edge and pass. That's what the captures are for.
- **The rest of the slice:** Its gaps still miss, because only this region has sites. See Targets.
- **The chain of hooks:** Both hooks run through the first fell. Neither can be played, because NPC and
  quest game modules aren't built.
- **Nobody has walked this:** The real game loaded it, but no person or independent walker has judged it.

#### For a person to decide

- Whether these five are the right ones, and whether five is too many for a 2-minute region.
- Whether the smokehouse should be forced by deserters, as placed. It brings the Theft thread to the
  zone's far end from their camp, and a smaller reading is that it's simply empty. The premise's own
  wording only says "empty smokehouses".
- Whether the house should stand in view at spawn, as placed, or behind the player, so that the first
  view is only the path.
- Whether a site's name should float over it like a place's, for walking the blockout. It isn't drawn
  now, so a person sees unnamed grey blocks.

### Gate 4: zone-design, back wood, 2026-11-02

- **Result:** Passed, by the design director, who walked the region in the real game
- **Evidence:** The five sites in the Sites table, the views in `gate4\final` and `gate4\labels`, and
  the walk with `just dev-zone`.
- **Notes:** The misses above still stand. Gate 5 owes the wood, the lures, and art that tells the three
  vignettes apart.

### Gate 5: zone-dressing, back wood, plan, 2026-11-02

- **Result:** Needs decision. The art requests and proposed mood are in the Dressing section, and the
  choices are below. The art pipeline and a person pass this gate.
- **Evidence:** All outside the repository.
  - The first dressing, at a29cf89, 73 views:
    `<scratch>\oakhallow\gate5\second`.
  - Warm air alone, 73 views, with the same planting:
    `<scratch>\oakhallow\gate5\plan\straw`.
  - A trial of the rest, 73 views:
    `<scratch>\oakhallow\gate5\plan\trial`.
  - Each trial folder has its dressing, `log.txt`, and `fps.txt`. `plan\contrast.ps1` measured the
    contrast below, and `plan\make-trial.js` built the trial's dressing.
- **Notes:** No shape, dressing, or code changed, because no new art has passed the art pipeline. The
  trial changed two lines of code for its run, the stand-in's rings and clearing by site part, and both
  were put back. Every capture named here was opened. `zone-check` passes with the committed dressing
  and with the trial, and every sight line keeps its size. Neither target nor limit moved.

#### What the first dressing showed

- **The wood is thinner than written:** It's written at 259 trees a hectare, and 105 plant. Twisted trees
  go first, and their 8 m spacing shuts out most of what follows. Common trees reach 72 of their 210 a
  hectare. So twisted trees are 27% of the wood, and their crowns are about half of what's in view.
- **The smokehouse stands in a meadow:** Its site circle reaches the farthest sack, so 54 m is cleared
  around it. The lure capture shows open ground where the wood should close in.
- **The frame rate depends on where you stand:** The average hides it. In this run of the same planting,
  49 open views average 553 and never drop under 500, and 24 views in the wood average 216, with 11
  under the 200 target and a worst of 153. The agreed run's worst was 142.
- **The home hides the oak, as it must:** The `in_game` capture shows only trees and fog in that
  direction.

#### Red crowns

Red is the kit's own color. `forest.sh` paints new brushwork into every leaf texture and keeps its hue,
so the recipe's "single green" can't change it. `Leaves_TwistedTree_C` is also what `Bush_Common` wears,
which is where the red bushes come from. The signed-off clearing has a little of this red at the back.
There it's a small accent among pines, and here it's half the view.

| Option | Cost | Effect |
|---|---|---|
| New green texture, on new copies of the models | One recipe entry and six small model files, through `art-integration` | Fixes this wood. The default forest and its signed-off images don't change |
| Re-bake the shared texture | One recipe change | Fixes both, and the art bible's on-style images need taking again |
| Drop twisted trees and bushes from this dressing | Data only | Loses the gnarled trunks, the most oak-like shapes in the kit |
| Keep them as a thin minority | Data only | Russet at 14 a hectare in the trial. It's still red, but it could suit a wood heading into winter |

I'd take the first, with the last as a stopgap.

#### Density and frame rate

The trial asked for common trees at 90 a hectare and twisted at 15, with a real-tree reach of 110 m, since
the wood's fog ends at 120. It also carries the old wood, the lower sun, and clearing by site part.

| | First planting | Trial |
|---|---|---|
| Trees a hectare, as planted | 105 | 179 |
| Wood views, average frames per second | 216 | 148 |
| Wood views under 200, of 24 | 11 | 23 |
| Worst view | 153 | 114 |
| Open views, average | 553 | 537 |

The trial's wood is what the brief asks for: close, with the path as the way on. It misses the 200
target in nearly every view, and that's before characters and network. The target stands, so the
plan needs a density between these, or a cheaper near tree. Trees 40 to 110 m away are the likely saving,
and I haven't tested that. Neither row has been judged in motion.

#### Far trees

The trial's lower crown and wider, darker shapes removed the sticks and the gaps. From 500 m and more, in
`main_town_west`, the wood reads as one mass. From about 120 m, in `first_fell_west`, it's rows of smooth
domes. So the fix works far away, and it isn't finished close to. These shapes are also still too
bright for the "dark blocks" the premise asks for.

#### The old wood

The trial plants only common trees on the blocked outline, at 30,313 trees and 70 a hectare each. Open
views lost 16 frames on average. `upper_fell_crest_north` shows a wall of wood at last, and the
first fell shows its top over the shoulder, running to the foot of the oak's hill. The oak itself stays
clear. `the wood below the oak` is bare too, and needs the same.

#### Mood against the brief

Today's air is `(0.42, 0.5, 0.53)`, copied from the default forest, whose code calls it "cold". So the signed-off forest images have this haze too, and warm air is a change from them, not
a return to them. I tested two.

| | Today | A: straw | B: amber, lower sun |
|---|---|---|---|
| Open air | `0.42, 0.5, 0.53` | `0.66, 0.57, 0.42` | `0.72, 0.56, 0.36` |
| Wood air | `0.42, 0.5, 0.53` | `0.50, 0.44, 0.33` | `0.52, 0.41, 0.27` |
| Sun height | 26 degrees | 26 degrees | 18 degrees |
| Oak against sky, first fell, 1.8 km | 50% | 46% | 47% |
| Knoll against sky, first fell, 1.2 km | 81% | 79% | 85% |
| Far ridge against horizon | 84% | 79% | 78% |

Landmarks keep their contrast through either, on grey art, and the chimney still shows at 78 m. B is the
closest to "low sun", with long shadows down the path, and its shadows at spawn are almost black. Whether
they're readable can only be judged on the character, and `zone-view` doesn't draw one. A is the safer
choice, and I'd start there. The oak hasn't been measured at 3 km, because the slice stops short of it.

Warm air doesn't finish the job:

- **The sky stays grey:** Its top half is grey-green in all three, and even B doesn't warm it. A mood has
  no control over the sky, so that needs code.
- **The wood's far edge is a flat band:** Past 120 m, trees are pure fog color against a sky that fog
  doesn't touch, so they show as a jagged cut-out. Warm air recolors it and doesn't soften it.

#### For a person to decide

- What to do about the red: which of the four options above.
- How close the wood should stand, given the frame rate: about 105 trees a hectare, about 179 with a
  cheaper near tree, or something between.
- Which mood: today's, A, B, or a mix, after walking it with a character.
- Whether a far tree is enough as a better shape, or needs art of its own.
- Whether the old wood's backdrop belongs to this calibration batch. It isn't in the Skeleton's regions,
  but the back wood's last view depends on it.
- Where a bell sound comes from. It could be made here by a script, recorded as "Made here", or a person
  could add a sound library to `docs/assets.md`.
- Which group of art requests goes first. I'd start with the wood's greens, then the signature group,
  because the three vignettes that don't read in grey are what gate 4 left owing.

### Gate 6: zone-walk, whole zone, 2026-12-21

- **Result:** Needs decision. What I could see led me to the town, the oak, the felling camp, the
  knoll, and the landing. The last 1 km, from the narrows to the gate, was never walked, and 12 of the
  28 sites were passed without being noticed.
- **Evidence:** 142 captures at fb43221, the last 5 taken after reading the plan, outside the repository, in
  `<scratch>\walk`.
  Files are named `x_z_tox_toz.png`, by where I stood and what I faced. `route.png` is the route on a map.
- **Coordinates:** x east, z as the game has it, so north is -z. The Skeleton's y is -z.
- **How blind it was:** I hadn't opened this brief, the data, or a map before step 5. Commit titles in my
  context had named "the swineherd's home" and "the gate". I judged positions from the images, so I
  twice lost a road at a bend that a player would have followed. Each stop shows only the directions I
  asked for, so a site noted as passed may have been just out of frame. I saw stills, not motion.
- **Length:** About 9.0 km in straight lines, 23 minutes at 6.4 m/s, in 28 steps. It counts a
  1 km jump from the farm to a path I had seen from the oak.

| # | Stood at | What drew me | Rewarded? |
|---|---|---|---|
| 1 | 384, -690 | A lit house with smoke, a path, a fence | Yes. The strongest opening the zone could have |
| 2 | 402, -703 | The house | Yes, somebody lives there |
| 3 | 425, -712 to 452, -703 | The fence, then rails down on its far side | Yes. The pen broke outwards. Beyond it, only trees |
| 4 | 440, -731 and 530, -797 | Only the path, dead straight into haze | No. Nothing beside the path asked to be looked at |
| 5 | 650, -883 to 617, -922 | A shape between trees, 40 m off | Yes. A hut with its door off and a dropped sack |
| 6 | 770, -970 | Light over a crest | Yes |
| 7 | 850, -1028 | The wood ends. A vast lone tree, and smoke to the right | Yes. The best moment of the walk |
| 8 | 972, -1116 | Tree and smoke compete. The path chose the smoke | Yes, a real choice |
| 9 | 1130, -964 and 1230, -867 | Smoke, then roofs at the path's end | Yes |
| 10 | 1330, -770 to 1425, -745 | The square, stalls, a well | Partly. The notice board is blank |
| 11 | 1480, -870 and 1600, -960 | The oak, always in view | Yes |
| 12 | 1640, -1040 | A fence and a scarecrow | Yes, a cabbage patch among stumps |
| 13 | 1780, -1160 to 2250, -1460 | The oak, growing | Yes, though only the oak carries this 700 m |
| 14 | 2400, -1480 and 2560, -1620 | The path up the hill | Yes, with the valley opening behind |
| 15 | 2590, -1655 to 2652, -1712 | The wedge and the scaffolds | Yes. The story reads without words |
| 16 | 2670, -1690 | Smoke in a clearing southeast, a path east, faint towers north | Yes, three things to want |
| 17 | 3010, -1480 to 3400, -1213 | The smoke, straight down the hill | No. Bare ground, and blocked land |
| 18 | 3600, -1078 to 3750, -975 | Smoke over a palisade | Yes. Tents, log piles, a hoist, a fire |
| 19 | 3560, -960 | A bald hill with a path over it | Yes, as a next thing |
| 20 | 3250, -900 to 2550, -740 | Only that hill, for over 1 km | No. Trees and grass |
| 21 | 2110, -650 | The top, with smoke on it | Yes. The best view of the whole valley |
| 22 | 2110, -632 to 2060, -570 | The smoke | Yes, a small lookout |
| 23 | 2400, -850 to 2650, -960 | A lone house seen from the hill | Yes, a farm |
| 24 | 3100, -1910 and 3170, -1955 | The path seen from the oak, into fog | Yes, the wood is at its best here |
| 25 | 3300, -2035 and 3345, -2030 | A signpost among log stacks | Partly. Its boards are blank |
| 26 | 3270, -1760 | The road south | No. I lost it, and saw only trees |
| 27 | 3328, -2120 to 3335, -2375 | A wide road north, and a cart | Yes, crates and barrels left behind |
| 28 | 3285, -2510 to 3180, -2790 | Only the road, which bends west | No. I lost it in fog, and nothing else drew me, so I stopped |

#### Worst problems, worst first

1. **Far trees are a different art style:** Past roughly 110 to 200 m, painted trees become dark, faceted
   blobs, often side by side with the painted ones. They're in nearly every open view.
   `2330_-1430_2400_-1440`, `2020_-1310_2200_-1300`, `3700_-1000_3800_-900`.
2. **The camp's smoke pulls a player into unmarked blocked land:** The straight line from the oak crosses "the
   wood below the oak" for about 210 m and "the east wall" for 150 m. Both look like open, walkable wood
   with no deadfall. I saw this in captures and the outlines, and never tested the collision. `2760_-1650_2950_-1530`, `3010_-1480_3200_-1350`.
3. **Ground cover stops on a ruler line:** At 3400, -1213 turf, ferns, and rocks end along x 3400, and
   past it is bare ground. It's also bare at 3010, -1480. The edge is the log road's outline in the
   dressing. `3400_-1213_3400_-1050`, `3400_-1213_3600_-1076`.
4. **The valley floor is empty and flat brown:** From 3250, -900 to 2550, -740 there's nothing to want but
   the knoll. Turf stops about 60 m out, so everything past it is one flat color.
   `2900_-820_2900_-600`, `2550_-740_2500_-600`, `972_-1116_1100_-1070`.
5. **Small sites read as scatter:** I stood about 19 m from the torn collar at 530, -797 and noticed
   nothing. `530_-797_560_-740`.

Also: stumps are bright orange, where the premise says grey. Fog switches within 35 m, from clear at 3200,
-1350 to thick at 3228, -1331. Single grass tufts are as big as bushes and grow out of stumps and rocks
(`3750_-975_3900_-873`, `3250_-900_3000_-840`). The camp's palisade is two loose panels guarding nothing.

#### Against the plan

- **Found, 12 of 28 sites:** The swineherd's holding, the smokehouse, Oakhallow town, the seed fields, the
  seed patch, the knoll's lookout, the bend farm, the felling camp, the wound, the landing stacks, the old
  boundary, and the lost wagon.
- **Passed without noticing, 12:** The torn collar, the rooted ground, the last stump, the gang's leavings,
  the crest camp, the bogged wagon, the log yard, the last look back, the acorn children's cart, the
  charcoal burner's, the split pine, and where it sleeps. I went back to three of their lures after
  reading the plan. The crest camp, the log yard, and the charcoal burner's do show from there, so
  those three lures work for a player who keeps to the road.
- **Never reached, 4:** The crown's milestones, the snapped team, the tally post, and the tally fence.
- **Places missed:** The upper fell crest, the bend, the foot of the climb, the brow, and the shut gate. I
  passed the narrows without knowing it was a place.
- **Against the intended lure:** I left the painted path for the oak past the town, and again for the camp's
  smoke. From the oak the smoke beat the city, which is faint, so I went away from the natural route.
- **Never wanted:** The bend. The road there wasn't in any view I took, and the knoll drew me past it.
- **`zone-check`, run after the walk:** Longest gap 147 seconds on the natural route, 131 round the bend, and
  104 up the knoll, all misses. Blocked share 28.6%, a miss. "Round the bend" crosses blocked land. It
  lists the main town and the narrows as dead ends, but the oak shows from the square
  (`1385_-717_1440_-770`). I agree about the narrows.
- **For a person:** Whether the smoke should pull off the natural route, and a walk from the landing to the
  gate, which this one can't vouch for.

### Gates 4 and 5: the whole zone, 2026-12-21

- **Result:** Passed by the integrator (Claude), not a person. The person was away and said: "I want the
  zone fully complete when I come back. You can make a judgement call on art decisions rather than waiting
  for me."
- **What that covers:** Every site past the back wood, the town's layout, every kit model, the regions past
  the back wood, the brighter haze, and the five proposed quest hooks.
- **For a person:** Walk it at gate 7. Overrule anything above.

### After the blind walk, 2026-12-21

| What the walk found | What changed |
|---|---|
| Far trees were another art style | They wear painted leaves, in each tree's own color |
| Blocked land looked open | A thicket where the old wood starts |
| Ground cover stopped on a ruler line | Region edges wander by a few meters, and the old wood has grass |
| The valley floor was empty and flat brown | The byre, the shuttered farm, and far ground that takes the turf's color |
| Small sites read as scatter | Trails, bigger lures, and open lanes to each. Six new scenes |
| Blank signs, orange stumps, grass growing out of trunks, a camp wall of two panels | Carved pictures, weathered grey, no small plants in trunks or rocks, and a wall either side of the road |
| Fog switched within 35 m on the log road | It deepens over 130 m |

- **The last kilometer:** The integrator looked at eight views from the narrows to the gate. Each shows the
  road leading on, and the city stays hidden until the brow. That isn't a blind walk.
- **Not repeated:** The blind walk hasn't been run again since these changes.
- **Not changed:** The camp's smoke still pulls players off the natural route. It leads somewhere worth
  going, so that's a choice for a person.

### Gates 2, 4, and 5: laid out again round its enemies, 2026-12-22

- **Asked for:** "I think the initial skeleton may need re-planning… I do want to make the world feel large,
  but it might be so large that it feels empty. We need to plan out different types of enemies that would
  appear here, such as wolves, bandits, etc." And: "There should be _some_ empty space between these things
  to make the world feel large, but you should always have something in vision that would point to the
  presence of something relevant to the zones quest or story." And: "it's okay to shrink/reshape the map as
  needed rather than just filling it to the brim". And: "I'd like you to solve this independently".
- **Result:** Passed by the integrator (Claude), not a person.
- **What was wrong:** The zone was a corridor with its hub at one end. The oak was 1.6 km from the town, the
  camp 2.4 km, and the gate 3.7 km, and one route went past everything once.
- **What the six Classic starting zones do:** See "Classic starting zones" in
  [the zone pipeline](../../zone-pipeline.md). They keep most places 400 to 1,000 m from a central hub.

| Measure | Before | After |
|---|---|---|
| Natural route | 5.6 km, 14.7 minutes | 4.1 km, 10.7 minutes |
| Routes | 4 | 7, with loops north and south of the road |
| Longest gap with nothing new | 89 seconds | 61 seconds |
| Longest walk with nothing ahead, natural route | 55 seconds | 22 seconds |
| Longest walk with nothing ahead, any route | 80 seconds | 24 seconds |
| Open ground with a site, sign, or smoke in view | 69.9% | 90.2% |
| Places an enemy family calls home | 2 | 6 |

- **How it shrank:** Empty stretches were squeezed, and the town, camp, and every site kept their size.
- **What went:** The sledge and the snapped team, which other scenes now do better.
- **Judgement calls a person may overrule:**
  - The thing from the old wood is a troll.
  - Stumplings and boggarts are the zone's two small fantasy creatures.
  - The deserters moved on the log yard this week, and burned part of it.
  - The natural route is under the bible's 15 minutes.
  - The new `threats` kit skipped its calibration batch.
- **What captures showed:** Trees hid the troll's lair, the tower was too thin to see from the first fell,
  and three scenes sat on steep ground or in a path. All were fixed and captured again.
- **Known misses:** The two walks and the blocked share in Targets. `zone-check` can't see trees, so what it
  counts as in view may be behind one.
- **Not done:** Nobody had walked it when this was written. No creature stands in it, so how crowded it
  feels with enemies is unproven.

### Gate 2: zone-design, the layout round its enemies, 2026-12-22

- **Result:** Passed, by the design director
- **Evidence:** Asked whether the layout felt right when they walked it, they answered "Feels right".
- **What that covers:** The layout. They didn't comment on the judgement calls above, so those stand unless
  overruled. The misses in Targets still stand.
- **Not covered:** Gate 7, a new blind walk, and how the zone feels with creatures in it.
