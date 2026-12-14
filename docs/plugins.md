# Plug-in formats and the standalone app

DW-303 is one RAVET product. `crates/dw303-plugin` implements
`ravet_plugin::PluginExport` for the engine (`dw303-engine`) and exports it
with `ravet_plugin::export_plugin!`. RAVET's generic export layer builds every
format from that one description:

- **CLAP** from `ravet-plugin`'s CLAP export, in the product library itself.
- **VST3, AUv2, AAX and LV2** from RAVET's generic C++ adapters over the
  product's C table (`ravet_plugin_v1`), assembled by RAVET's unified bundle
  tool (`scripts/bundle-plugin.py` in a RAVET checkout).
- **Standalone** from `ravet_plugin::standalone` (the `standalone` feature and
  the `DW-303` binary); see [standalone.md](standalone.md).

DW-303 has no per-format code of its own. Until 0.1.1 it had a CLAP crate
(`dw303-clap`), a C ABI crate (`dw303-native`) with hand-written VST3, AU,
AAX and LV2 adapters (`native/`), and its own standalone host
(`dw303-standalone`); those were removed when DW-303 moved to RAVET's
generic layer.

RAVET is a Git dependency on the `v0.2.0` release tag
(`git = "https://github.com/mo0kid/ravet", tag = "v0.2.0"`).

## The product

| | |
|---|---|
| Name, vendor | DW-303, DJW Audio |
| Category | Instrument: stereo output, MIDI 1 note input |
| Parameters | The twelve engine parameters with their permanent IDs 1–12 (table in [editor.md](editor.md)); keys are the 0.1.x LV2 port symbols (`tuning`, `cut_off_freq`, … `run`) |
| State | RAVET state envelope, tag `DJWDW303`, version 3; pattern and track memory as extra data |
| Instance | `Dw303Instance` owns the `PanelLink`; every processor a format creates runs on it |
| Editor | `editor/index.html` with RAVET's web controls inlined by `build.rs`; 1227 × 589, resizable from 818 × 393 with the panel's aspect ratio; panel edges and lamps travel over the editor's product channel |

The identities of DW-303 0.1.x are kept, so hosts find the same plug-in:

| Format | Identity |
|---|---|
| CLAP | `co.djwaudio.dw303` |
| VST3 | processor class `6EBA43A8-0B10434D-BB6916BD-D029E63A` (the 0.1.x single-component class); controller class `147B6773-AA0E46A1-83E4A117-CF26C02C` (new) |
| AUv2 | `aumu` `D303` `Djwh` |
| AAX | manufacturer `Djwh`, product `D303`; the plug-in type ID is derived by RAVET (see limits) |
| LV2 | `https://djwaudio.co/plugins/dw-303` |

## Saved state and DW-303 0.1.x sessions

DW-303 0.1.x stored one byte record in every format: the 112-byte parameter
record (tag `DJWDW303`, version 1 or 2) followed, in version 2, by the memory
length and the pattern/track memory. RAVET's state envelope starts with
`RAVETSTA`, so these records reach `PluginExport::import_state`, which
`dw303_plugin::legacy::import` implements: the parameters are restored by ID
and the memory becomes the envelope's extra data (factory memory for version
1). New saves are RAVET envelopes; DW-303 0.1.x cannot read them.

`crates/dw303-plugin/tests/state.rs` loads records written by the 0.1.1 CLAP
code (`tests/fixtures/legacy-state-v{1,2}.bin`, produced at commit 8ddc0cc
before the move) through the exported C table, as the adapters do, and checks
values, pattern memory, the saved envelope, a second round trip and rejection
of corrupt records.

Where each format keeps that record decides whether a 0.1.x session finds it:

| Format | 0.1.x container | Generic adapter | 0.1.x session |
|---|---|---|---|
| CLAP | state stream | state stream | loads (import) |
| VST3 | component state (and controller state, single component) | component state | loads (import) |
| AUv2 | class-info key `dw303State` | class-info key `RAVET` | **rejected**: the adapter requires its own key |
| AAX | chunk `D303` | chunk `RvSt` | **not loaded**: unknown chunk |
| LV2 | property `<uri>#state` | property `urn:ravet:lv2:state` | parameters load from the control ports; **pattern memory is lost** |

The AU, AAX and LV2 rows are gaps in RAVET's generic adapters (no hook for a
product's earlier state container, and no AAX type ID override); they are
recorded below and block a release that replaces 0.1.x in those formats.

## Build

