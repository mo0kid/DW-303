//! The DW-303 standalone application, run by RAVET's generic standalone runner.
//!
//! `--check` opens the window hidden, without devices or saved state, until
//! the panel page has received the product's parameters and its first panel
//! update, and a RUN/STOP press and a MODE change made while audio is stopped
//! have reached the processor and come back as RUN and the selection.
// Release builds on Windows are GUI applications without a console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use dw303_plugin::{Dw303Plugin, standalone};
use ravet_plugin::standalone::{RunnerOptions, check_hidden, run};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|argument| argument == "--check") {
        check_hidden::<Dw303Plugin>(
            &[
                "window.ravetPlugin && window.ravetPlugin.info && window.ravetPlugin.info.parameters.length === 12",
                "window.ravetPlugin.value('tempo') === 120",
                "Object.keys(logicalLeds).length > 0 && selection && selection.mode === 2",
                "document.getElementById('status').textContent.startsWith('Pattern Play')",
                // Audio is stopped: the runner's idle processor applies panel
                // edges, and the processor reports RUN to the parameter cache.
                "window.panel({action:'button',key:'run-stop',edge:'press'}) && window.panel({action:'button',key:'run-stop',edge:'release'})",
                "window.ravetPlugin.value('run') === 1",
                "window.panel({action:'mode',value:3})",
                "selection.mode === 3",
            ],
            Duration::from_secs(15),
        )?;
        println!(
            "PASS DW-303 standalone: editor info, parameter values, panel update and editing while stopped (hidden)"
        );
        return Ok(());
    }
    let path = standalone::state_path();
    if let Some(path) = &path
        && let Err(error) = standalone::prepare_state(path)
    {
        eprintln!("DW-303: saved state not adjusted: {error}");
    }
    run::<Dw303Plugin>(RunnerOptions {
        state_path: path,
        ..RunnerOptions::default()
    })
}
