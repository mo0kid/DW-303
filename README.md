# DW-303

A circuit-modelled bass line synthesizer and step sequencer, built on RAVET.
Formats: CLAP, AU, VST3, LV2, AAX and standalone.

![DW-303 standalone app](docs/images/dw-303-standalone.png)

Installers for macOS, Windows and Linux are on the
[DW-303 page at djwaudio.co](https://djwaudio.co/#dw-303).

| Platform | Formats | Installer |
|---|---|---|
| macOS 11+ (Apple Silicon, Intel) | VST3, AU, AAX, LV2, CLAP, standalone | signed, notarised `.dmg` |
| Windows 10/11 x64 | VST3, CLAP, standalone | `.exe` (not yet code-signed) |
| Linux x86_64 | VST3, LV2, CLAP, standalone | `.tar.gz` with `install.sh` |

The panel editor needs the Microsoft Edge WebView2 Runtime on Windows, and
GTK 3 with WebKitGTK 4.1 on Linux (X11 or XWayland). Without them the
plug-ins still load and play, with the host's generic controls; Flatpak hosts
(for example Bitwig Studio's Flatpak) cannot see system WebKitGTK and show
generic controls.

## Building from source

DW-303 is a [RAVET](https://github.com/mo0kid/ravet) product: one
`ravet_plugin::PluginExport` description (`crates/dw303-plugin`) from which
RAVET's generic export layer builds the CLAP, VST3, AU, AAX and LV2 plug-ins
and the standalone app. DW-303 has no per-format code of its own. RAVET is a
Cargo Git dependency on the RAVET `v0.2.0` release tag.

You need Rust 1.88 or later, Python 3.11+, CMake 3.25+ and a C++17 compiler,
plus a RAVET checkout at the revision `Cargo.lock` pins (its bundle tool and
C++ adapters build the VST3, AU, AAX and LV2 bundles).

```sh
git clone https://github.com/mo0kid/ravet.git
git clone https://github.com/mo0kid/DW-303.git
cd DW-303
cargo test --workspace
cargo run -p dw303-plugin --features standalone --bin DW-303   # standalone app
```

Format SDKs come from RAVET's SDK settings (`ravet-sdks.toml` or
`RAVET_*_SDK` environment variables; see RAVET's `docs/bundle-plugin.md`).
Then, with the RAVET checkout at the pinned revision:

```sh
python3 scripts/bundle-plugins.py --ravet ../ravet --check
```

builds every format for the platform it runs on, runs RAVET's validators and
stages the bundles under `target/plugins`. `--universal` builds both macOS
architectures; `--cross-windows` cross-builds the Windows set on Linux.
`scripts/bundle-app.py` builds just the macOS `DW-303.app`.

Installers: `installer/build-mac-installer.sh` (signed `.pkg` inside a
`.dmg`), `installer/build-windows-installer.ps1` or
`installer/build-windows-installer.sh` (Inno Setup), and
`installer/build-linux-tarball.sh`. Linux builds need `build-essential cmake
pkg-config libgtk-3-dev libwebkit2gtk-4.1-dev libjson-glib-dev
libasound2-dev` (Debian/Ubuntu names).

Saved sessions and presets from DW-303 0.1.x load in CLAP, VST3 and the
standalone app; AU, AAX and LV2 sessions from 0.1.x do not yet restore fully.
See [docs/plugins.md](docs/plugins.md) for formats, state compatibility,
validation evidence and known limits, [docs/standalone.md](docs/standalone.md),
[docs/editor.md](docs/editor.md) and [docs/sequencer.md](docs/sequencer.md),
and [docs/circuit](docs/circuit) for the circuit models and how they were fitted.

## License

The source code is licensed under the GNU General Public License v3.0 or later.
See [LICENSE](LICENSE).

The DW-303 name, DJW Audio name and logo, and the panel artwork are not covered
by the code license. Forks and redistributed builds must use a different name
and artwork.

TB-303 and Roland are trademarks of Roland Corporation. DW-303 is an independent
project and is not affiliated with or endorsed by Roland.
