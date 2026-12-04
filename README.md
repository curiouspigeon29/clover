<p align="center">
  <img src="builds/macos/code/public/clover.png" width="72" height="72" alt="Clover">
</p>

<h1 align="center">Clover</h1>

<p align="center">Isolated Chrome profiles.</p>

Code for each desktop target lives under `builds/`:

```text
builds/macos/code
builds/windows/code
builds/linux/code
```

The three trees are the same. Installers are written next to `code/` after a build.

## Setup

Install [Node 22+](https://nodejs.org/), [pnpm](https://pnpm.io/), [Rust](https://rustup.rs/), and Chrome (or Chromium / Brave).

macOS:

```bash
xcode-select --install
brew install node
corepack enable && corepack prepare pnpm@10 --activate
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
cd builds/macos/code
pnpm install
```

Windows (PowerShell):

```powershell
winget install OpenJS.NodeJS.LTS
corepack enable
corepack prepare pnpm@10 --activate
winget install Rustlang.Rustup
cd builds\windows\code
pnpm install
```

Linux (Debian / Ubuntu):

```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev patchelf
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
corepack enable && corepack prepare pnpm@10 --activate
cd builds/linux/code
pnpm install
```

## Run

```bash
pnpm tauri dev
```

Use the Clover window, not a browser tab.

## Build

| Platform | Command | Output |
| --- | --- | --- |
| macOS | `pnpm build:mac` | `builds/macos/` `.app` + `.dmg` |
| Windows | `pnpm build:win` | `builds/windows/` NSIS `.exe` |
| Linux | `pnpm build:linux` | `builds/linux/` `.deb` + `.AppImage` |

Or `pnpm build:desktop` on the machine you are on.

Installers are also on [Releases](https://github.com/curiouspigeon29/clover/releases).

## License

[MIT](LICENSE)
