# <img src="icon.svg" width="48" alt=""> SnapLook

A client mod for [Horizon](https://playhorizon.dev): **hold V** to glide out to the third-person back view, let go to
glide back. It is F5's view, only quicker.

## Install

Built for Horizon **Nightly 2026-12-28** ([`0ee5716`](https://github.com/horizon-rust/horizon/commit/0ee5716f88bfaa425dfff7755b64244b5e99f17d)).

1. Download `snaplook.hmod` from [Releases](https://github.com/Kartvya69/SnapLook/releases).
2. Put it in the `horizon-mods/` folder of your game folder (the folder that holds `options.txt`).
3. Add the line `mod.snaplook:true` to `horizon-mods.txt`, beside `options.txt`.

To upgrade, replace the old `snaplook.hmod` and restart Horizon. If Horizon flags the version change when you open an
existing world, choose **Back Up and Open**.

It is a WebAssembly mod, so it runs sandboxed and the same file works on Windows, macOS and Linux. The Mods page says
it "may add blocks, items, mob effects and entity types": Horizon's tool requires every mod to declare that, and
SnapLook adds none of them.

## Settings

**Options > Mods > SnapLook > Config**

| Setting | Default | |
| --- | --- | --- |
| Hold to Look (Third Person) | V | The key to hold. Also in Controls. |
| Smooth Glide | On | Off switches instantly. |
| Glide Time (s) | 0.15 | 0.05 to 0.5, out and back. |

## Behaviour

- Letting go returns you to the view you came from, first person or the front view.
- If you are already in the back view, holding the key does nothing.
- Pressing F5 while holding takes over: SnapLook leaves the camera alone until you press the key again.
- Opening a screen or leaving the world ends the hold.

## Build

Needs Rust 1.95 or newer.

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon --rev 0ee5716f88bfaa425dfff7755b64244b5e99f17d cargo-horizon-mod
cargo horizon-mod build --wasm   # writes target/horizon-mod/snaplook.hmod
cargo test                       # after the first build has fetched the SDK
```

To move to a newer Horizon build: `cargo horizon-mod update`.

## Licence

MIT
