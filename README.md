<p align="center">
  <img src="assets/brand/banner.png" alt="Wakeline banner" width="600">
</p>

<p align="center">
  Wakeline reads your security logs and keeps them in one SQLite file on your own machine.
</p>

<p align="center">
  <a href="docs/README.md">Documentation</a> ·
  <a href="docs/COMMANDS.md">Commands</a> ·
  <a href="https://github.com/revetment/wakeline/releases">Releases</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

## Install

Prebuilt binaries are on the [Releases page](https://github.com/revetment/wakeline/releases). Each file ships with a matching `.sha256`. Verify the checksum before you run anything:

```bash
curl -fsSL https://github.com/revetment/wakeline/releases/download/v0.1.0-dev/wakeline-0.1.0-dev-linux-x86_64.tar.gz.sha256 -o wakeline.sha256
sha256sum --check wakeline.sha256
```

On macOS use `shasum -a 256 --check`. On Windows compare `certutil -hashfile <file> SHA256` with the value in the `.sha256` file.

**Linux x86_64**

```bash
curl -fsSL https://github.com/revetment/wakeline/releases/download/v0.1.0-dev/wakeline-0.1.0-dev-linux-x86_64.tar.gz | tar -xz && ./wakeline version
```

**macOS Apple silicon**

```bash
curl -fsSL https://github.com/revetment/wakeline/releases/download/v0.1.0-dev/wakeline-0.1.0-dev-macos-aarch64.tar.gz | tar -xz && ./Wakeline.app/Contents/MacOS/wakeline version
```

**Windows x86_64**

```powershell
curl.exe -fsSL https://github.com/revetment/wakeline/releases/download/v0.1.0-dev/wakeline-0.1.0-dev-windows-x86_64.exe -o wakeline.exe; .\wakeline.exe version
```

## Build from source

You need Rust 1.89 or newer and a C compiler for the bundled SQLite.

On Debian or Ubuntu:

```bash
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev
git clone https://github.com/revetment/wakeline.git
cd wakeline
cargo build --release --package wakeline-cli --bin wakeline
```

On macOS, run `xcode-select --install` first. On Windows you need the Visual Studio Build Tools with MSVC.

If your machine has no X11 or Wayland headers, build without the desktop window:

```bash
cargo build --release --package wakeline-cli --no-default-features --bin wakeline
```

## Quick start

```bash
./target/release/wakeline demo load
./target/release/wakeline search "severity:high OR severity:critical" --limit 20
```

Your data goes into `wakeline.db`, in a `wakeline` folder inside your system's local data directory. Use `--db PATH` or `WAKELINE_DB` to put it somewhere else.

## Three ways to use it

They all work on the same database.

| Interface | Start it with | Good for |
|---|---|---|
| Desktop app | `wakeline gui`, or just `wakeline` | Everyday work on Windows, macOS or Linux |
| Terminal UI | `wakeline tui` | Working over SSH or without a desktop |
| Command line | `wakeline <command>` | Scripts, with `table`, `json` or `csv` output |

Every command is listed in [docs/COMMANDS.md](docs/COMMANDS.md). The rest of the documentation starts at the [docs index](docs/README.md).

## Contributing and license

Want to help? Read [CONTRIBUTING.md](CONTRIBUTING.md).

Copyright (C) 2026 Revetment. Wakeline is under the [GNU General Public License v3.0](LICENSE). Licenses for the bundled crates and the Inter and JetBrains Mono fonts are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

