# DW-303 panel editor

The panel is the product editor of `crates/dw303-plugin`
(`ravet_plugin::Editor`), so every format and the standalone app show the same
page through RAVET's web view: Cocoa/WebKit on macOS, WebView2 on Windows and
GTK/WebKitGTK on Linux (see [plugins.md](plugins.md)). `build.rs` inlines
RAVET's web controls and theme (`ravet_surface::embed_web_controls`) at the
page's `<!-- RAVET_CONTROLS -->` marker, and RAVET injects its editor client,
which exposes `window.ravetPlugin`. Until 0.1.1 the CLAP crate and the native
adapters each hosted the page with their own bridge; that code was removed
when DW-303 moved to RAVET's generic export layer.

The panel uses the original `media/DW-303_UI.svg` geometry, gradients and outlined
lettering, including all 37 original SVG filters (section drop shadows and
button/key bevels). They were restored on 2026-10-12 after the first build had
stripped them. The ten dark knob discs are kept. Each knob control is
transparent, the same size as its disc, and draws only the rotating grip and
pointer inside the disc, so the original bezel ring stays visible. TEMPO is `param-8` (left) and VOLUME is `param-7`
(right). The first build had them swapped. The assembled page, including RAVET controls and
styles, remains below the 1 MiB inline limit. No remote resources load.
The editor opens at 1227×589 logical points. It is resizable from 818×393 (the
0.1.x minimum) up to four times the declared size and keeps the panel's aspect
ratio (`Editor::new(…).resizable().with_minimum_size(818, 393)
.keeping_aspect_ratio()`, RAVET decision 0313). A host that imposes a size off
that ratio still gets it, and the design canvas then letterboxes.

## Parameters and gestures

| ID | Control | Physical values |
|---|---|---|
| 1–6 | Tuning, Cut Off Freq, Resonance, Env Mod, Decay, Accent | 0–1 panel rotation |
| 7 | Volume | 0–1 panel rotation |
| 8 | Tempo | 40–300 BPM, default 120 |
| 9 | Waveform | 0 saw, 1 square |
| 10 | Sync | 0 Internal, 1 Host, 2 MIDI clock |
| 11 | Quality | 0 Economy, 1 Full |
| 12 | Run / Stop | 0 stopped, 1 running |

Hosts show the knobs (IDs 1–7) on the panel's 0–10 scale
(`with_display_range(0.0, 10.0)`; state and automation keep 0–1), and the
switches by name: Saw/Square, Internal/Host/MIDI clock, Economy/Full and
Stopped/Running, as 0.1.x did (`with_value_names`). RUN is
`processor_editable`: when the panel's RUN/STOP or the sequencer's clock
changes it inside the processor, the processor reports the value with
`ravet_plugin::set_parameter` and hosts record it as an edit (RAVET decision
0312).

Parameter metadata and defaults come from the engine schema. Circuit taper
remains in the circuit crates. Knobs use `RavetControls.Knob`, with its `--angle`
scaled from the framework's 270° to 300° visual travel. Vertical drag, Shift fine
drag, double-click default and keyboard navigation are framework interactions.
A capture listener maps Alt to Shift for fine drag; wheel commits use the same
knob transport, with Shift/Alt ten times finer. All knobs have ARIA labels and
framework slider roles; switches/selects and sequencer buttons use native
accessible HTML controls. Assistive-technology behavior has not been audited.

The page's `post` function turns each control message (`edit`, `begin`,
`value`, `end` with a parameter ID) into a `window.ravetPlugin` call by key
(`set`, `begin`, `update`, `end`; the `KEYS` table maps IDs 1–12 to the
product's keys). RAVET's editor protocol validates, clamps and snaps the
values, tracks gestures per parameter and delivers them to the host and the
processor; see RAVET's `docs/plugin-export.md`. Host values come back as
`values` events by key.

## Front-panel wire protocol

Panel messages travel over the editor's product channel
(`ravetPlugin.send`) to the instance's editor session
(`dw303_plugin::panel::Session`), which validates them and queues them on the
`PanelLink` for the audio-thread sequencer editor:

```json
{"type":"panel","action":"button","key":"key-c","edge":"press"}
{"type":"panel","action":"button","key":"key-c","edge":"release"}
{"type":"panel","action":"mode","value":3}
{"type":"panel","action":"pattern-group","value":6}
{"type":"panel","action":"section","value":1}
```

Button objects require exactly four fields; selector objects exactly three.
Unknown keys/edges/actions, missing or extra fields, fractional/negative/out of
range values reject before queueing (RAVET limits editor messages to 64 KiB). MODE accepts
0..3, PATT.GROUP 0..6, section 0..1. MODE labels are Track Write, Track Play,
Pattern Play, Pattern Write; section 0/1 is A/B. PATT.GROUP emits a track detent
whose paired group also selects pattern memory. A full queue is reported as
the panel error without waiting.

Pointer down/up, cancel/lost capture, keyboard Enter/Space down/up, blur and
assistive-technology click activation submit distinct physical edges. RUN/STOP
submits a panel edge. The RUN lamp and button state follow the engine's
published display (`running`); the host's RUN parameter 12 is not updated by
panel or sequencer changes (a RAVET gap, see [plugins.md](plugins.md)). MODE and PATT.GROUP remain local rotary controls,
never CLAP parameter IDs 100/101. The session's panel message (`leds`, `selection`, `running`, `error`, sent
whenever it changes) drives their values and
mode/group/section/pattern/step status text. The supplied artwork's mismatched
hit-target semantic labels and Tempo/Volume bindings are corrected in JS;
layout and CSS are unchanged.