You need Rust 1.88 or later, Python 3.11+, CMake 3.25+ (the VST 3 SDK's minimum), a C++17 compiler and a
RAVET checkout at the revision `Cargo.lock` pins for `ravet-plugin` (the C++
adapters must match the product table). Format SDKs come from RAVET's SDK
settings: `ravet-sdks.toml` or `RAVET_VST3_SDK`, `RAVET_AUDIO_UNIT_SDK`,
`RAVET_AAX_SDK`, `RAVET_LV2_SDK` and (Windows) `RAVET_WEBVIEW2_SDK`; see RAVET's
`docs/bundle-plugin.md`. Use SDKs from their vendors.

```sh
python3 scripts/bundle-plugins.py --ravet ../ravet --check
```

`scripts/bundle-plugins.py` runs RAVET's tool on `dw303-plugin`
(`--release`, `--validate` with `--check`), then stages the bundles under the
names the installers expect, with `LICENSE.txt` and `THIRD-PARTY.txt`:

| Platform | Default formats | Staged under `target/plugins` |
|---|---|---|
| macOS | CLAP, VST3, AU, AAX, LV2 | `CLAP/DW-303.clap`, `VST3/DW-303.vst3`, `AU/DW-303.component`, `AAX/DW-303.aaxplugin`, `LV2/dw-303.lv2`, `Standalone/DW-303.app` |
| Linux | CLAP, VST3, LV2 | `CLAP/DW-303.clap` (+ `DW-303 notices/`), `VST3/DW-303.vst3`, `LV2/dw-303.lv2`, `Standalone/DW-303` |
| Windows | CLAP, VST3 | `CLAP/DW-303.clap` (+ `DW-303 notices/`), `VST3/DW-303.vst3`, `Standalone/DW-303.exe` |

`--formats` narrows the set, `--universal` builds arm64 and x86_64 slices on
macOS, and `--cross-windows` cross-builds the Windows set with RAVET's
cargo-xwin path into `target/plugins-windows`. Options it does not know (for
example `--aax-sdk`, `--lv2-sdk`, `--clap-validator`) go to RAVET's tool.
macOS bundles are ad hoc signed by RAVET's tool. RAVET links the WebView2
loader statically, so no `WebView2Loader.dll` ships on Windows. AAX is
unsigned: Pro Tools loads only PACE-signed bundles (see the release installer).

The Windows and Linux editors need the WebView2 Runtime, or GTK 3, WebKitGTK
4.1 and JSON-GLib (loaded at run time); without them the plug-ins load with
generic controls.

## Validation evidence (macOS, 13 December 2026)

Offline only: no DAW or host has loaded these builds, and none of the format
support below is claimed beyond these checks. Apple M4 Pro, macOS 27.2.1,
RAVET 1b18b74 (decisions 0312–0314), universal release builds through RAVET's
tool with `--validate`
(`scripts/bundle-plugins.py --check --universal`, with the AAX SDK 2.10, the
LV2 headers and the universal clap-validator passed through):

| Format | Check | Result |
|---|---|---|
| CLAP | clap-validator (RAVET `target/tools`), arm64 and x86_64 | 34 passed, 0 failed, 10 skipped, in each slice |
| VST3 | Steinberg validator (VST 3 SDK 3.8.1), arm64 and x86_64 | 47 passed, 0 failed, in each slice |
| AUv2 | RAVET native component contracts | passed (arm64 and x86_64) |
| AUv2 | `auval -v aumu D303 Djwh`, x86_64 slice under Rosetta 2, exact built component registered privately | AU VALIDATION SUCCEEDED (DJW Audio, 0.1.1) |
| AAX | RAVET synthetic-host check (AAX SDK 2.10), arm64 and x86_64 | passed: 12 parameters, knobs shown `5.00`/`7.00`, switches `Saw`, `Host`, `Full`, `Stopped`; state chunk round trip; no Avid or PACE validator |
| LV2 | RAVET LV2 CTest suite (8 tests, incl. the DW-303 smoke), lilv contracts (55 checks per slice), `lv2_validate` | passed; 0 failures, 0 Turtle errors |
| Standalone | `DW-303 --check` (hidden window) on the staged universal app, arm64 and x86_64 | passed, including a RUN/STOP press and a MODE change while audio is stopped, applied by the idle processor and returned as RUN = 1 and the selection |

The arm64 `auval` step of RAVET's tool uses system registration, and the
installed DW-303 0.1.0 component with the same identity answered instead of
the new build (it reported 0.1.0); the x86_64 run above registers the exact
bundle and is the evidence used.

The checks above confirm that the bundles load, validate and show the new
labels. They do not show a host recording a processor RUN change, a host
applying the editor size limits, or a reactivation keeping the panel
selection; those are covered by RAVET's own adapter tests and DW-303's engine
test (`run_changes_are_reported_and_panel_state_outlives_the_processor`) only.

Not run for this revision: any DAW or plug-in host; Windows and Linux builds
(native or cross-built); the release installers and their signing steps; a
launch of `DW-303.app` with devices, or with a 0.1.1 `state.bin` (last done
on 11 December 2026 with RAVET 053aac6).

Earlier host runs (REAPER on Arch and Windows 11, Wine, Xvfb) were made with
the 0.1.x adapters and do not apply to these builds.

## Limits and regressions against 0.1.x

Fixed with RAVET a408734 (decision 0311): `IDENTITIES` names
the 0.1.x state keys (AU `dw303State`, AAX chunk `D303`, LV2
`https://djwaudio.co/plugins/dw-303#state`) and keeps the AAX type ID `D3n2`.
A state saved by the installed 0.1.0 AU restored every value into a build of
this branch; the AAX and LV2 paths pass RAVET's adapter tests only, and no
DAW session has been reopened. Once saved again, a session uses RAVET's keys
and 0.1.x no longer reads it.

Closed with RAVET 1b18b74 (decisions 0312, 0313 and 0314); offline evidence
only, see the validation table:

- **Engine-driven RUN is reported to hosts.** RUN (ID 12) is
  `processor_editable()`. When the panel's RUN/STOP or the sequencer's clock
  changes it inside the processor, `Dw303Engine` reports it with
  `ravet_plugin::set_parameter`; RAVET writes it to the parameter cache (so
  state and the editor follow) and reports it to CLAP, VST3, AUv2 and AAX
  hosts as an edit gesture, and to LV2 through a `run_out` control output. A
  RUN change the host makes itself is not reported back.
- **Value labels.** Waveform Saw/Square, Sync Internal/Host/MIDI clock,
  Quality Economy/Full and RUN Stopped/Running (the 0.1.x names), and the
  seven knobs shown 0–10 (`with_display_range`), in every format that has text
  callbacks; the switches are lists (CLAP enum, VST3 `kIsList`, AU value
  strings, AAX discrete steps, LV2 `lv2:enumeration`).
- **Editor size**: resizable from the 0.1.x minimum of 818 × 393 up to four
  times 1227 × 589, keeping the panel's aspect ratio. A host that imposes a size
  off that ratio is accepted, and the page letterboxes.
- **Panel editor state outlives processors.** Mode, selection and the RUN
  latch moved from the processor into the instance's `PanelLink` (published
  after every block with one `try_lock`, no allocation), so they survive host
  reactivation and every standalone Start and Stop; the standalone app also
  applies panel edits while audio is stopped. The selection is not saved in
  the state, as in 0.1.x.

