# Agent instructions

Project Dawn is a 3D MMO built with Bevy and lightyear. The server is
authoritative: clients send requests, and the server decides what happens.

## Before changing code

Read [docs/architecture.md](docs/architecture.md) before adding a crate, adding a
dependency between crates, or changing `foundation`. It's the source of truth for
where code belongs.

## Rules

- Put game features in game module crates, not in the `server` or `client` apps.
- Check a new game module against "What makes a game module" in the architecture
  doc. Use "game module" for code and "domain" for the problem it addresses.
- Give game modules library-style boundaries: inject configuration, and never put
  secrets or tuning values in them. Copy `movement`.
- A game module is one crate. Client and server code go in `src/client/` and
  `src/server/` behind features. Only apps enable those features.
- Build shipped apps with `-p`. A `--workspace` build merges client and server code.
- Treat `foundation` as the last resort, and apply its tests in the architecture doc.
- Keep server-only rules out of client-reachable crates.
- Don't add game crates to `xtask`.
- Make and change models in the Blender files in `art/`, as in [Making art](docs/art-pipeline.md#making-art). Never build a
  model with a script, and never edit the copy in `assets/`.
- Follow [docs/assets.md](docs/assets.md) before adding an asset. Only pull CC0 assets
  from Poly Haven, ambientCG, or Quaternius, and ask a human before using any other source
  or licence. Use 1K textures by default, and record each download in `assets/SOURCES.md`.
  Only generate art the way that document describes.
- Don't weaken a check or raise a limit to get a change through. Fix the design,
  or ask a human to approve a rule change.

## Use the game development skills

For game work, open the matching skill below before you start, and use it for technique. They come from
[awesome-gamedev-agent-skills](https://github.com/gamedev-skills/awesome-gamedev-agent-skills), and
each person installs them for themselves, so they aren't in this repository. If you don't have them,
carry on with the docs here.

| Task | Skill | Read first |
|---|---|---|
| Any Bevy code | `bevy-ecs` | [docs/architecture.md](docs/architecture.md) |
| Zones, layouts, and landmarks | `level-design` | [docs/zone-pipeline.md](docs/zone-pipeline.md) and [docs/world/bible.md](docs/world/bible.md) |
| Models and textures | `create-game-assets` | [docs/art-pipeline.md](docs/art-pipeline.md), [docs/art/bible.md](docs/art/bible.md), and [docs/assets.md](docs/assets.md) |
| Light, fog, color, and effects | `game-visuals`, and `shader-programming` for shaders | [docs/art-pipeline.md](docs/art-pipeline.md) and [docs/art/bible.md](docs/art/bible.md) |
| Terrain noise and scatter | `procedural-gen` | [docs/zone-pipeline.md](docs/zone-pipeline.md) |
| Enemies and NPCs | `game-ai`, and `ai-behavior-trees-utility-ai` for behavior trees | The zone's brief in `docs/world/zones/` |
| Stats, combat, items, and quests | `rpg` | "Finding quests" in [docs/world/bible.md](docs/world/bible.md) |
| Conversations | `dialogue-systems` | The zone's brief |
| Movement and collision | `physics-tuning` | [docs/architecture.md](docs/architecture.md) |
| Controls and camera | `input-systems` and `camera-systems` | [docs/architecture.md](docs/architecture.md) |
| Hits, impact, and feedback | `game-feel` | [docs/art/bible.md](docs/art/bible.md) |
| HUD and menus | `game-ui-ux` | [docs/art/bible.md](docs/art/bible.md) |
| Sound and music | `audio-design` | [docs/assets.md](docs/assets.md) |
| Saving characters | `save-systems` | [docs/architecture.md](docs/architecture.md) |
| Frame rate | `performance-optimization` | "Technical spec" in [docs/art-pipeline.md](docs/art-pipeline.md) |

For anything else, `router` picks a skill. Only use `game-loop`, `prototype-fast`, or `game-docs` when a
person asks for them, because they bring a whole process of their own.

The skills don't know this game. Where they disagree with this file or the docs, follow the docs:

- **A person decides:** They pick the direction for art. For a zone, they accept the premise and the grey
  layout. Don't pass these points for them, even when a skill says to choose for yourself.
- **You accept the result:** Accept or reject finished art and finished zones yourself, with
  [the acceptance test](docs/art-pipeline.md#accepting-art). A person can overrule you. Never pass your own
  work without the test.
- **Examples:** Many are written for Godot or Unity. Take the idea, and write it for the Bevy version in
  `Cargo.toml`.
- **Commands and tests:** Use the `just` commands and `#[spec]`, not plain `cargo test` and `#[test]`.
- **Authority:** The server decides outcomes such as hits, loot, and saved progress. AI goes in a game
  module's `src/server/`.
- **Numbers:** Treat suggested values as starting points, and inject them as configuration. Loot tables and
  spawn rates are data the server loads, and never go in this public repository.
- **Try-outs:** Try a mechanic in a module's sandbox and a layout in a grey zone, not in a separate
  prototype project.
- **Records:** Record assets in `assets/SOURCES.md`, and designs in the existing docs. Don't start a
  separate manifest or design document.

## Commits

Follow [CONTRIBUTING.md](CONTRIBUTING.md), including its Conventional Commits format.

## Pull requests

`main` only accepts pull requests. Work on a branch, and open each pull request from
a filled-in copy of the template, because `gh` skips it when `--body` or `--fill` is
used:

1. Copy `.github/pull_request_template.md` to a temporary file outside the repository.
2. Complete every section and remove the HTML comments.
3. Only tick a Testing box if you ran that command and it passed.
4. Run `gh pr create --title "<conventional title>" --body-file <temporary file>`.

## Commands

| Command | Use |
|---|---|
| `just dev` | Run the server and two clients |
| `just sandbox <name>` | Run one game module's sandbox |
| `just photo <file> <name>` | Photograph the models in a Blender file in `art/` |
| `just send <file>` | Send the models in a Blender file in `art/` to `assets/` |
| `just cook` | Turn the source art in `assets/` into what the game reads, and check it against the art rules |
| `just lookdev` | Show art under the game's real lighting, or capture it with `--capture <folder>` |
| `just check` | Run formatting, architecture, lint, and isolated-build checks |
| `just dev-zone <shape>` | Walk a zone in the real game, instead of the forest |
| `just zone-view <shape> <folder>` | Capture a zone from above and from each named place |
| `just zone-check <shape>` | Measure a zone's routes, sight lines, and blocked land |
| `just fmt` | Format all code |
| `just test` | Run every test |
| `just coverage` | Fail if tests cover under 90% of changed lines, and list the gaps |
| `just upgrade-status` | Show whether a newer Bevy is published and our dependencies support it |

Windows you open must stay behind what the person at the computer is using, and never take focus. The
programs handle this when `AI_AGENT` is set, with or without `just`. If your tool doesn't set it, set
`BACKGROUND_WINDOWS=true` yourself. Only set it to `false` to measure a frame rate, and tell the person
first. Rebuild a program from before this rule, and don't keep old copies. Add `BackgroundWindowPlugin` to any new program that opens a window.

Run `just check`, `just test`, and `just coverage` before you call work finished. If
coverage reports lines, add tests at the suggested level unless a different level
fits the behavior better. For a change that only touches documentation, skip all three
and check its links instead.

## Upgrading Bevy

Follow [.agents/skills/upgrade-bevy/SKILL.md](.agents/skills/upgrade-bevy/SKILL.md) to
upgrade Bevy or lightyear, instead of a general skill. It's the only skill kept here,
because it's specific to this project. It lives in `.agents/skills/`, the location shared
across agents. Claude Code doesn't list that folder, so it also has a short pointer in
`.claude/skills/`, the same way `CLAUDE.md` points to this file.

## Testing

Use the testing levels in [docs/architecture.md](docs/architecture.md), and test at
the lowest level that can show the behavior. Write every test with `#[spec]` from
`libs/bdd`, using `given`, `when`, and `test` steps. Plain `#[test]` is rejected:

- **Unit:** `#[cfg(test)]` modules beside the code, for rules and plugins with no
  network.
- **Integration:** `tests/integration/` in `server` or `client`, using the
  fake client or stub server from `test_support`.
- **End-to-end:** `e2e`, for the few flows that need the real server and client.
