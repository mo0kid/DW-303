//! The product description against the engine's permanent parameters, the
//! 0.1.x format identities, and the editor page.
use dw303_engine::{link::Display, params};
use dw303_plugin::{Dw303Plugin, PARAMETERS, panel};
use ravet_plugin::{PluginExport, product::Category};
use serde_json::{Value, json};

#[test]
fn parameters_keep_the_engine_ids_ranges_and_defaults() {
    assert_eq!(PARAMETERS.len(), params::COUNT);
    for (parameter, descriptor) in PARAMETERS.iter().zip(params::DESCRIPTORS.iter()) {
        assert_eq!(parameter.id(), descriptor.id, "{}", parameter.key());
        assert_eq!(parameter.name(), descriptor.name);
        assert_eq!(parameter.range(), descriptor.range, "{}", parameter.key());
        assert_eq!(parameter.default(), descriptor.default);
        assert_eq!(parameter.is_automatable(), descriptor.automatable);
        assert_eq!(parameter.unit(), descriptor.unit);
        // Keys are the 0.1.x LV2 port symbols: the lowercased name with
        // every other character replaced by '_'.
        let symbol: String = descriptor
            .name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        assert_eq!(parameter.key(), symbol);
    }
}

#[test]
fn product_resolves_with_the_previous_format_identities() {
    let product = Dw303Plugin::PRODUCT.resolve().expect("valid product");
    assert_eq!(product.product().category(), Category::Instrument);
    let ids = product.identities();
    assert_eq!(ids.clap_id, "co.djwaudio.dw303");
    assert_eq!(
        ids.vst3_processor,
        [0x6EBA43A8, 0x0B10434D, 0xBB6916BD, 0xD029E63A]
    );
    assert_eq!(&ids.au_type, b"aumu");
    assert_eq!(&ids.au_subtype, b"D303");
    assert_eq!(&ids.au_manufacturer, b"Djwh");
    assert_eq!(ids.aax_manufacturer, u32::from_be_bytes(*b"Djwh"));
    assert_eq!(ids.aax_product, u32::from_be_bytes(*b"D303"));
    assert_eq!(ids.lv2_uri, "https://djwaudio.co/plugins/dw-303");
}

#[test]
fn hosts_see_the_panel_names_and_scales() {
    use ravet_plugin::text::{format_value, parse_value};
    let find = |id| PARAMETERS.iter().find(|p| p.id() == id).expect("parameter");
    for (id, names) in [
        (params::WAVEFORM, &["Saw", "Square"][..]),
        (params::SYNC_MODE, &["Internal", "Host", "MIDI clock"]),
        (params::QUALITY, &["Economy", "Full"]),
        (params::RUN, &["Stopped", "Running"]),
    ] {
        let parameter = find(id);
        assert_eq!(parameter.value_names(), names);
        for (value, name) in names.iter().enumerate() {
            assert_eq!(
                format_value(parameter, value as f64).as_deref(),
                Some(*name)
            );
            assert_eq!(parse_value(parameter, name), Some(value as f32));
        }
    }
    for id in [
        params::TUNING,
        params::CUTOFF,
        params::RESONANCE,
        params::ENV_MOD,
        params::DECAY,
        params::ACCENT,
        params::VOLUME,
    ] {
        let knob = find(id);
        assert_eq!(knob.display_range(), Some((0.0, 10.0)));
        assert_eq!(format_value(knob, 0.5).as_deref(), Some("5.00"));
        assert_eq!(parse_value(knob, "7"), Some(0.7));
    }
    assert_eq!(find(params::TEMPO).display_range(), None);
    // Only RUN is changed by the processor itself.
    for parameter in PARAMETERS {
        assert_eq!(
            parameter.is_processor_editable(),
            parameter.id() == params::RUN,
            "{}",
            parameter.key()
        );
    }
}

