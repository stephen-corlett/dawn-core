# Zone brief: Oakhallow

The human starting zone, levels 1 to 10. See [the zone pipeline](../../zone-pipeline.md).
This is the current plan, so edit it in place. How it got here, including rejected ideas and old
positions, is in [its history](oakhallow-history.md), which nobody needs to read to work on the zone.

## Premise

Accepted by a person. It's the half-cut oak, changed as the Decisions say.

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
  human city at its far end. Its row is in [the atlas](../atlas.md).
- **Mood:** The art bible's forest: warm, low sun through haze, deep but readable shadow, muted greens,
  and warm earth. Standing wood is dim and close. Fells are brighter, with grey stumps, bramble, and
  thinner haze so the far view works, which needs fog that follows a place. The sun is warm, and the
  shade and haze are cool, so the two separate as [the art bible](../../art/bible.md#lighting) asks.

## Skeleton

Laid out again on 2026-12-22 from the enemies outward, and accepted by a person. It's a bent valley, with
loops back to a central town, and no long stretch of empty ground. Positions are in meters, with x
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

One row per site or vignette.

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

Only the hook: where it starts, and which existing places it uses. Rewards, spawns, and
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

Every region is dressed, in `dressing.ron`, which gives each one's reason. A person chose the
thinned shrubs, the dirt path, and the grassy floor. The integrator chose the rest, including the haze,
which a person left to them.

- **Kits:** `common` (building materials), `old_wood` (the back wood's trees, rocks, and undergrowth), `rural_human` (buildings and farm things), `fell` (what the
  gangs left), `oakhallow` (the oak, the fence, the city, and the beast's marks), and `threats` (what the
  enemies left and built). Their models are kept in Blender files in `art/`.
- **Regions:** The back wood, felling camp, stump knoll, upper fells, valley floor, oak spur, log road, and
  last rise are walked. The thicket, old wood, and country around are only seen.
- **The wood's south side:** Young oaks, hazel, and bramble on blocked land, where the walk from home looks. They match the back
  wood's trees. They're all young, because tall ones would shade the end of the walk.
- **The thicket:** Bramble and fallen trunks, 26 m deep, where the old wood starts. It tells a player from a
  distance that there's no way through, so blocked land never looks open.
- **Lures:** Nothing tall grows within 7.5 m of the line between a site and where it's first seen. Small
  sites off the path have a worn trail to them.
- **Scatter:** Shrubs and tall grass are sparse and small, so fights have room.
- **Mood:** Gold sun against cool shade. Open air is blue, `(0.62, 0.76, 0.86)` from 90 m to 9 km. The wood's
  is grayer, `(0.52, 0.565, 0.6)` from 32 to 260 m, and the valley floor's is paler, `(0.7, 0.8, 0.85)` from
  70 m to 6.5 km. The log road's air is greyer and closer. The back wood has its own
  light, with some thrown back from the sunlit grass, so its shade stays readable. A gap in
  its trees drops a band of sun across the first path.
- **Still to make:** The torn collar's bell. No approved library offers sound, and the workspace turns
  Bevy's audio off. Until then, a trail leads to the collar instead.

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
| Frame rate | 80 on average at 1440p, as in [the art pipeline](../../art-pipeline.md#technical-spec) | On 2026-12-22, 103 at the spawn point and 179 in the town, in the capture tool. Not measured with 1% lows, other players, or creatures |

## Decisions

Choices a person made, and why, oldest first. Only a person's choices go here. A later one wins, and
ones from before 2026-12-22 describe the older layout. Numbered gates and requests are explained in
[the history](oakhallow-history.md).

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
- **2026-12-21, finishing the zone:** "I want the zone fully complete when I come back. You can make a
  judgement call on art decisions rather than waiting for me."
- **2026-12-22, planning it again:** "I think the initial skeleton may need re-planning… I do want to make
  the world feel large, but it might be so large that it feels empty. We need to plan out different types of
  enemies that would appear here, such as wolves, bandits, etc."
- **2026-12-22, empty space:** "There should be _some_ empty space between these things to make the world
  feel large, but you should always have something in vision that would point to the presence of something
  relevant to the zones quest or story."
- **2026-12-22, the map's size:** "it's okay to shrink/reshape the map as needed rather than just filling it
  to the brim".
- **2026-12-22, the new layout:** "Feels right", after walking it.
- **2026-12-22, a freeze:** "Sounds good", to freezing the zone apart from the walk from the swineherd's home
  to the first view of the oak, from the first fell. That walk gets finished to
  [the art bible](../../art/bible.md)'s new target, and the rest waits for it to pass.
- **2026-12-22, the light:** "Whichever shade you think best represents a Triple A fantasy game with classic
  inspiration. We'll eventually add day night cycles", on being shown three options. The integrator chose
  cool shade against a gold sun, which replaces the straw. A low, violet last light was the third option, and
  can start the sunset once days pass.

## Status

The zone is laid out and dressed from end to end, and a person has accepted the layout. It's frozen, apart
from the walk from the swineherd's home to the first fell.

- **Waiting for a person:** Walking the finished zone.
- **Theirs to overrule:** The agent chose these, and nobody has signed them off:
  - The sites past the back wood, and all but the first two quest hooks
  - The kit models, and the cool haze
  - A troll as the big creature, with stumplings and boggarts as the small ones
  - Deserters taking over the log yard
  - The camp's smoke pulling players off the natural route
- **Missed targets:** Route length, blocked share, and two walks with nothing ahead. See
  [Targets](#targets).
- **Unchecked:** Nobody has walked the current layout without knowing the plan. How crowded it feels with
  creatures, or with other players, is unknown until those exist.
