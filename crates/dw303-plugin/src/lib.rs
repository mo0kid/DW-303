//! DW-303 as a RAVET product: one [`PluginExport`] description from which
//! RAVET's generic layer builds the CLAP, VST3, AUv2, AAX and LV2 plug-ins and
//! the standalone application.
//!
//! The processor is [`Dw303Engine`]. Pattern and track memory belong to the
//! plug-in instance ([`Dw303Instance`]) and are saved as the state envelope's
//! extra data; the front panel reaches the engine through the instance's
//! [`PanelLink`], which also keeps the panel editor's mode, selection and
//! transport latch across processors (each host reactivation, each Start and
//! Stop of the standalone app). The selection is not saved in the state. State written by DW-303 0.1.x, which predates the RAVET
//! envelope, is imported by [`legacy::import`].
pub mod legacy;
pub mod panel;
pub mod standalone;

use dw303_engine::{
    Dw303Engine,
    link::{Memory, PanelLink},
    params,
};
use ravet_plugin::{
    Category, Editor, EditorSession, IdentityOverrides, Instance, InstanceState, Parameter,
    PluginExport, Product, StateFormat,
    state::{SavedState, StateError},
};
use std::sync::Arc;

/// CLAP plug-in ID and the identity every other format derives from.
pub const PLUGIN_ID: &str = "co.djwaudio.dw303";

/// State envelope tag. DW-303 0.1.x wrote raw records with the same tag as
/// versions 1 and 2 (see [`legacy`]); envelopes start at version 3.
pub const STATE: StateFormat = StateFormat {
    tag: *b"DJWDW303",
    version: 3,
};

/// The editor page, assembled by `build.rs` from `editor/index.html`.
const PAGE: &str = include_str!(concat!(env!("OUT_DIR"), "/editor.html"));

/// The DW-303 parameters. Host IDs are the permanent IDs of
/// `dw303_engine::params`; keys are the LV2 port symbols DW-303 0.1.x used.
/// Knobs are 0 to 1 and show 0 to 10, like the panel legend; switches show
/// the names DW-303 0.1.x gave them.
pub const PARAMETERS: &[Parameter<'static>] = &[
    knob("tuning", "Tuning", 0.5).with_id(params::TUNING.0),
    knob("cut_off_freq", "Cut Off Freq", 0.5).with_id(params::CUTOFF.0),
    knob("resonance", "Resonance", 0.5).with_id(params::RESONANCE.0),
    knob("env_mod", "Env Mod", 0.5).with_id(params::ENV_MOD.0),
    knob("decay", "Decay", 0.5).with_id(params::DECAY.0),
    knob("accent", "Accent", 0.5).with_id(params::ACCENT.0),
    knob("volume", "Volume", 0.7).with_id(params::VOLUME.0),
    Parameter::linear("tempo", "Tempo", 40.0, 300.0, 120.0)
        .with_unit("BPM")
        .with_id(params::TEMPO.0),
    Parameter::stepped("waveform", "Waveform", 0.0, 1.0, 1, 0.0)
        .with_value_names(&["Saw", "Square"])
        .with_id(params::WAVEFORM.0),
    Parameter::stepped("sync", "Sync", 0.0, 2.0, 2, 1.0)
        .with_value_names(&["Internal", "Host", "MIDI clock"])
        .with_id(params::SYNC_MODE.0)
        .not_automatable(),
    Parameter::stepped("quality", "Quality", 0.0, 1.0, 1, 1.0)
        .with_value_names(&["Economy", "Full"])
        .with_id(params::QUALITY.0)
        .not_automatable(),
    // The panel's RUN/STOP and the sequencer change RUN inside the processor,
    // which reports it to the host (`ravet_plugin::set_parameter`).
    Parameter::stepped("run", "Run", 0.0, 1.0, 1, 0.0)
        .with_value_names(&["Stopped", "Running"])
        .with_id(params::RUN.0)
        .processor_editable(),
];

/// A front-panel knob: a 0 to 1 rotation shown as 0 to 10.
const fn knob(key: &'static str, name: &'static str, default: f32) -> Parameter<'static> {
    Parameter::linear(key, name, 0.0, 1.0, default).with_display_range(0.0, 10.0)
}

/// Declared editor size: the 0.1.x panel at 1227 × 589.
pub const EDITOR_SIZE: (u32, u32) = (1227, 589);
/// Smallest editor size, as in DW-303 0.1.x (two thirds of the declared size).
pub const EDITOR_MINIMUM_SIZE: (u32, u32) = (818, 393);

