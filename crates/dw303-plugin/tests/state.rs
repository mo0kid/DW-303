//! Saved state through the exported `ravet_plugin_v1` table, as the VST3,
//! AUv2, AAX and LV2 adapters use it, including state written by DW-303 0.1.1.
//!
//! `fixtures/legacy-state-v2.bin` and `legacy-state-v1.bin` were written by the
//! 0.1.1 CLAP crate's `encode_state` (commit 8ddc0cc) for the values in
//! [`LEGACY_VALUES`] and factory memory with the edits in [`legacy_memory`].
#![allow(unsafe_code)]
use dw303_engine::{link::Memory, params};
use dw303_plugin::{
    __ravet_plugin_export::ravet_plugin_v1, Dw303Plugin, legacy, standalone::LegacyHooks,
};
use ravet_plugin::{PluginExport, native::RavetPluginEntryV1, state};
use std::ffi::c_void;

const LEGACY_V2: &[u8] = include_bytes!("fixtures/legacy-state-v2.bin");
const LEGACY_V1: &[u8] = include_bytes!("fixtures/legacy-state-v1.bin");
/// Declaration order, as in `dw303_engine::params::DESCRIPTORS`.
const LEGACY_VALUES: [f32; params::COUNT] = [
    0.25, 0.8, 0.9, 0.1, 0.33, 0.66, 0.5, 133.5, 1.0, 0.0, 0.0, 0.0,
];

fn legacy_memory() -> Memory {
    let mut memory = dw303_engine::factory_memory();
    memory.bank.patterns[7].steps[2].pitch = 9;
    memory.bank.patterns[7].length = 5;
    memory.bank.patterns[20].steps[0].accent = true;
    memory
}

fn table() -> &'static RavetPluginEntryV1 {
    unsafe { ravet_plugin_v1().as_ref() }.expect("valid product")
}

fn save(instance: *mut c_void) -> Vec<u8> {
    let mut bytes = vec![0u8; 64 * 1024];
    let mut length = 0u32;
    assert_eq!(
        unsafe {
            (table().save_state)(
                instance,
                bytes.as_mut_ptr(),
                bytes.len() as u32,
                &mut length,
            )
        },
        0
    );
    bytes.truncate(length as usize);
    bytes
}

fn load(instance: *mut c_void, bytes: &[u8]) -> i32 {
    unsafe { (table().load_state)(instance, bytes.as_ptr(), bytes.len() as u32) }
}

fn values(instance: *mut c_void) -> Vec<f32> {
    (0..params::COUNT as u32)
        .map(|i| unsafe { (table().get_value)(instance, i) } as f32)
        .collect()
}

fn memory_of(envelope: &[u8]) -> Memory {
    let product = Dw303Plugin::PRODUCT.resolve().unwrap();
    let restored = state::restore(&product, envelope, &state::NoHooks).unwrap();
    assert_eq!(restored.source, state::Source::Current);
    Memory::decode(&restored.extra).unwrap()
}

#[test]
fn fixtures_are_the_legacy_layout() {
    assert_eq!(LEGACY_V2.len(), legacy::STATE_BYTES);
    assert_eq!(LEGACY_V1.len(), legacy::PARAMETER_BYTES);
    assert_eq!(&LEGACY_V2[..8], b"DJWDW303");
    assert_eq!(u32::from_le_bytes(LEGACY_V2[8..12].try_into().unwrap()), 2);
    assert_eq!(u32::from_le_bytes(LEGACY_V1[8..12].try_into().unwrap()), 1);
}

#[test]
fn legacy_v2_state_loads_values_and_patterns_and_saves_as_an_envelope() {
    let instance = (table().create)();
    assert!(!instance.is_null());
    assert_eq!(load(instance, LEGACY_V2), 0);
    assert_eq!(values(instance), LEGACY_VALUES);
    let saved = save(instance);
    assert_eq!(&saved[..8], state::MAGIC.as_slice());
    assert_eq!(memory_of(&saved), legacy_memory());

    // The envelope loads into a fresh instance and saves identically.
    let other = (table().create)();
    assert_eq!(load(other, &saved), 0);
    assert_eq!(values(other), LEGACY_VALUES);
    assert_eq!(save(other), saved);
    unsafe {
        (table().destroy)(instance);
        (table().destroy)(other);
    }
}

#[test]
fn legacy_v1_state_loads_values_with_factory_memory() {
    let instance = (table().create)();
    // Change the memory first, so the load visibly restores the factory bank.
    assert_eq!(load(instance, LEGACY_V2), 0);
    assert_eq!(load(instance, LEGACY_V1), 0);
    assert_eq!(values(instance), LEGACY_VALUES);
    assert_eq!(memory_of(&save(instance)), dw303_engine::factory_memory());
    unsafe { (table().destroy)(instance) };
}

#[test]
fn corrupt_legacy_state_is_rejected_whole() {
    let instance = (table().create)();
    assert_eq!(load(instance, LEGACY_V2), 0);
    let before = save(instance);
    let mut corrupt = vec![
        LEGACY_V2[..LEGACY_V2.len() - 1].to_vec(),
        LEGACY_V2[..legacy::PARAMETER_BYTES + 3].to_vec(),
        Vec::new(),
    ];
    let mut bad_length = LEGACY_V2.to_vec();
    bad_length[legacy::PARAMETER_BYTES] = 0;
    corrupt.push(bad_length);
    let mut bad_tag = LEGACY_V2.to_vec();
    bad_tag[0] = b'X';
    corrupt.push(bad_tag);
    let mut bad_value = LEGACY_V2.to_vec();
    bad_value[20..24].copy_from_slice(&f32::NAN.to_le_bytes());
    corrupt.push(bad_value);
    for bytes in corrupt {
        assert_ne!(load(instance, &bytes), 0);
        assert_eq!(save(instance), before);
    }
    unsafe { (table().destroy)(instance) };
}

#[test]
fn standalone_launch_state_clears_run_and_first_launch_syncs_internally() {
    let product = Dw303Plugin::PRODUCT.resolve().unwrap();
    let run = product.parameter_index(params::RUN).unwrap();
    let sync = product.parameter_index(params::SYNC_MODE).unwrap();

    let mut running = LEGACY_V2.to_vec();
    // RUN is the last record; set it to 1 in the legacy bytes.
    let offset = 16 + 11 * 8 + 4;
    running[offset..offset + 4].copy_from_slice(&1.0f32.to_le_bytes());
    let launched = dw303_plugin::standalone::launch_state(Some(&running)).unwrap();
    let restored = state::restore(&product, &launched, &LegacyHooks).unwrap();
    let mut expected = LEGACY_VALUES.to_vec();
    expected[run] = 0.0;
    assert_eq!(restored.values, expected);
    assert_eq!(Memory::decode(&restored.extra).unwrap(), legacy_memory());

    let first = dw303_plugin::standalone::launch_state(None).unwrap();
    let restored = state::restore(&product, &first, &state::NoHooks).unwrap();
    assert_eq!(restored.values[sync], 0.0);
    assert_eq!(restored.values[run], 0.0);
    assert_eq!(
        Memory::decode(&restored.extra).unwrap(),
        dw303_engine::factory_memory()
    );
}
