<p align="center">
  <img src="assets/logo.webp" alt="A chrome broom sweeping a measuring arrow" width="200">
</p>

<h1 align="center">Tidy Dimensions</h1>

<p align="center"><strong>One click puts every sketch dimension in order</strong></p>

<p align="center">
  A plugin for <a href="https://solidcraft.io">SolidCraft</a>. It arranges the dimensions of a sketch in even<br>
  rows and columns. Your shape and its values never change.
</p>

<p align="center">
  <a href="https://github.com/truehazker/solidcraft-tidy-dimensions/releases/latest/download/tidy-dimensions.zip"><strong>Download tidy-dimensions.zip</strong></a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT"></a>
  <a href="https://github.com/truehazker/solidcraft-tidy-dimensions/releases/latest"><img src="https://img.shields.io/github/v/release/truehazker/solidcraft-tidy-dimensions?color=brightgreen" alt="Latest release"></a>
  <a href="https://github.com/truehazker/solidcraft-tidy-dimensions/actions/workflows/ci.yml"><img src="https://github.com/truehazker/solidcraft-tidy-dimensions/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <img src="https://img.shields.io/badge/SolidCraft-0.74.0%2B-5856d6" alt="SolidCraft 0.74.0 or newer">
</p>

<p align="center">
  <img src="assets/demo.gif" alt="A sketch with tangled dimensions. One click on Tidy puts them in even rows and columns around the shape." width="760">
</p>

---

It is for anyone whose sketch has more dimensions than they can read. Only the numbers and their
lines move, and one undo puts everything back.

## Install

1. [Download `tidy-dimensions.zip`](https://github.com/truehazker/solidcraft-tidy-dimensions/releases/latest/download/tidy-dimensions.zip).
2. In SolidCraft 0.74.0 or newer, open **Preferences › Plugins**.
3. Choose **Install plugin…** and pick the zip.

SolidCraft offers new versions on the plugin's card.

## Use

1. Open a sketch.
2. Select the dimensions to arrange. To arrange all of them, select nothing.
3. On the **Sketch** tab, in the **Tidy Dimensions** group, click a button.

| Button | What it does |
| --- | --- |
| **Tidy** | The usual layout for parts: shortest nearest, steps on one line, lines clear of the shape |
| **Stack** | All on one side, each on its own line |
| **Line Up Horizontally** | Horizontal dimensions on one level line |
| **Line Up Vertically** | Vertical dimensions on one upright line |
| **Stagger** | As Stack, with neighbouring numbers moved apart |
| **Building Plan** | The usual layout for floor plans: rows above and to the right, each overall size outermost, rooms measured inside |

Tidy follows the rules that ISO 129-1 and ASME Y14.5 share. Building Plan follows common practice
for architects' drawings.

It arranges horizontal and vertical dimensions. Slanted, radius, diameter and angle dimensions
stay where they are.

## Build

You need Rust with the `wasm32-unknown-unknown` target,
[wasm-tools](https://github.com/bytecodealliance/wasm-tools) and `solidcraft-cli` from the
[SolidCraft releases](https://github.com/tangency-labs/solidcraft/releases).

```sh
./build.sh
```

It builds the plugin, checks it and packs `tidy-dimensions.zip`.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[MIT](LICENSE). The plugin interface under `wit/` comes from SolidCraft and keeps
[its own MIT notice](wit/LICENSE).
