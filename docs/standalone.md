# DW-303 standalone

The standalone app is the DW-303 product run by RAVET's generic standalone
runner (`ravet_plugin::standalone::run`): the same engine, panel page, state
envelope and pattern memory as the plug-ins, in a `StandaloneWindow` with
RAVET's standard Audio/MIDI title-bar popup. It is the `DW-303` binary of
`crates/dw303-plugin`, built with the `standalone` feature.

## Launch and play

```sh
cargo run -p dw303-plugin --features standalone --bin DW-303
```

Open **Audio/MIDI** in the title bar, choose an output device, output channel
pair(s), sample rate, buffer size and optional MIDI inputs and outputs, then
press **Start**. Devices open only on Start. With **SYNC = Internal** (the
first-launch default), **RUN/STOP** plays the factory demo pattern at
**TEMPO**. With RUN stopped, MIDI notes play the monophonic voice. Choose
**SYNC = MIDI clock** for MIDI Start/Continue/Stop and Timing Clock. The app
supplies no host transport, so SYNC = Host does not run the sequencer.

On macOS, `python3 scripts/bundle-app.py` builds an ad hoc signed
`DW-303.app` (bundle identifier `co.djwaudio.dw303.app`) under
`<cargo target>/standalone/<profile>/`; `scripts/bundle-plugins.py` stages it
with the plug-ins. On Windows and Linux the app is the single `DW-303`
executable.

`DW-303 --check` opens the window hidden, without devices or saved state, and
waits until the page has the product's twelve parameters, the Tempo value and
the first panel update; it prints `PASS …` or fails after 15 seconds.

## State

The runner loads the state at launch and saves it when the window closes, in
the file DW-303 0.1.x used:

- macOS: `~/Library/Application Support/DW-303/state.bin`
- Windows: `%APPDATA%\DW-303\state.bin`
- elsewhere: `$XDG_CONFIG_HOME/dw-303/state.bin` (default `~/.config`)

Before the runner starts, `dw303_plugin::standalone::prepare_state` rewrites
that file atomically: RUN is cleared so playback never starts by itself, and a
first launch (no file) gets SYNC = Internal and factory memory. A file written
by DW-303 0.1.x is imported (parameters and pattern memory, see
[plugins.md](plugins.md#saved-state-and-dw-303-01x-sessions)) and saved back
as a RAVET envelope, which 0.1.x cannot read. A file that does not load is left
alone at launch; the runner reports it on stderr, starts with defaults and
replaces the file when the window closes. Abrupt termination skips the save.

## Engine and devices

Each Start creates a fresh engine from the plug-in instance and prepares it for
the device, so voice and sequencer position reset while parameters, pattern
memory and the panel editor's mode, selection and RUN latch (held by the
instance's `PanelLink`) survive. Stop drops the engine with the stream. While
no stream runs, RAVET's runner keeps an idle engine and gives it a zero-frame
block after every window event (RAVET decision 0314): panel edges apply,
pattern memory changes and the lamps follow, but no time passes, so the
sequencer does not play. The callback runs the engine inside the same policies and denormal
guard as the plug-ins. MIDI input is placed at sample offsets one block late;
generated MIDI goes to the selected MIDI outputs (DW-303 generates none).

## Limits

- Pressing RUN/STOP while stopped latches RUN (lamp on, RUN = 1); playback
  starts at the next Start. Panel previews are not heard while audio is
  stopped.
- The window keeps the panel's aspect ratio from 818 × 393 up to four times
  the declared size (RAVET decision 0313).
- Editing while stopped has been checked only through RAVET's runner tests and
  DW-303's engine tests, not by operating the app.
- Evidence (11 December 2026, macOS arm64): `DW-303 --check` passes, and the
  debug `DW-303.app` launched with a 0.1.1 `state.bin`, quit through
  AppleScript with exit status 0 and saved the imported state as an envelope.
  No audio or MIDI device was opened. Windows and Linux builds of the app have
  not been run.
