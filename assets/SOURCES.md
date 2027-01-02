# Asset sources

Add one row per download or generated texture, in the same commit as the asset. See
[docs/assets.md](../docs/assets.md) for the rules.

| Asset | Source | Licence |
|---|---|---|
| `animations/UAL1_Standard.glb`: Universal Animation Library, Standard | [itch.io](https://quaternius.itch.io/universal-animation-library) | CC0 |
| `characters/Male_Head`: Universal Base Characters, Standard. Cut down to the head, eyes, and brows of `Superhero_Male_FullBody`, with unused vertex attributes removed. | [itch.io](https://quaternius.itch.io/universal-base-characters) | CC0 |
| `characters/Hair_Beard`: Universal Base Characters, Standard | [itch.io](https://quaternius.itch.io/universal-base-characters) | CC0 |
| `characters/Male_Ranger`: Modular Character Outfits - Fantasy, Standard, with unused vertex attributes removed | [itch.io](https://quaternius.itch.io/modular-character-outfits-fantasy) | CC0 |
| `characters/human_male/man.glb`, `shorts.glb`, `shirt.glb`, `throat.glb`, `trousers.glb`, `boots.glb`, `textures/Man_*`: The player character, bare, and what he wears, with the textures of his skin, eyes, hair, and clothes. Kept in `art/human_male.blend` | Made here | None needed |
| `animations/human_male.glb`: The player character's clips, kept in `art/human_male.blend` | Made here | None needed |
| `ground/Painted_Ground_Color`: Generated with SDXL 1.0. The prompt and seed are in `tools/art-bake/forest.json`. | Generated | CreativeML Open RAIL++-M model |
| `ground/Trodden_Path_*`: `forest_ground_04`, repainted with firm brushwork by us | [Poly Haven](https://polyhaven.com/a/forest_ground_04) | CC0 |
| `ground/Cropped_Turf_*`, `ground/Oak_Litter_*`: Sculpted and painted by us | Made here | None needed |
| `ground/Packed_Mud_*`: Sculpted and painted by us | Made here | None needed |
| `ground/Cart_Ruts_*`: Sculpted by us | Made here | None needed |
| `kits/old_wood/Oak_Bark_*`: `bark_brown_02`, repainted with firm brushwork by us | [Poly Haven](https://polyhaven.com/a/bark_brown_02) | CC0 |
| `kits/old_wood/great_wood_oak`: Kept in `art/old_wood_trees.blend`. It wears `Wood_Oak_Bark_*` | Made here | None needed |
| `kits/old_wood/Leaves_Great_Oak_*`: Modeled and rendered by us | Made here | None needed |
| `kits/old_wood/old_oak_*`, `kits/old_wood/young_oak_*`, `kits/old_wood/tall_oak`, `kits/old_wood/hazel`: Kept in `art/old_wood_trees.blend` | Made here | None needed |
| `kits/old_wood/Wood_Oak_Bark_*`: `Oak_Bark_*`, recolored and laid out as one tall sheet by us | [Poly Haven](https://polyhaven.com/a/bark_brown_02) | CC0 |
| `kits/old_wood/Leaves_Hazel_*`: Modeled and rendered by us | Made here | None needed |
| `kits/old_wood/Leaves_Bracken_*`: Modeled and rendered by us | Made here | None needed |
| `kits/old_wood/Leaves_Field_*`: Dock, parsley, plantain, sorrel, cabbage, and seed heads, modeled and rendered by us | Made here | None needed |
| `kits/old_wood/boulder_*`, `kits/old_wood/path_*`, `kits/old_wood/bracken_*`, `kits/old_wood/low_herbs`, `kits/old_wood/grass_tuft`, `kits/old_wood/tall_weeds`, `kits/old_wood/fallen_limb`: Kept in `art/old_wood_plants_and_stones.blend` | Made here | None needed |
| `weapons/felling_axe`: Kept in `art/weapons.blend` | Made here | None needed |
| `weapons/Felling_Axe_*`: Painted by us | Made here | None needed |
| `kits/rural_human/swineherd_house`: Kept in `art/cottage.blend` | Made here | None needed |
| `kits/common/Country_Parts_*`: Stone, timber, and iron, sculpted and painted in Blender | Made here | None needed |
| `kits/common/Straw_Thatch_*`, `kits/common/Straw_Ends_*`: Modeled straw by straw and rendered in Blender by us | Made here | None needed |
| `kits/common/Limewash_*`, `kits/common/Horn_Window`: Painted by us | Made here | None needed |
| `kits/common/Rough_Oak_*`: `rough_wood`, repainted with firm brushwork by us | [Poly Haven](https://polyhaven.com/a/rough_wood) | CC0 |
| `kits/old_wood/Split_Rock_*`: `rock_face`, repainted with firm brushwork by us | [Poly Haven](https://polyhaven.com/a/rock_face) | CC0 |
| `ground/Painted_Dirt_Path_Color`, `ground/Painted_Forest_Floor_Color`, `ground/Painted_Dry_Turf_Color`: Generated with SDXL 1.0. The prompts and seeds are in `tools/art-bake/forest.json`. | Generated | CreativeML Open RAIL++-M model |
| `kits/common/`: Building materials, generated with SDXL 1.0. The prompts and seeds are in `tools/art-bake/common.json`. `Cut_Oak` is painted here, and `Far_Leaves` is baked from the nature kit's leaves. | Generated, and made here | CreativeML Open RAIL++-M model |
| `kits/rural_human/`, `kits/fell/`, `kits/oakhallow/`, `kits/threats/`: Models kept in `art/rural_buildings.blend`, `art/rural_props.blend`, `art/fell.blend`, `art/oakhallow.blend`, and `art/threats.blend`, wearing `kits/common/` and the nature kit's bark and leaves | Made here | None needed |
| `ground/Flat_Normal`, `ground/Painted_Ground_Roughness`: Solid colors | Made here | None needed |
| `nature/`: Stylized Nature MegaKit, Standard, kept in `art/nature.blend`. Changed files are listed below. | [itch.io](https://quaternius.itch.io/stylized-nature-megakit) | CC0 |
| `nature/Rock_Medium_*`, `nature/textures/Rock_Medium_*_Color`: The kit's rocks, with a generated stone texture projected onto them and their UVs rescaled. `Rocks_Diffuse` was removed. | Generated, `tools/art-bake/forest.json` | CC0, and CreativeML Open RAIL++-M model |
| `nature/textures/Bark_NormalTree`, `Bark_TwistedTree`: Generated, replacing the kit's color textures | Generated, `tools/art-bake/forest.json` | CreativeML Open RAIL++-M model |
| `nature/textures/Leaf_Pine_C`, `Leaves_NormalTree_C`, `Leaves_TwistedTree_C`: The kit's leaf shapes, with generated brushwork inside them | Generated, `tools/art-bake/forest.json` | CC0, and CreativeML Open RAIL++-M model |
| `nature/textures/Leaves_TwistedTree_Green`: The kit's `Leaves_TwistedTree_C` shapes and alpha, with the same generated brushwork, recolored green. The color is `recolored_leaves` in the recipe. | Generated, `tools/art-bake/forest.json` | CC0, and CreativeML Open RAIL++-M model |
| `nature/TwistedTree_1_Green` to `TwistedTree_5_Green`, `nature/Bush_Common_Green`: Copies of the kit's models that wear `Leaves_TwistedTree_Green` and share the originals' bark | Stylized Nature MegaKit, [itch.io](https://quaternius.itch.io/stylized-nature-megakit) | CC0 |
