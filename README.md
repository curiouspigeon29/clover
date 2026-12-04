<p align="center">
  <img src="public/clover.png" width="72" height="72" alt="Clover">
</p>

<h1 align="center">Clover</h1>

<p align="center">Isolated Chrome profiles on macOS.<br>Each profile is its own Chrome copy — cookies and logins never mix.</p>

## Setup

Needs **macOS 12+**.

```bash
xcode-select --install
```

Then install [Node 22+](https://nodejs.org/), [pnpm](https://pnpm.io/), and [Rust](https://rustup.rs/):

```bash
brew install node
corepack enable
corepack prepare pnpm@10 --activate
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Open a new terminal, then:

```bash
git clone https://github.com/curiouspigeon29/clover.git
cd clover
pnpm install
```

## Run

```bash
pnpm tauri dev
```

Use the Clover window, not a browser tab.

## Build

Apple silicon:

```bash
pnpm build:mac
```

Intel:

```bash
pnpm build:mac-intel
```

The app lands in **`builds/macos/`** (`Clover.app` and a `.dmg`). Drag the app to `/Applications`.

If macOS blocks it: right-click → **Open**, or `xattr -cr /Applications/Clover.app`.

## License

[MIT](LICENSE)