#[test]
fn editor_keeps_the_panel_ratio_down_to_the_previous_minimum() {
    let editor = Dw303Plugin::PRODUCT.editor().expect("editor");
    assert_eq!((editor.width, editor.height), (1227, 589));
    assert!(editor.resizable && editor.keep_aspect_ratio);
    assert_eq!(editor.minimum(), (818, 393));
    assert_eq!(editor.maximum(), (4 * 1227, 4 * 589));
    assert_eq!(editor.constrain(100, 100), (818, 393));
    // Fitted inside the proposal at the panel's ratio.
    let (width, height) = editor.constrain(2000, 700);
    assert!(width <= 2000 && height <= 700);
    assert!((f64::from(width) / f64::from(height) - 1227.0 / 589.0).abs() < 0.01);
}

fn page() -> &'static str {
    Dw303Plugin::PRODUCT.editor().expect("editor").html
}

#[test]
fn editor_page_is_assembled_and_addresses_every_parameter_by_key() {
    let page = page();
    assert!(page.len() < 1 << 20);
    assert!(!page.contains("<!-- RAVET_CONTROLS -->"));
    assert!(page.contains("RavetControls"));
    // 37 panel filters plus the knob/switch artwork's own shadows.
    assert_eq!(page.matches("<filter").count(), 55);
    for id in 1..=8 {
        assert!(page.contains(&format!("id=\"param-{id}\"")));
    }
    // The page's ID → key table matches the product.
    let line = page
        .lines()
        .find(|line| line.starts_with("const KEYS="))
        .expect("KEYS table");
    for parameter in PARAMETERS {
        assert!(
            line.contains(&format!("{}:'{}'", parameter.id().0, parameter.key())),
            "{}",
            parameter.key()
        );
    }
    // The page must not replace RAVET's editor client entry point.
    assert!(!page.contains("window.ravetUpdate="));
}

#[test]
fn every_artwork_lamp_is_published() {
    let lamps = panel::panel_lamps(Display::default());
    let ids: Vec<_> = page()
        .split("id=\"led-")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect();
    assert_eq!(lamps.len(), ids.len());
    for id in ids {
        assert!(lamps.contains_key(id), "{id}");
    }
}

#[test]
fn panel_messages_are_validated() {
    use dw303_engine::link::{Button, Mode, PanelAction};
    let parse = |text: &str| panel::parse_panel(&serde_json::from_str::<Value>(text).unwrap());
    for text in [
        r#"{"type":"panel","action":"unknown"}"#,
        r#"{"type":"panel","action":"mode","value":17}"#,
        r#"{"type":"panel","action":"pitch","key":[]}"#,
        r#"{"type":"panel","action":"pitch","value":1e100}"#,
        r#"{"type":"panel","action":"mode","extra":0}"#,
        r#"{"type":"panel","action":"button","key":"key-c","edge":"hold"}"#,
        r#"{"type":"panel","action":"pattern-group","value":7}"#,
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
    assert!(panel::parse_panel(&json!([])).is_err());
    assert_eq!(parse(r#"{"type":"other"}"#), Ok(None));
    assert_eq!(
        parse(r#"{"type":"panel","action":"button","key":"key-c","edge":"press"}"#),
        Ok(Some(PanelAction::Press(Button::Pitch(0))))
    );
    assert_eq!(
        parse(r#"{"type":"panel","action":"mode","value":3}"#),
        Ok(Some(PanelAction::Mode(Mode::PatternWrite)))
    );
}

#[test]
fn panel_session_queues_edges_and_reports_changes_once() {
    use ravet_plugin::EditorSession;
    use std::sync::Arc;
    let link = Arc::new(dw303_engine::link::PanelLink::new());
    let mut session = panel::Session::new(link.clone());
    let first = session.update().expect("first poll sends the panel");
    assert_eq!(first["selection"]["mode"], 2);
    assert_eq!(first["running"], false);
    assert!(session.update().is_none());
    assert!(
        session
            .message(&json!({"type":"panel","action":"button","key":"run-stop","edge":"press"}))
            .is_none()
    );
    assert!(link.pop().is_some());
    session.message(&json!({"type":"panel","action":"bogus"}));
    assert_eq!(session.update().unwrap()["error"], "Invalid button fields");
}
