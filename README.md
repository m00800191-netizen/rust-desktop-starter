# Rust Desktop Starter

A public Rust workspace with a [Tauri v2](https://tauri.app) desktop shell, wired so a
Windows build is proven by CI on every push instead of assumed. Clone it, rename it, and
start adding features.

The window that ships here is small but real: type a name, press **Greet**, and the call
goes from the webview into Rust and back. A theme toggle exercises the same path.

## Stack

| Layer | Choice |
| --- | --- |
| Language | Rust (stable, 2021 edition) |
| Shell | Tauri v2 (WebView2 on Windows) |
| Frontend | Plain HTML/CSS/JS, no bundler |
| CI | GitHub Actions, `windows-latest` |
| Installer | NSIS, x64 and x86 |

## Repository layout

```
.
├── Cargo.toml                  Workspace root
├── crates/
│   └── app-core/               All logic, no Tauri. Unit tested.
│       └── src/
│           ├── lib.rs          Re-exports
│           ├── error.rs        CoreError
│           ├── greeting.rs     One feature end to end (copy this shape)
│           ├── settings.rs     App state and its validation
│           └── service.rs      AppService: the seam the UI calls
├── src-tauri/                  The desktop shell
│   ├── Cargo.toml
│   ├── tauri.conf.json         Window, bundle and identifier
│   ├── capabilities/           Tauri permissions (core:default)
│   └── src/
│       ├── main.rs             Entry point
│       ├── lib.rs              Builder, shared state, command registration
│       └── commands.rs         #[tauri::command] wrappers around app-core
├── ui/                         Frontend served from disk and embedded at build
└── .github/workflows/ci.yml    Format, lint, test, build x64 + x86
```

The split matters: `app-core` has no window, no async runtime and no Tauri types, so its
tests run anywhere in under a second. `src-tauri` only translates.

## Prerequisites

**Windows**

- Rust stable via [rustup](https://rustup.rs): `rustup default stable`
- Visual Studio Build Tools with the **Desktop development with C++** workload
  (the MSVC linker). Rustup prompts for it if it is missing.
- WebView2 runtime. Preinstalled on Windows 10/11; otherwise install the Evergreen
  runtime from Microsoft.
- Node.js 20 or newer, used only to run the Tauri CLI.

**Linux (for `cargo test` on `app-core` only)**

Building the Tauri shell on Linux needs the usual WebKitGTK packages; the core crate
needs nothing beyond Rust.

## Run it

```powershell
npm install          # installs the Tauri CLI (the only npm dependency)
npm run dev          # builds the Rust side and opens the window
```

Without Node you can skip the CLI entirely, because the UI is embedded at compile time:

```powershell
cargo run -p rust-desktop-starter
```

## Test and lint

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
```

## Build a release

```powershell
npm run build         # x64: app exe + NSIS installer
npm run build:x86     # x86 (i686-pc-windows-msvc)
```

Outputs, for the default target:

- `target/release/rust-desktop-starter.exe` — the app
- `target/release/bundle/nsis/Rust Desktop Starter_0.1.0_x64-setup.exe` — the installer

For an explicit target the paths gain the triple, e.g.
`target/x86_64-pc-windows-msvc/release/...`.

The installer is unsigned, so Windows SmartScreen shows "Unknown publisher" until the
build is signed with a real certificate. That is a certificate and build-step change, not
a code change.

## CI

`.github/workflows/ci.yml` runs on every push to `main` and every pull request:

1. **quality** — `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` on
   `windows-latest`.
2. **build** — a matrix over `x86_64-pc-windows-msvc` and `i686-pc-windows-msvc`:
   installs the Tauri CLI, runs `tauri build --bundles nsis`, and uploads both the app
   exe and the installer as artifacts named `rust-desktop-starter-x64` and
   `rust-desktop-starter-x86`.

Cargo output is cached with `Swatinem/rust-cache`. Delete the `concurrency` block if you
want every push to build to completion instead of cancelling older runs.

## Where to add features

1. **Logic** — add a module under `crates/app-core/src/`, expose it from `lib.rs`, and
   put `#[cfg(test)] mod tests` next to the code. Return `CoreError` variants for
   anything the user can get wrong.
2. **State or orchestration** — add a method on `AppService` in
   `crates/app-core/src/service.rs` if the feature touches shared state.
3. **Expose it** — add a `#[tauri::command]` in `src-tauri/src/commands.rs` and register
   it in the `tauri::generate_handler![...]` list in `src-tauri/src/lib.rs`.
4. **UI** — call it from `ui/main.js` with `window.__TAURI__.core.invoke("name", args)`.
5. **Permissions** — if you add a Tauri plugin or a core API that is permission gated,
   list it in `src-tauri/capabilities/default.json`.

Renaming for a real project: change `productName`, `mainBinaryName`, `identifier` and
`version` in `src-tauri/tauri.conf.json`, the package names in both `Cargo.toml` files
and `package.json`, and the `[[bin]]`/lib names if you want them different.

## Not included

- Persistence. `AppSettings` is in memory only; the hook for saving it is a method on
  `AppService` plus `tauri-plugin-store` or a JSON file under the app data directory.
- Auto-update, code signing, MSI bundles, tray icon, single-instance. All are additive
  and documented at <https://tauri.app>.
- A JavaScript framework. If you want React or Vite, add `beforeDevCommand` and
  `beforeBuildCommand` to `tauri.conf.json` and point `frontendDist` at `dist`.

## License

MIT.
