# Installation

Everything is in one program, `wakeline`. The current version is `0.1.0-dev`, published as a pre-release. You can download a prebuilt binary or build from source.

## Download a prebuilt binary

The [Releases page](https://github.com/revetment/wakeline/releases) has one file for each of these:

| System | File |
|---|---|
| Linux x86_64 | `wakeline-0.1.0-dev-linux-x86_64.tar.gz` |
| macOS on Apple silicon | `wakeline-0.1.0-dev-macos-aarch64.tar.gz` |
| Windows x86_64 | `wakeline-0.1.0-dev-windows-x86_64.exe` |

Intel Macs need to build from source. The macOS and Windows files are not code signed, so your system may warn you.

Each file has a matching `.sha256`. Check it before running anything:

```bash
sha256sum --check wakeline-0.1.0-dev-linux-x86_64.tar.gz.sha256
gh attestation verify wakeline-0.1.0-dev-linux-x86_64.tar.gz --repo revetment/wakeline
```

On macOS use `shasum -a 256 --check`. On Windows compare the output of `certutil -hashfile <file> SHA256` with the value in the `.sha256` file. The second command above is optional and needs the GitHub CLI.

### Linux

```bash
curl -fsSL https://github.com/revetment/wakeline/releases/download/v0.1.0-dev/wakeline-0.1.0-dev-linux-x86_64.tar.gz | tar -xz
./wakeline version
```

To install it for your user:

```bash
install -Dm755 wakeline ~/.local/bin/wakeline
```

Make sure `~/.local/bin` is on your `PATH`. The archive also has a menu entry and icons under `share/`, which you can copy to `~/.local/share/`.

### macOS

```bash
curl -fsSL https://github.com/revetment/wakeline/releases/download/v0.1.0-dev/wakeline-0.1.0-dev-macos-aarch64.tar.gz | tar -xz
xattr -dr com.apple.quarantine Wakeline.app
./Wakeline.app/Contents/MacOS/wakeline version
```

### Windows

Rename the `.exe` to `wakeline.exe`, put it in a folder such as `%LOCALAPPDATA%\wakeline`, and add that folder to your `Path`.

## Build from source

You need Rust 1.89 or newer, installed with `rustup`, and a C compiler for the bundled SQLite.

* Debian or Ubuntu: `sudo apt-get install -y build-essential pkg-config libx11-dev libxkbcommon-dev libwayland-dev`
* Fedora: `sudo dnf install -y gcc make pkgconf-pkg-config libX11-devel libxkbcommon-devel wayland-devel`
* Arch: `sudo pacman -S --needed base-devel pkgconf libx11 libxkbcommon wayland`
* macOS: `xcode-select --install`
* Windows: Visual Studio 2022 Build Tools with "Desktop development with C++"

```bash
git clone https://github.com/revetment/wakeline.git
cd wakeline
cargo build --release --package wakeline-cli --bin wakeline
./target/release/wakeline --db local.db demo load
./target/release/wakeline --db local.db tui
```

To install it for your user:

```bash
cargo install --path src/cli
```

On a server without a display, add `--no-default-features`. You keep the command line and terminal UI and lose the desktop window. In that build, run `wakeline tui` or a command, because bare `wakeline` tries to open the window and fails.

## Where your data goes

By default the database is `wakeline.db` in a `wakeline` folder inside your local application data directory. Use `--db` or `WAKELINE_DB` to put it somewhere else. It is not encrypted.

If something goes wrong, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md).
