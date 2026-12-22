# Contributing

## Setup

You need Rust, `just`, `cargo-nextest`, and `cargo-llvm-cov`. On Windows, you also
need the Visual Studio C++ build tools. `rust-toolchain.toml` selects the Rust version
and its components.

`just check` also needs `bevy_lint`, which finds Bevy-specific mistakes. Its support for Bevy
0.20 isn't in a release yet, so install the commit that CI uses, with the nightly toolchain it's
built on:

```bash
rustup toolchain install nightly-2026-05-28 --profile minimal --component rustc-dev --component llvm-tools
```

```bash
rustup run nightly-2026-05-28 cargo install --git https://github.com/TheBevyFlock/bevy_cli.git --rev faedd026f29c7a6e73a769b2fec3e32401c8e887 --locked bevy_lint
```

Then start the game:

```bash
just dev
```

## Making a change

1. Create a branch from `main`, such as `feat/quest-log` or `fix/rollback-snap`.
2. Read [docs/architecture.md](docs/architecture.md) if your change adds a crate, adds
   a dependency between crates, or changes `foundation`.
3. Read [docs/assets.md](docs/assets.md) if your change adds an asset.
4. Write tests with `#[spec]` at the lowest level that shows the behavior.
5. Run the checks below.
6. Open a pull request into `main`.

## Changing movement tuning while the sandbox runs

You can change movement speed without restarting or recompiling:

1. Start the sandbox:

   ```bash
   just sandbox movement
   ```

2. Open [crates/movement/assets/sandbox_tuning.ron](crates/movement/assets/sandbox_tuning.ron).
3. Change a speed such as `run_speed` and save the file. Within about a second, the
   terminal prints `Applied movement tuning`, and the capsule moves at the new speed.

- **Mistakes in the file:** The terminal shows the line and column of the error, and the
  sandbox keeps the last good values. Fix the file and save it again.
- **Restarting:** The sandbox starts from whatever the file says, so a change stays
  until you edit it again. A broken file stops it from starting.
- **World size:** `world_half_extent` also applies live, but the ground keeps its size
  until you restart.
- **Other code:** This only covers the tuning file. Rust changes still need a restart,
  and `just dev` doesn't read this file. It takes its values from
  `movement_config()` in `crates/protocol/src/lib.rs`.

This relies on Bevy's `file_watcher` feature, which `just sandbox` turns on through
`sandbox_kit/dev`. Plain `cargo run` reads the file once, at startup.

## Before opening a pull request

```bash
just check
```

```bash
just test
```

```bash
just coverage
```

CI runs the same checks. Pull requests must have at least 90% test coverage on changed
lines. The job summary lists any uncovered lines with a suggested test level.

## Commit messages

Commits follow [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<scope>): <description>
```

For example:

```text
feat(movement): add swimming speed to MovementConfig
fix(server): remove players after a client timeout
test(client): cover rollback after a server correction
```

### Types

| Type | Use it for |
|---|---|
| `feat` | A new feature or player-visible behavior |
| `fix` | A bug fix |
| `refactor` | A code change that doesn't alter behavior |
| `perf` | A performance improvement |
| `test` | Adding or changing tests |
| `docs` | Documentation only |
| `build` | Dependencies and build configuration |
| `ci` | GitHub Actions workflows |
| `chore` | Maintenance that doesn't fit the types above |

### Rules

- **Scope:** Use the crate or game module name, such as `movement` or `xtask`. Leave it
  out if a change spans the whole project.
- **Description:** Write in the imperative mood, in lowercase, with no period at the
  end. "add swimming speed" works, but "Added swimming speed." doesn't.
- **Breaking changes:** Add `!` after the type or scope, and explain the change in a
  `BREAKING CHANGE:` footer. Also increase `PROTOCOL_ID` if older clients can no longer
  connect.
- **One purpose:** Keep each commit to one logical change, with its tests included.
- **Body:** Add one when the reason for a change isn't obvious. Explain why, not what.

## Pull requests

- `main` only accepts pull requests, so work on a branch.
- Use a Conventional Commits title, since it describes the whole change.
- Fill in every section of the
  [pull request template](.github/pull_request_template.md). The GitHub website loads
  it automatically, but `gh pr create` skips it with `--body` or `--fill`.
- Keep each pull request focused. Separate unrelated changes.
