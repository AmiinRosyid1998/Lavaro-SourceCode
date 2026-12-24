<p align="center"><img src="assets/icon.png" width="112" alt="Lavaro icon"></p>

<h1 align="center">Lavaro</h1>

<p align="center"><b>Source code of Lavaro — a lightweight web browser for Windows 10 and 11, written in Rust.</b></p>

<p align="center">
  <a href="#build">Build</a>
  &nbsp;·&nbsp; <a href="#contributing">Contributing</a>
</p>

Lavaro is a free, lightweight web browser for Windows. The whole app — window, tabs, menus, settings, home page — is native Rust, about 1.5 MB. Web pages are rendered by Microsoft's WebView2 (Chromium), which Windows 11 already includes, and the web engine only starts when you open a website.

Lavaro is based on [Madify](https://github.com/madriztra/Madify) by madriztra. It is a separate project and is not affiliated with the original.

## Screenshots

<p align="center"><img src="store/screenshots/home.png" width="860" alt="Lavaro home page with the Crater wallpaper, a clock and search panel, and bookmark shortcuts"></p>

| | |
| --- | --- |
| <img src="store/screenshots/themes.png" alt="Appearance settings in dark mode with theme colors and wallpapers"><br>Themes and wallpapers | <img src="store/screenshots/light.png" alt="Appearance settings in light mode with the Sapphire theme"><br>Light mode |
| <img src="store/screenshots/downloads.png" alt="Downloads page with a file in progress and Pause and Cancel buttons"><br>Downloads | <img src="store/screenshots/dns.png" alt="DNS settings with Cloudflare selected"><br>DNS choices |

## Build

You need [Rust](https://rustup.rs/) with the MSVC toolchain on 64-bit Windows.

```powershell
.\build.ps1 -Test
```

This runs the tests and writes `Lavaro.exe`, `Lavaro-Setup.exe`, and `Lavaro-Portable.zip` to `dist\`. Drop `-Test` to skip the tests. To build just the browser binary:

```powershell
cargo build --release -p lavaro
```

## Project layout

| Path | What it is |
| --- | --- |
| `src/` | The browser: window, tabs, UI drawing, settings, home page, extensions |
| `src/engine.rs` | WebView2 integration (the Chromium web engine) |
| `src/crx.rs`, `src/ext.rs` | Chrome Web Store extensions (CRX3 download and management) |
| `src/translate.rs` | Page translator and quick translate, contributed by [PhamTriHien](https://github.com/PhamTriHien) |
| `src/google.rs`, `src/sync.rs` | Optional Google sign-in (OAuth) and sync |
| `setup/` | The installer and uninstaller (one self-drawn exe) |
| `assets/` | Icon, logo, and `lang.txt` (the five-language string table) |
| `store/` | Microsoft Store packaging |
| `build.ps1` | Builds the browser, the installer, and the portable zip into `dist\` |

Interface strings are keyed in Indonesian in the code and translated in `assets/lang.txt` as `id|en|es|zh|ar`. The tests check that every key is present in all five languages.

## Contributing

Contributions are welcome — bug fixes, features, translations, and documentation.

1. Open an [issue](../../issues) first for anything larger than a small fix, so we can agree on the approach.
2. Fork, create a branch, and make your change. Keep it focused.
3. Run `.\build.ps1 -Test` and make sure the tests pass.
4. Open a pull request describing what changed and why.

Please keep the code style consistent with what is already there. By contributing you agree that your contribution is licensed under the project's MIT license.

## Google sign-in (optional)

Google sign-in needs a `google.json` OAuth client file from Google Cloud. It is read at build time (and at runtime from beside `Lavaro.exe` or the data folder) and is intentionally **git-ignored** — it is never committed. The browser builds and runs fine without it; Google sign-in is simply disabled.

## License

[MIT](LICENSE) © 2026 madriztra.

Lavaro renders pages with Microsoft WebView2, which is made by Microsoft and governed by Microsoft's own terms.
