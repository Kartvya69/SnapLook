# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

SnapLook is a client-side WebAssembly mod for Horizon Launcher (Minecraft Java rewritten in Rust): hold V to see F5's
third-person back view, release to return. The owner wants it to stay that: "the same as F5, just faster". A camera
distance option was removed on request.

## Commands

```sh
cargo horizon-mod build --wasm    # run first in a fresh clone; writes target/horizon-mod/snaplook.hmod
cargo horizon-mod check           # package rules, cargo check for host and wasm32
cargo test                        # unit tests
cargo test f5_during_a_hold       # one test, by name substring
cargo fmt --check && cargo clippy --all-targets
cargo horizon-mod hooks camera    # search the pinned build's hooks
cargo horizon-mod update          # move to a newer Horizon build
```

- `cargo test` and clippy fail with "no matching package named `horizon-mod-api`" until a `cargo horizon-mod` command
  has fetched the SDK into `.horizon/sdk/`.
- `check` fails with "[wasm] is declared but the package has no mod.wasm" until `build --wasm` has run.
- `build --wasm` rewrites the `[wasm]` table in `horizon-mod.toml` (hash and toolchain). Don't edit it by hand.
- The tool should match the SDK commit in `Cargo.toml`'s `[package.metadata.horizon]`:
  `cargo install --locked --git https://github.com/horizon-rust/horizon --rev <sdk> cargo-horizon-mod`.
- `capabilities = ["registries"]` in the manifest is mandatory even though the mod registers no content.

## Architecture

- `src/look.rs` is the whole behaviour as a pure state machine with no game calls. `Look::update(held, seconds,
  current_camera, options)` returns a perspective to switch to, and `Look::distance` returns an override only while the
  mod owns the camera. Behaviour changes and their tests belong here.
- `src/lib.rs` adapts it to Horizon's hooks. `camera_pose` is the per-frame driver: the mod has no wall clock, so time
  is `client_tick_post`'s tick count plus the frame's partial tick. `camera_distance` applies the glide,
  `client_disconnecting` restores the view, and `register` declares the keybind and settings.
- Settings keys, their translation keys in `assets/snaplook/lang/en_us.json`, and the reads in `options()` must agree.
  A test checks the translations and the row count.

API signatures are in `.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs`; guides are under
`docs/modding/` in the horizon-rust/horizon repository. Host reads marked `WorldOnly` need a loaded world.

## Testing in the game

Unit tests don't cover the hooks, so check camera changes in a running game. It needs a Horizon build matching the SDK,
resources prepared from an owned copy of Minecraft (`horizon-prepare`), and, without a GPU or display, Xvfb with
Mesa's software Vulkan.

Copy the `.hmod` into `<game-dir>/horizon-mods/`, put `mod.snaplook:true` in `<game-dir>/horizon-mods.txt`, then drive
the game with `horizon-ctl` (beside `horizon-client`): `launch --world Test --creative --wait --offscreen --game-dir
<dir> --resources <prepared>`, `key v down`, `screenshot <png>`, `key v up`, `quit`.

- Release keys before leaving the world: `key ... up` is refused at the title screen and the key stays held.
- Changed settings persist in `<game-dir>/horizon-mods/.horizon-mod-data/snaplook/`.
- Restart the game after copying in a new `.hmod`.

On the original development server the game is already set up under `~/horizon-game/` (`client/`, `run/` as the game
folder, `minecraft/`).

## Releasing

Set the new version in both `horizon-mod.toml` and `Cargo.toml`, and attach the `.hmod` to a GitHub release. The
release and README name the Horizon Nightly the mod is built for.

The mod is listed through `mods/snaplook.toml` in `horizon-rust/horizon-mods` (first submission: pull request 4048).
For each update, open a pull request there that adds a `[[versions]]` record with the released file's SHA-256, points
`source` at the new tag and links the release file in the description. Upload the exact `.hmod` you hashed, and never
replace a published file. Validate with the `cargo-horizon-mod` revision in that repository's `.github/horizon-rev`.
`icon.png` is rendered from `icon.svg` with `rsvg-convert -w 512 -h 512`; the registry keeps its own copy in
`icons/snaplook.png`.