Remaining gaps:

- **VST3** gains RAVET's hidden MIDI-controller parameters (2,092 parameters
  reported to the validator), and the controller is now a separate class.
- MIDI clock (SYNC = MIDI clock) reaches the engine as MIDI 1 short messages;
  delivery of system real-time messages has not been checked per format.
- Processor RUN changes are not sample-accurate in a host: CLAP and VST3 place
  them at the block's last frame, AU and AAX report them on the adapter's
  timer (about 33 ms). In LV2 the host's input control keeps its own RUN value,
  and a host that resends it returns RUN to that value.
- AUv3 is not built for DW-303. LV2 hosts can only be asked for the fitted
  editor size; LV2 text stays the plain value for the knobs.

Other limits: f32 processing; the release installers' signing steps
(`installer/`) have not been rerun against these bundles.

## Release installer

```sh
installer/build-mac-installer.sh
```

Builds the universal bundles with `scripts/bundle-plugins.py`, signs them with
`scripts/sign-macos.sh` (PACE `wraptool` for AAX), and produces
`target/installer/DW-303-<version>.pkg` with one choice per format, inside
`DW-303 <version>.dmg`. Signing, notarization and PACE settings come only from
the environment variables listed at the top of the script, or from a signing
environment file outside the repository. `SKIP_SIGN=1` builds an unsigned
local test installer; `SKIP_AAX=1` leaves AAX out.

## Windows installer

From a Developer PowerShell for VS 2022 with Rust (MSVC), CMake, Python 3.11+,
[Inno Setup 6.3+](https://jrsoftware.org/isinfo.php) and the WebView2 SDK in
RAVET's settings:

```powershell
powershell -ExecutionPolicy Bypass -File installer\build-windows-installer.ps1
```

Or cross-built on Linux (cargo-xwin, clang, lld and Wine, as RAVET's
cross-build requires, plus Inno Setup under Wine):

```sh
python3 scripts/bundle-plugins.py --cross-windows --check
installer/build-windows-installer.sh --skip-build
```

| Component | Installed to |
|---|---|
| VST3 | `C:\Program Files\Common Files\VST3\DW-303.vst3` |
| CLAP | `C:\Program Files\Common Files\CLAP\DJW Audio\` (`DW-303.clap`, `DW-303 notices`) |
| Standalone | `C:\Program Files\DJW Audio\DW-303\` with a Start menu shortcut |

The panel editor needs the Microsoft Edge WebView2 Runtime; Setup warns when it
is missing. The installer is unsigned for now.

## Linux tarball

```sh
installer/build-linux-tarball.sh            # --skip-build to reuse target/plugins
```

Release tarballs are built on an Ubuntu 22.04 baseline
(`installer/linux/release.Dockerfile`) so the binaries need only glibc 2.35.
`./install.sh` installs per user (`~/.vst3`, `~/.clap`, `~/.lv2`, the app in
`~/.local/lib/dw-303`), `sudo ./install.sh --system` under `/usr/local`; the
CLAP's `DW-303 notices` folder is installed beside it. Every installed path is
recorded, and the installed `uninstall.sh` removes exactly those.
