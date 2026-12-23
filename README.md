# FidoRust

FidoRust aims to be the spiritual successor to [FidoCAD](https://www.enetsystems.com/~lorenzo/fidocad.asp): a modern, capable, and efficient schematic editor available everywhere (desktop and web) without losing the simplicity and directness that made the original program legendary.

Heartfelt thanks to **Lorenzo Lutti**, the original author of FidoCAD, for a tool that shaped generations of hobbyists and professionals. My heartfelt thanks also to **Bruno Valente** for his advice, supervision, and testing.

Developed by **Lorenzo Valente** ([lorenzo.valente.my](https://lorenzo.valente.my))

Web app: [oneiros90.github.io/fidorust](https://oneiros90.github.io/fidorust/)

- Original `.fcd` format, [with a few additions](docs/fcd-format.md)
- Fast on large drawings: the document stays in WebAssembly, and WebGL2 draws it
- Desktop (Windows, macOS, Linux) and web
- Italian and English, light and dark theme
- Standard FidoCAD libraries (`stdlib`, `PCB`) included

## Technologies

- [Rust](https://www.rust-lang.org/): the editor, compiled to WebAssembly
- [Svelte](https://svelte.dev/) 5: the interface
- [Tauri](https://v2.tauri.app/) 2: the desktop app

| Path | What it is |
|------|------------|
| `crates/fidorust-core` | Documents, files, libraries and the editor |
| `crates/fidorust-gpu` | Drawing: WebGL2 canvas and SVG |
| `crates/fidorust-wasm` | The two above, as a JavaScript class |
| `apps/ui` | The interface |
| `apps/ui/src-tauri` | The desktop app |
| `tools` | Version bump, app icon, release scripts |

## Development

It needs [Rust](https://rustup.rs/) and [Node.js](https://nodejs.org/) 22. Commands run from `apps/ui`.

```bash
npm install
npm run dev:web        # web app at http://localhost:5173
npm run dev:desktop    # desktop app
npm run build          # installers of the desktop app
npm run build:web      # web app, in dist
```

Before a commit:

```bash
npm test               # Rust and interface
npm run check          # types of the interface
npm run format         # format the interface
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

`npm run bump` gives the project a new version and tags it. Pushing the tag builds the installers and the [site](https://oneiros90.github.io/fidorust/).
