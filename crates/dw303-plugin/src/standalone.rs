//! Standalone application state: where it lives and its launch adjustments.
//!
//! The runner loads the state envelope from [`state_path`] at launch and saves
//! it on quit. The path is the one DW-303 0.1.x used, so its saved patterns
//! load (through [`crate::legacy`]) on the first launch after an update.
//! Before the runner starts, [`prepare_state`] applies the application's
//! launch rules: a first launch syncs to the internal clock (a standalone app
//! has no host transport), and RUN is cleared so playback never starts by
//! itself.
use crate::{Dw303Plugin, legacy};
use dw303_engine::params;
use ravet_plugin::{
    PluginExport,
    state::{self, SavedState, StateHooks},
};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};

/// Largest state file read: the envelope with full pattern memory is about 3 KiB.
const MAXIMUM_STATE_FILE: u64 = 1 << 20;

/// The per-user state file: `~/Library/Application Support/DW-303/state.bin`
/// on macOS, `%APPDATA%\DW-303\state.bin` on Windows and
/// `$XDG_CONFIG_HOME/dw-303/state.bin` (or `~/.config`) elsewhere.
pub fn state_path() -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    let directory = if cfg!(target_os = "macos") {
        home()?.join("Library/Application Support/DW-303")
    } else if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?).join("DW-303")
    } else {
        match std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
            Some(config) if config.is_absolute() => config,
            _ => home()?.join(".config"),
        }
        .join("dw-303")
    };
    Some(directory.join("state.bin"))
}

/// Imports DW-303 0.1.x state.
pub struct LegacyHooks;
impl StateHooks for LegacyHooks {
    fn import(&self, bytes: &[u8]) -> Option<SavedState> {
        legacy::import(bytes)
    }
}

/// The launch state for `saved` (the file's bytes, or `None` on a first
/// launch): RUN cleared, and SYNC internal on a first launch.
pub fn launch_state(saved: Option<&[u8]>) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let product = Dw303Plugin::PRODUCT
        .resolve()
        .map_err(|e| format!("{e:?}"))?;
    let index = |id: ravet_foundation::ParameterId| {
        product
            .parameter_index(id)
            .ok_or_else(|| format!("missing parameter {}", id.0))
    };
    let (mut values, extra) = match saved {
        Some(bytes) => {
            let restored = state::restore(&product, bytes, &LegacyHooks)?;
            (restored.values, restored.extra)
        }
        None => {
            let mut values = product.defaults();
            values[index(params::SYNC_MODE)?] = 0.0;
            (
                values,
                crate::encode_memory(&dw303_engine::factory_memory())?,
            )
        }
    };
    values[index(params::RUN)?] = 0.0;
    Ok(state::encode(&product, &values, &extra)?)
}

/// Rewrite the state file at `path` with [`launch_state`], atomically. A file
/// that does not load is left alone for the runner to report.
pub fn prepare_state(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let saved = match std::fs::File::open(path) {
        Ok(file) => {
            let mut bytes = Vec::new();
            file.take(MAXIMUM_STATE_FILE + 1).read_to_end(&mut bytes)?;
            if bytes.len() as u64 > MAXIMUM_STATE_FILE {
                return Err("state file too large".into());
            }
            Some(bytes)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error.into()),
    };
    let bytes = launch_state(saved.as_deref())?;
    let parent = path.parent().ok_or("state path has no directory")?;
    std::fs::create_dir_all(parent)?;
    let temporary = parent.join(format!(".state-{}.tmp", std::process::id()));
    let result = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        std::fs::rename(&temporary, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    Ok(result?)
}
