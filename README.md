<p align="center">
  <img src="rust-gui/assets/icon.png" width="96" alt="WinRAR Keygen icon">
</p>

<h1 align="center">WinRAR Keygen GUI (Rust)</h1>

<p align="center">
  A lightweight, self-contained Rust desktop GUI for generating WinRAR <code>rarreg.key</code> files.
</p>

<p align="center">
  Rust port of <a href="https://github.com/bitcookies/winrar-keygen">bitcookies/winrar-keygen</a>
</p>

## Download

Get the latest Windows x64 build from the [Releases](https://github.com/sabbirdj/winrar-keygen-rust/releases/latest) page:

- `winrar-keygen-gui.exe` - single portable executable (~4.7 MB), no .NET runtime required
- `winrar-keygen-gui-windows-x64.zip` - the same executable packaged as a zip

Releases are compiled and published automatically by GitHub Actions on every branch/tag push
(see [`.github/workflows/build-release.yml`](.github/workflows/build-release.yml)).

## Features

- **Pure Rust core** - SHA-1, CRC32, GF((2^15)^17) arithmetic, elliptic-curve signing and the
  SM2-style compressed public key format are implemented in Rust with no GMP/.NET dependency.
- **Small and portable** - a single ~4.7 MB executable built with egui/glow, compared with the
  ~69 MB self-contained .NET WPF build.
- **Encoding modes** - UTF-8 (automatic `utf8:` prefix for non-ASCII names), ASCII and ANSI
  (system code page), with warnings for non-ASCII characters.
- **Activate WinRAR** - writes directly to `%APPDATA%\WinRAR\rarreg.key`, backing up an
  existing key to `rarreg.key.<yyyyMMdd_HHmmss>.bak` before overwriting.
- **Custom output** - save to any path; relative paths resolve against your Documents folder.
- **Result screen** - shows the generated key with one-click Copy and a small confetti effect.
- **Settings** - persisted in `winrar-keygen-settings.json` next to the executable:
  - Remember Settings (System theme/language and no persistence when disabled)
  - Appearance: System / Light / Dark
  - Language: System / English / 简体中文 / 繁體中文
  - Autofill License Name, Back Up Existing Key, Check for Updates
- **Update check** - best-effort GitHub release check via WinHTTP; click the version number to
  re-check or open the releases page.

## Usage

1. Run `winrar-keygen-gui.exe`.
2. Enter a **Username** and **License Name** (defaults to `Single PC usage license`).
3. Choose the encoding if needed.
4. Click **Generate Key**.
   - With **Activate WinRAR** enabled, the key is written to `%APPDATA%\WinRAR\rarreg.key`.
   - Disable it to write to the Output path instead (click **Browse** to pick a file).
5. Use **Copy** on the result screen if you want the key text on the clipboard.

## Build from source

Requires Windows 10/11 and a recent stable Rust toolchain.

```powershell
git clone https://github.com/sabbirdj/winrar-keygen-rust.git
cd winrar-keygen-rust/rust-gui
cargo test
cargo build --release
```

The executable is produced at `rust-gui/target/release/winrar-keygen-gui.exe`.
A prebuilt copy is also kept in `rust-gui/bin/winrar-keygen-gui.exe`.

## Repository layout

```
.github/workflows/build-release.yml   CI: tests, release build, artifact upload, GitHub Release
rust-gui/                             Rust crate (Cargo.toml, Cargo.lock, src/, vendor/, assets/)
README.md                             This page
```

More implementation notes are in [`rust-gui/README.md`](rust-gui/README.md).

## Credits

This project is a Rust port of **[bitcookies/winrar-keygen](https://github.com/bitcookies/winrar-keygen)**
by bitcookies and contributors.

- Original algorithm research and write-up: [`README.HOW_DOES_IT_WORK.md`](https://github.com/bitcookies/winrar-keygen/blob/master/README.HOW_DOES_IT_WORK.md)
- Original C++ CLI implementation and .NET/WPF GUI implementation
- Application icon from the original repository

All credit for the key generation algorithm and original implementation belongs to the original
authors. This repository is an independent Rust port and is not affiliated with or endorsed by
the original project.

## License

MIT License. See the original project's [LICENSE](https://github.com/bitcookies/winrar-keygen/blob/master/LICENSE).