/// Format identities of DW-303 0.1.x, so hosts find the same plug-in.
// Every current field is named; `..NONE` keeps this compiling when RAVET adds
// identity fields.
#[allow(clippy::needless_update)]
const IDENTITIES: IdentityOverrides<'static> = IdentityOverrides {
    clap_id: None,
    // 0.1.x was a single-component VST3 with this class ID; the controller
    // class is new.
    vst3_classes: Some((
        [0x6EBA43A8, 0x0B10434D, 0xBB6916BD, 0xD029E63A],
        [0x147B6773, 0xAA0E46A1, 0x83E4A117, 0xCF26C02C],
    )),
    au_subtype: Some(*b"D303"),
    au_manufacturer: Some(*b"Djwh"),
    aax_manufacturer: Some(u32::from_be_bytes(*b"Djwh")),
    aax_product: Some(u32::from_be_bytes(*b"D303")),
    // The one (stereo output) layout keeps 0.1.x's Native plug-in ID.
    aax_types: Some(&[u32::from_be_bytes(*b"D3n2")]),
    lv2_uri: Some("https://djwaudio.co/plugins/dw-303"),
    // Where 0.1.x saved its state record; `legacy::import` reads it.
    legacy_au_state_key: Some("dw303State"),
    legacy_aax_state_chunk: Some(u32::from_be_bytes(*b"D303")),
    legacy_lv2_state_key: Some("https://djwaudio.co/plugins/dw-303#state"),
    ..IdentityOverrides::NONE
};

/// The DW-303 product exported by [`ravet_plugin::export_plugin!`].
pub struct Dw303Plugin;

impl PluginExport for Dw303Plugin {
    type Processor = Dw303Engine;
    const PRODUCT: Product<'static> = Product::new(
        "DW-303",
        "DJW Audio",
        env!("CARGO_PKG_VERSION"),
        PLUGIN_ID,
        Category::Instrument,
        STATE,
    )
    .with_url("https://djwaudio.co")
    .with_parameters(PARAMETERS)
    .with_identities(IDENTITIES)
    .with_editor(
        Editor::new(PAGE, EDITOR_SIZE.0, EDITOR_SIZE.1)
            .resizable()
            .with_minimum_size(EDITOR_MINIMUM_SIZE.0, EDITOR_MINIMUM_SIZE.1)
            .keeping_aspect_ratio(),
    );

    fn create() -> Dw303Engine {
        Self::create_instance().processor()
    }

    fn create_instance() -> Arc<dyn Instance<Dw303Engine>> {
        Arc::new(Dw303Instance::new())
    }

    fn import_state(bytes: &[u8]) -> Option<SavedState> {
        legacy::import(bytes)
    }
}

/// One plug-in instance: the front-panel exchange and the pattern memory it
/// carries, shared with every processor the format creates.
pub struct Dw303Instance {
    link: Arc<PanelLink>,
}

impl Dw303Instance {
    /// An instance with factory pattern memory.
    pub fn new() -> Self {
        Self {
            link: Arc::new(PanelLink::new()),
        }
    }
    /// The panel exchange shared with processors and editor sessions.
    pub fn link(&self) -> &Arc<PanelLink> {
        &self.link
    }
}

impl Default for Dw303Instance {
    fn default() -> Self {
        Self::new()
    }
}

/// Encode pattern memory as envelope extra data.
pub fn encode_memory(memory: &Memory) -> Result<Vec<u8>, StateError> {
    let mut bytes = vec![0; Memory::ENCODED_SIZE];
    memory
        .encode(&mut bytes)
        .map_err(|_| StateError::Malformed)?;
    Ok(bytes)
}

impl InstanceState for Dw303Instance {
    fn save_extra(&self) -> Result<Vec<u8>, StateError> {
        encode_memory(&self.link.memory())
    }
    fn load_extra(&self, extra: &[u8]) -> Result<(), StateError> {
        let memory = if extra.is_empty() {
            dw303_engine::factory_memory()
        } else if extra.len() == Memory::ENCODED_SIZE {
            Memory::decode(extra).map_err(|_| StateError::Malformed)?
        } else {
            return Err(StateError::Malformed);
        };
        self.link.load_memory(memory);
        Ok(())
    }
    fn editor_session(&self) -> Option<Box<dyn EditorSession>> {
        Some(Box::new(panel::Session::new(self.link.clone())))
    }
}

impl Instance<Dw303Engine> for Dw303Instance {
    fn processor(&self) -> Dw303Engine {
        Dw303Engine::with_link(self.link.clone())
    }
}

ravet_plugin::export_plugin!(Dw303Plugin);
