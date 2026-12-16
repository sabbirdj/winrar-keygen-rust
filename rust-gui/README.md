# WinRAR Keygen GUI (Rust)

A lightweight Rust port of the Windows GUI (`gui` branch, WPF/.NET version) of
**[bitcookies/winrar-keygen](https://github.com/bitcookies/winrar-keygen)**. All credit for the
original algorithm research and C++/WPF implementations belongs to the original authors.
It produces a single self-contained executable of about **4.7 MB** instead of the ~69 MB
self-contained .NET WPF build (or ~6 MB + .NET 10 Desktop Runtime).

The key generation algorithm was ported to pure Rust (SHA-1, CRC32, GF((2^15)^17),
elliptic curve arithmetic and the SM2-style compressed key/signature layout), so there is
no GMP/MPIR or .NET runtime dependency.

## Features

- Username and License Name inputs with `UTF-8`, `ASCII` and `ANSI` (system code page) encoding modes.
- Automatic `utf8:` prefix for non-ASCII UTF-8 names, with inline ASCII/ANSI warnings.
- Activate WinRAR: writes `%APPDATA%\WinRAR\rarreg.key` and optionally backs up the previous key
  to `rarreg.key.<yyyyMMdd_HHmmss>.bak`.
- Custom output path with a native Browse dialog (relative paths resolve against your Documents folder).
- Result screen with the generated key, Copy button and a small confetti animation.
- Settings page with persistence (`winrar-keygen-settings.json` next to the executable):
  - Remember Settings (disabling it resets the UI to System theme/language and stops persistence)
  - Appearance: System / Light / Dark theme
  - Language: System / English / 简体中文 / 繁體中文
  - Autofill License Name, Back Up Existing Key, Check for Updates
- Best-effort GitHub release update check via WinHTTP; click the version number to re-check or open the releases page.

## Build

Requires Windows 10/11 and a Rust toolchain (tested with rustc 1.100.1, `x86_64-pc-windows-gnu`).

```bash
cd rust-gui
cargo test
cargo build --release
```

The binary is `target/release/winrar-keygen-gui.exe`.

A prebuilt copy is kept at `bin/winrar-keygen-gui.exe`, outside the Cargo build cache
(`target/` can be deleted or regenerated freely with `cargo build --release`).

## GitHub Actions build & release

Push the repository root (the folder containing `.github/` and `rust-gui/`) to GitHub and the
`Build and Release` workflow runs automatically on every branch/tag push (and can be started
manually from the Actions tab):

- runs `cargo test --locked` and `cargo build --release --locked` on `windows-latest`
- uploads the exe and a zip as a workflow artifact
- creates or updates a GitHub Release with `winrar-keygen-gui.exe` and
  `winrar-keygen-gui-windows-x64.zip`

Release tag selection:

- pushing a tag like `v4.4.0` releases under that tag
- pushing a branch uses `v<version>` from `rust-gui/Cargo.toml` (currently `v4.3.1`); if that
  release already exists, its assets are replaced, so repeated pushes keep the release up to date
- bump the version in `rust-gui/Cargo.toml` to publish a new release tag from a branch push

The workflow needs the `contents: write` permission for `GITHUB_TOKEN`, which it requests via
the top-level `permissions:` block.

### Why `vendor/windows-link` exists

`eframe` pulls in `windows-sys 0.61`, whose generated bindings use `#[link(kind = "raw-dylib")]`.
Rust's GNU toolchain normally turns those into import libraries with `dlltool.exe`, but the
`rust-mingw` component ships `dlltool.exe`/`ld.exe` without `as.exe`, so `dlltool` fails with
`CreateProcess`. The vendored `windows-link` proc-macro patches every import to link against the
`windows.0.52.0` combined import library that is already provided transitively by winit's
`windows-targets 0.52` dependency. This avoids any external MinGW/binutils requirement.

## Layout

```
rust-gui/
  src/
    core/       Pure-Rust keygen core: sha1, gf (GF(2^15)^17), ec, config, keygen
    platform.rs Win32 helpers: CSPRNG, ANSI encoding, locale, Documents, WinHTTP, shell open
    settings.rs JSON settings persistence
    text.rs     English / Simplified Chinese / Hong Kong Chinese strings
    theme.rs    Light/dark palette matching the WPF ThemePresets
    app.rs      egui UI (front panel, settings, result, footer, confetti)
    main.rs     eframe entry point and window icon
  assets/icon.png
  vendor/windows-link/  Linkage shim described above
  tests run with `cargo test` (fixtures and signature verification are embedded in core tests)
```

## Notes

- The GUI uses the native Windows title bar instead of WPF Fluent window chrome.
- Panel transitions are direct switches rather than the WPF half-flip animation; the confetti
  effect on successful generation is preserved.
- Chinese glyphs are rendered with a system CJK font loaded from `C:\Windows\Fonts`
  (`msyh.ttc` first, with fallbacks).
