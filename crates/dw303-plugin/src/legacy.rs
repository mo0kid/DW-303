//! State written by DW-303 0.1.x, before the RAVET state envelope.
//!
//! Every 0.1.x format (CLAP state, VST3 component state, the AU class-info
//! `dw303State` entry, the AAX `D303` chunk, the LV2 `#state` property and the
//! standalone `state.bin`) stored the same bytes:
//!
//! | Bytes | Field |
//! |---|---|
//! | 112 | `ravet_foundation::ParameterState` record: tag `DJWDW303`, version, 12 × (ID, value) |
//! | 4 | Memory length, little-endian (version 2 only) |
//! | `Memory::ENCODED_SIZE` | Pattern and track memory (version 2 only) |
//!
//! Version 1 records hold parameters only and restore factory memory.
use crate::encode_memory;
use dw303_engine::{link::Memory, params};
use ravet_foundation::ParameterState;
use ravet_plugin::state::SavedState;

/// Product tag of the 0.1.x records (also the envelope tag).
pub const PRODUCT: [u8; 8] = *b"DJWDW303";
/// Length of the 0.1.x parameter record.
pub const PARAMETER_BYTES: usize = 16 + params::COUNT * 8;
/// Length of a 0.1.x version 2 state.
pub const STATE_BYTES: usize = PARAMETER_BYTES + 4 + Memory::ENCODED_SIZE;

/// Convert a 0.1.x state into envelope contents: the parameters by ID and the
/// pattern memory as extra data. `None` rejects anything else.
pub fn import(bytes: &[u8]) -> Option<SavedState> {
    let schema = params::schema().ok()?;
    let (values, memory) = match bytes.len() {
        PARAMETER_BYTES => (
            *ParameterState::decode(schema, PRODUCT, 1, bytes)
                .ok()?
                .values(),
            dw303_engine::factory_memory(),
        ),
        STATE_BYTES => {
            let length = u32::from_le_bytes(
                bytes[PARAMETER_BYTES..PARAMETER_BYTES + 4]
                    .try_into()
                    .ok()?,
            );
            if length as usize != Memory::ENCODED_SIZE {
                return None;
            }
            (
                *ParameterState::decode(schema, PRODUCT, 2, &bytes[..PARAMETER_BYTES])
                    .ok()?
                    .values(),
                Memory::decode(&bytes[PARAMETER_BYTES + 4..]).ok()?,
            )
        }
        _ => return None,
    };
    Some(SavedState {
        version: crate::STATE.version,
        parameters: params::DESCRIPTORS
            .iter()
            .zip(values)
            .map(|(descriptor, value)| (descriptor.id, value))
            .collect(),
        extra: encode_memory(&memory).ok()?,
    })
}
