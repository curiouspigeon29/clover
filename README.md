<p align="center">
  <img src="builds/macos/code/public/clover.png" width="72" height="72" alt="Clover">
</p>

<h1 align="center">Clover</h1>

<p align="center">Isolated Chrome profiles.<br>Each profile is its own Chrome copy — cookies and logins never mix.</p>

## Setup

```bash
xcode-select --install
```

Install [Node 22+](https://nodejs.org/), [pnpm](https://pnpm.io/), and [Rust](https://rustup.rs/):

```bash
brew install node
corepack enable
corepack prepare pnpm@10 --activate
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

```bash
git clone https://github.com/curiouspigeon29/clover.git
cd clover/builds/macos/code
pnpm install
```

## Run

```bash
pnpm tauri dev
```

Use the Clover window, not a browser tab.

## Build

```bash
pnpm build:mac
```

Intel: `pnpm build:mac-intel`

The app is written to `builds/macos/` (`Clover.app` and a `.dmg`). Drag it to `/Applications`.

If it is blocked: right-click → **Open**, or `xattr -cr /Applications/Clover.app`.

## License

[MIT](LICENSE)
