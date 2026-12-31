# Art bible

**Status:** The art director chose modern stylized fantasy on 2026-12-22, replacing the low detail look signed
off on 2026-11-01. The same day they narrowed it to a serious look with classic roots, "not so soft and
doughy like a disney movie". They haven't signed off this wording or the examples yet. Most art in the game was made
for the old target, so being in the game doesn't make something a reference.

This is the target every new asset is judged against. Add a case here with an example when a new
one comes up. For how art gets into the game, see [the art pipeline](../art-pipeline.md).

## The look

Serious, classic fantasy made with modern tools: strong, angular shapes with painted color, sculpted surface
detail, materials that take the light the way they should, and rich lighting. It's stylized by choice, not
because detail is missing.

The mood to keep is the early 2000s fantasy MMO: a harsh, old, lived-in world that takes itself seriously. The
part to modernize is the detail, materials, and light. An animated family film is the wrong direction, however
well made: no puffy shapes, rubbery surfaces, big-eyed faces, or candy colors.

## Reference games

Compare our art with these. Nobody has to match a whole game, only the part listed.

| Game | Compare | Don't copy |
|---|---|---|
| *World of Warcraft Forever* and *Classic* | Mood, silhouettes, landmarks, and how a view is framed in layers | Its low detail |
| *No Rest for the Wicked* | Painted surfaces, hard edges, and rich light | Its body proportions, which are too distorted, and its darkness, which is too much for most zones |
| *Dishonored 2* | Materials, faces, and hard planes | Its industrial setting |
| *Guild Wars 2* | Large painterly landscapes and rock | Its bright effects and costumes |

Modern *World of Warcraft* and *Kena* aren't references, because they're closer to an animated film. Reference
screenshots are copyrighted, so keep them out of this repository, and never feed them to an image model.

## Pillars

- **High fantasy:** The one mood that ties every zone together.
- **Hand-crafted:** It looks painted by a person. This describes the result, because generated
  textures are allowed under the rules in [docs/assets.md](../assets.md).
- **Grounded:** Stylized but serious and weighty, never bouncy, toy-like, cute, or childish.
- **Weathered:** Things are old, heavy, and used. They're chipped, split, patched, and stained, not melted.

## World rules

These apply everywhere, and they're what make different zones feel like one game.

| Topic | Rule |
|---|---|
| Shape | Clear silhouettes first, then a few medium shapes, then small detail where the eye should rest. Build forms from firm planes that meet at a clear edge. Bevels are narrow and chipped, not wide and rounded. Things that are round in life, such as a barrel, look smooth at 1 meter. |
| Proportions | Close to real, and a little heavy. Exaggerate weight and wear, not cuteness. |
| Color | Firm, visible brushwork that follows the form, with no ink outlines. Colors are muted, and bright ones are rare. Small painted marks are fine, and scan noise isn't. Don't paint in sunlight or cast shadows, because the game's light adds them. |
| Surface | Solid surfaces have a normal map of sculpted forms, such as chips, folds, grain, and cracks. Keep the forms large, deliberate, and crisp, not fine and noisy, and not blurred. |
| Materials | Stone, wood, cloth, metal, and wet ground each have their own roughness, so they can be told apart by how they shine. |
| Contact | Things sit in the world, not on it. Crevices darken, and ground is worn, dirty, or overgrown where it meets a wall, rock, or trunk. |
| Values | Keep textures neutral, so that lighting and fog carry the mood. |
| Large shapes in textures | Tiling textures can't contain big features, because they'd visibly repeat. |

The player's character is the reference for quality, and everything else should hold up beside it. The
color is painted, the folds and quilting have real form, and the buckles read as metal.

![The character at 1 meter, with painted color, sculpted folds, and metal buckles](images/on-character.jpg)

## Zone rules

Each zone sets its own palette, lighting, and fog, so a dark graveyard and a bright, strange forest can
both belong. Zones can't break the world rules.

A zone writes its mood in its `dressing.ron`. A blockout has none, and takes a plain grey one.

### The forest

Warm, low sun through haze, with deep but readable shadow. Greens are muted, with warm earth.

These are references for mood only. Their ground, rocks, and plants were made for the old target.

![The clearing, for the forest's mood](images/on-clearing.jpg)
![The path, for the forest's mood](images/on-path.jpg)

### Oakhallow

Late gold sun against cool shade, with blue haze in the distance and teal haze inside the wood. A person
left the choice to the integrator on 2026-12-22, and it replaces the straw haze from 2026-11-02. The
integrator picked these examples too, and nobody has signed them off. They show the place as it is today,
not the quality to match.

- **Green against gold:** Living ground is muted green. Felled ground is dry gold with weathered grey stumps.
- **Buildings:** Rubble footings, dark oak frames, lime daub, and shingle or thatch, a little crooked.
- **One red:** Only cloth and the crown's paint are red.

![The spawn point, with the swineherd's house](images/oakhallow-home.jpg)
![The great oak from the first fell](images/oakhallow-oak.jpg)

## Readability

A player has to stay readable in shadow. Judge how dark is too dark per zone, by looking at the
character, because a count of dark pixels can't tell mood from a mistake.

## Off style

Each of these was tried, and doesn't fit for the reason given.

| Example | Why it's wrong |
|---|---|
| ![Photo-scanned ground](images/off-photo.jpg) | **Too realistic.** Scanned noise and white light fight the painted models. |
| ![Outlined cartoon ground](images/off-outlines.jpg) | **Too cartoony.** Ink outlines and bright objects read as a mobile game, not Grounded. |
| ![Rock at 1 meter](images/off-flat.jpg) | **Too simple.** Painted color on a bare shape. The edges are sharp, the seams show, and nothing but color says it's stone. |
| ![Dark path](images/off-dark.jpg) | **Too dark.** The character sinks into the shadow. |

## Lighting

Warm, low light with haze holds the world together, and white, even light flattens it. Compare the clearing
above with the photo-scanned example.

- **Separation:** The sun, the shadows, and the haze shouldn't all share one hue. A place should still read
  clearly in black and white.
- **One material:** Grass still has to look like the same grass where a shadow crosses it. Shade is cooler and darker, not
  another color.
- **Range:** Every view needs some true darks and some highlights.

## Art supply

Painted color is generated with SDXL through a local ComfyUI. The prompts that work describe
the look in plain words: soft blended brushwork, muted colors, even diffuse light, and a uniform
surface with no large shapes. They never name another game or a living artist. "Soft" suited the old target, so
new prompts should ask for firm, visible brushwork instead.

SDXL only makes color. Normal, roughness, and occlusion maps come from a sculpted model, or from a source
[docs/assets.md](../assets.md) allows. Don't filter the painted color into a normal map, because brushstrokes
and painted shadows become false bumps. Check for the same mistake in maps made by an AI model.

The settings and seeds behind everything in these images are in
[tools/art-bake/forest.json](../../tools/art-bake/forest.json).
