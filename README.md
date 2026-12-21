# Madify source

Private source code of [Madify](https://github.com/madriztra/Madify).

## Build

Needs Rust (MSVC) on 64-bit Windows.

```powershell
.\build.ps1 -Test
```

This runs the tests and writes `Madify.exe` and `Madify-Setup.exe` to `dist\`.

## Release

1. Raise `version` in `Cargo.toml` and `setup/Cargo.toml`, then build.
2. Publish `dist\Madify-Setup.exe` as a release named `v<version>` in the public repository. Installed copies will offer the update.

`google.json` (optional Google sign-in client) is read at build time and must never be committed.
