//! The factory presets, built into the plug-in and shown in its own
//! selector. They live in `factory/` (not `presets/`), so the installer
//! does not also copy them into the host's preset browser. Files and list
//! come from `tools/gen_presets.py`.

use crate::dsp::engine::Controls;
use crate::params::{BlocoParams, key_id};
use truce::prelude::*;

pub struct Preset {
    pub name: String,
    pub category: String,
    pub comment: String,
    /// (parameter field name, plain value).
    pub values: Vec<(String, f64)>,
}

include!("preset_files.rs");

fn parse(text: &str) -> Preset {
    let mut p = Preset { name: String::new(), category: String::new(), comment: String::new(), values: Vec::new() };
    let mut in_params = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_params = line == "[params]";
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if in_params {
            if let Ok(x) = v.parse::<f64>() {
                p.values.push((k.to_string(), x));
            }
        } else {
            let s = v.trim_matches('"').to_string();
            match k {
                "name" => p.name = s,
                "category" => p.category = s,
                "comment" => p.comment = s,
                _ => {}
            }
        }
    }
    p
}

/// All factory presets, grouped by category in menu order.
pub fn library() -> &'static [Preset] {
    static LIB: std::sync::OnceLock<Vec<Preset>> = std::sync::OnceLock::new();
    LIB.get_or_init(|| FILES.iter().map(|t| parse(t)).collect())
}

/// What the engine gets when the preset is loaded into a fresh plug-in.
pub fn controls(p: &Preset) -> Controls {
    let params = BlocoParams::new();
    for (k, v) in &p.values {
        if let Some(id) = key_id(k) {
            params.set_plain(id.into(), *v);
        }
    }
    params.controls()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_in_factory_is_built_in() {
        let mut on_disk = 0;
        for cat in std::fs::read_dir("factory").unwrap() {
            on_disk += std::fs::read_dir(cat.unwrap().path()).unwrap().filter(|f| f.as_ref().unwrap().path().extension().is_some_and(|e| e == "preset")).count();
        }
        assert_eq!(library().len(), on_disk, "run tools/gen_presets.py");
    }

    #[test]
    fn every_preset_sets_every_parameter_within_its_range() {
        let params = BlocoParams::new();
        let infos = params.param_infos();
        for p in library() {
            assert!(!p.name.is_empty() && !p.category.is_empty() && !p.comment.is_empty(), "{}", p.name);
            assert_eq!(p.values.len(), infos.len(), "{}", p.name);
            for (k, v) in &p.values {
                let id: u32 = key_id(k).unwrap_or_else(|| panic!("{}: {k}", p.name)).into();
                let info = infos.iter().find(|i| i.id == id).unwrap();
                let back = info.range.denormalize(info.range.normalize(*v));
                assert!((back - v).abs() < 1e-3 * (1.0 + v.abs()), "{}: {k} = {v} is out of range", p.name);
            }
        }
    }

    #[test]
    fn the_first_preset_is_the_plugin_as_it_opens() {
        assert_eq!(controls(&library()[0]), BlocoParams::new().controls());
    }
}
