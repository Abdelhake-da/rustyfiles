# Linux port notes

This branch adds a working Linux build of rustyfiles (and DirectLook) on top of the
shared Rust code, plus `.deb` and AppImage packaging.

## What changed

- **Platform wiring:** on Linux, `rf-app` depends on `rf-linux` under the name `rf_win`
  (`crates/rf-app/Cargo.toml`), so all `rf_win::` calls in the shared code resolve to
  `rf-linux`.
- **Linux shims for Windows-only crates:** `crates/rf-linux-shims/` contains small
  stand-ins for the crates `rf-app` names directly:
  - `windows` — the handful of Win32 types/functions the shared code references
  - `gpui_windows` — `KEEP_ACTIVE_LOOK`, `SMOOTH_SCROLL`, `dnd_hint`, the hybrid renderer
    status stubs
  - `rf_elevate` — administrator helper API (unavailable; feature stays off)
  - `windows_registry` — registry reads fail cleanly
- **rf-linux API parity:** the remaining `rf-win` API used by `rf-app` (dock, desktop,
  sysstatus, toasts, tray host, snip, switcher, input language, weather, glass, shell host,
  jump lists, startup, etc.) is stubbed in `crates/rf-linux/src/stubs/`, split into one file
  per top-level module. Signatures and data types mirror `rf-win`; Windows operations are
  no-ops or return defaults, and pure helpers (geometry/sorting/etc.) are implemented.
- **rustdecoder video stubs:** `crates/rustdecoder/src/linux.rs` provides the decoder,
  window and present types on Linux; opening a video fails cleanly and the shared code
  falls back to the routes that work there.
- **Cross-platform guards in rf-app:**
  - `proc_ext.rs` supplies `creation_flags`/`raw_arg` on `Command` (real on Windows,
    no-op/plain arg elsewhere).
  - `std::os::windows`-only imports are gated, with Unix fallbacks for wide strings,
    directory reparse checks, file locks and the Seer IPC helper.
  - `installer.rs` gates Velopack's Windows-only fast callbacks.
  - `state_api.rs` writes to stdout on non-Windows instead of attaching to a console.
  - `seer.rs`, `video_thumb.rs`, `program_launch.rs`, `bench.rs` gained platform-neutral
    helpers for UTF-16 paths/arguments.

## Build

Prerequisites (Ubuntu/Mint package names):

```
build-essential pkg-config libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
```

A Vulkan-capable graphics driver (or Mesa's software Vulkan `lavapipe`) is needed at
runtime for rendering.

```bash
cargo build --release -p rf-app
```

This produces `target/release/rustyfiles` and `target/release/directlook`.

## Packaging

### Debian package

```bash
packaging/linux/build-deb.sh
```

Output: `target/linux-deb/rustyfiles_1.3.0~beta.1_amd64.deb`

Install with:

```bash
sudo dpkg -i target/linux-deb/rustyfiles_1.3.0~beta.1_amd64.deb
```

Runtime dependencies declared in the package: `libc6`, `libgcc-s1`, `libxcb1`, `libxau6`,
`libxdmcp6`, `libxcb-xkb1`, `libxkbcommon0`, `libxkbcommon-x11-0`, `libbsd0`, `libmd0`.

The package installs `/usr/bin/rustyfiles`, `/usr/bin/directlook`, the desktop entry,
hicolor icons and the copyright file.

### AppImage

```bash
packaging/linux/build-appimage.sh
```

Output: `target/linux-appimage/rustyfiles-1.3.0-beta.1-x86_64.AppImage`

- Downloads `appimagetool` and the type-2 runtime once into
  `${APPIMAGE_TOOLS_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/rustyfiles-appimage}`.
  Set `https_proxy` if the machine reaches GitHub through a proxy (`socks5h://` works).
- Builds an AppDir with both binaries, `AppRun`, the desktop entry, icons and copyright,
  then embeds the runtime with `--no-appstream`.
- `AppRun` adds the bundled `usr/bin` to `PATH` and execs `rustyfiles "$@"`.

Copy the resulting `.AppImage` anywhere and run it (`chmod +x` is already set); on systems
without FUSE use `APPIMAGE_EXTRACT_AND_RUN=1 ./rustyfiles-1.3.0-beta.1-x86_64.AppImage`.

### Fedora RPM

```bash
packaging/linux/build-rpm.sh
```

Output: `target/linux-rpm/rpmbuild/RPMS/x86_64/rustyfiles-1.3.0~beta.1-1.<dist>.x86_64.rpm`

- Needs `rpmbuild` (package `rpm-build` on Fedora/RHEL).
- RPM's automatic dependency generator records the shared-library requirements
  (glibc, libgcc, libxcb, libxkbcommon, libxkbcommon-x11) from the binaries.
- Install with `sudo dnf install ./target/linux-rpm/rpmbuild/RPMS/x86_64/rustyfiles-*.rpm`.

The Fedora 41 container used for testing was created with podman:

```bash
podman run -dit --name fedora-rustyfiles --network=host \
  registry.fedoraproject.org/fedora:41 sleep infinity
podman exec fedora-rustyfiles dnf install -y rpm-build
```

## Known limitations

Linux support is a port of the shared code with the Windows-only integrations stubbed:

- Explorer shell integration (context menus, property sheets, jump lists, "Open with",
  default file manager registration) is inactive.
- The Windows dock/taskbar integration, tray host, Windows key hooks and window-move
  helpers are no-ops.
- Administrator helper (`rf_elevate`), MFT disk scanning, NTFS/USN indexing, Windows
  search/Everything integration, and Velopack updates are unavailable.
- GPU video decoding through `rustdecoder` is stubbed; DirectLook's other preview routes
  work as before.
- Registry-backed features (WSL discovery, packaged-app lists, proxy detection) find
  nothing.

## Verification done

- `cargo check -p rf-app` passes.
- Release build succeeds (`cargo build --release -p rf-app`).
- `.deb` installs cleanly (`dpkg -l rustyfiles` → `ii  rustyfiles 1.3.0~beta.1 amd64`).
- Smoke test on `DISPLAY=:1` with an isolated `RUSTYFILES_CONFIG_DIR` and
  `RUSTYFILES_MULTI_INSTANCE=1`: creates its X11 window, selects a Vulkan adapter and
  stays alive.
- AppImage reports its type-2 runtime version and runs the same smoke test until the
  10-second timeout.
- RPM built with `rpmbuild` in a Fedora 41 podman container and installed with `dnf install`;
  `rpm -q`/`rpm -V` clean, all shared libraries resolve, and `rustyfiles --state` runs the
  CLI path and prints the expected JSON error when no instance is running.
