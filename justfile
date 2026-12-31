set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

export DAWN_ENV := "development"

# Set BLENDER to where Blender is, if it isn't on your path.
blender := (if os() == "windows" { "& " } else { "" }) + "'" + env("BLENDER", "blender") + "' -b --python-exit-code 1"

# List the available commands
default:
    @just --list

# Run the server and two clients
dev clients="2":
    cargo xtask dev --clients {{clients}}

# Walk a zone in the real game, for example: just dev-zone crates/world/assets/zones/sample.ron
dev-zone $DAWN_ZONE clients="1":
    cargo xtask dev --clients {{clients}}

# Run the server on its own
server:
    cargo run -p server

# Run one client, for example: just client 3
client id="1": cook
    cargo run -p client -- --client-id {{id}}

# Run one game module's sandbox, for example: just sandbox movement
sandbox name: cook
    cargo run -p {{name}} --example {{name}}_sandbox --all-features --features sandbox_kit/dev

# Capture a zone from above and from a player's eye, for example: just zone-view crates/world/assets/zones/sample.ron ../shots
zone-view shape folder *views: cook
    cargo run -p world --example zone_view --all-features -- {{shape}} {{folder}} {{views}}

# Measure a zone against the world bible, for example: just zone-check crates/world/assets/zones/sample.ron
zone-check shape:
    cargo run -p world --example zone_check -- {{shape}}

# Turn the source art in assets/ into what the game reads, or with --fresh, cook everything again
cook *args:
    cargo run -p client --example cook --features cook -- {{args}}

# Send models from a Blender file in art/ to assets/, for example: just send rural_props cart
send file *models:
    {{blender}} art/{{file}}.blend -P tools/blender/send.py -- {{models}}

# Photograph what's in a Blender file, for example: just photo rural_props ../shots/props cart
photo file name *models:
    {{blender}} art/{{file}}.blend -P tools/blender/photograph.py -- {{name}} {{models}}

# Show art under the game's real mood, for example: just lookdev --capture ../shots
lookdev *args: cook
    cargo run -p client --example lookdev -- {{args}}

# Run every test in crates and libs
test:
    cargo nextest run --workspace --exclude xtask

# Run functions and modules in isolation
test-unit:
    cargo nextest run --workspace --exclude xtask --lib --bins

# Run the real server or client against a fake other side
test-integration:
    cargo nextest run --workspace --test integration

# Run the real server and clients together
test-e2e:
    cargo nextest run --workspace --test e2e

# Fail if unit and integration tests cover under 90% of changed lines
coverage *args:
    cargo xtask coverage {{args}}

# Run every check that CI runs, except the tests
check:
    cargo fmt --all --check
    cargo xtask check-architecture
    cargo xtask check-app-sides
    cargo xtask check-tests
    cargo clippy --workspace --all-targets -- -D warnings
    cargo clippy -p client --example cook --features cook -- -D warnings
    bevy_lint --workspace --all-targets
    cargo xtask check-isolated

# Format all code
fmt:
    cargo fmt --all

# Show whether a newer Bevy is published and our dependencies support it
upgrade-status:
    cargo xtask upgrade-status