Snapshots include all 21 physical lamps with values 0=off, 1=on, 2=blink.
The page uses a shared 2.5 Hz blink phase. `selection` includes zero-based mode,
editMode, group, track, one-based pattern and step, and section `A`/`B`.
JSON construction and display work remain on the main thread.

See [panel-link.md](panel-link.md) for thread contracts, precise physical lamp
and button mappings, state v2/v1 behavior, test evidence, all VERIFY items and
remaining limitations. The JS wiring probe is
`node crates/dw303-plugin/tests/panel.js` (RAVET's client and widgets stubbed).
`python3 editor/verify.py` assembles the page from a RAVET checkout beside this
repository and checks layout, controls and the state handler in hidden WebKit
(passed on macOS on 11 December 2026, outside the sandbox).

Manual host checks remain: panel alignment at 50%, 75% and 125%, drag/Shift/Alt,
wheel, keyboard/defaults, automation gestures, restore while editing, and
close/reopen while playing or holding a panel key. Hardware/manual comparison
is still needed for PATT.GROUP detents and original LED multiplexing; the
existing engine TEMPO range remains VERIFY. No new circuit values are claimed.


## Knob and switch artwork (2026-10-13)

The panel's dark knob discs are replaced by the owner's artwork in `media/`:

| Artwork | Controls |
|---|---|
| `Small_Knob.svg` | Tuning to Accent |
| `Large_Knob.svg` | Tempo and Volume |
| `Rotary_Switch.svg` | Patt. Group and Mode |

Each file is embedded once in the page as an SVG `<symbol>`, with its own filter
IDs. Each control renders `<svg class="face"><use href="#sym-…"/></svg>`,
rotated by the control's `--angle`; the pointer at 12 o'clock is the centre
position. The page holds 43 filters: 37 from the panel plus 6 from the
artwork. The WebKit probe and the CLAP page test both check that count.

The rotary switches are inlined, one copy per switch with unique IDs, rather
than shared symbols. The base circle stays still. The bar and pointer rotate
inside the drop-shadow and inner-shadow filters, so the light direction stays
fixed: the shadow is always cast down and to the right. The filter regions are
widened to cover the whole switch, so the rotated bar is never clipped. Knobs
still rotate as a whole, which is fine for their small, symmetric shadows.

### Panel v2 (2026-10-13)

The page is rebuilt from the owner's updated `media/DW-303_UI.svg`, which adds
scale ticks, the TRACK / PATT. GROUP and MODE legends, and SLOW/FAST and OFF/MAX
labels. It has 47 filters; the page as a whole has 55.

- **LEDs:** all 21 LED IDs are reapplied by position.
- **Holes and sizing:** the dark knob holes are kept. The knobs and switches
  are drawn at their natural size inside them, so a dark ring shows:
  - small knobs: 80×82 in an 82 px hole;
  - large knobs: 109 in a 113.7 px hole;
  - switches: 108 in a 113.7 px hole.
- **Switch detents:** the switches point at the measured angles of the legend
  dots (clockwise from 12 o'clock):
  - Patt. Group 1–7: −105.2, −72.4, −42.3, −12.0, 16.9, 46.3, 75.3;
  - Mode (Track Write, Track Play, Pattern Play, Pattern Write): 45.7, 75.5,
    104.1, 132.8.
- **Buttons:** every button control draws a 2 px dark outline
  (`box-shadow: 0 0 0 2px #231b1c`). The controls align exactly with the
  button shapes in the SVG.

### Knob cap shading

The 'D'-shaped cap segment of each knob is the `#C8C6C6` path starting
`M39.6124 8C` in the small knob and `M54.1758 9C` in the large one. Its fill is
`var(--cap, #C8C6C6)`, which inherits through `<use>`.

Each knob's paint hook sets `--cap` by linear interpolation in sRGB, with
`t = |2·position − 1|`:

| Knob position | Cap colour |
|---|---|
| Centre (5/10) | `#C8C6C6` |
| Either end (0/10, 10/10) | `#8C8C8C` |

TEMPO computes its position over 40–300 BPM. The WebKit probe checks the
centre colour.
