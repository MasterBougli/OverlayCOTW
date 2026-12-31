use cotw_rarity::Filter;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub schema_version: u32,
    pub profile: String,
    pub reserve: Option<u32>,
    pub overlay: cotw_overlay::Settings,
    pub filters: Vec<Filter>,
    pub show_potential_go: bool,
    pub setup_done: bool,
    pub show_target_info: bool,
    pub species: BTreeSet<String>,
    pub only_selected: bool,
    pub hide_gold: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: 1,
            profile: String::new(),
            reserve: None,
            overlay: cotw_overlay::Settings {
                anchor: cotw_overlay::Anchor::TopCenter,
                ..Default::default()
            },
            filters: vec![Filter::GreatOne],
            show_potential_go: false,
            setup_done: false,
            show_target_info: false,
            species: BTreeSet::new(),
            only_selected: false,
            hide_gold: false,
        }
    }
}
impl Config {
    pub fn selected(&self, name: &str) -> bool {
        self.species.contains(name) == self.only_selected
    }
    pub fn allows(&self, name: &str, completed: &BTreeSet<String>) -> bool {
        self.selected(name) && !(self.hide_gold && completed.contains(name))
    }
}
pub fn load(path: &Path) -> Result<Config, String> {
    if !path.exists() {
        return Ok(Config::default());
    }
    let s = std::fs::read(path).map_err(|e| e.to_string())?;
    let c: Config = serde_json::from_slice(&s).map_err(|e| e.to_string())?;
    if c.schema_version != 1 {
        return Err(format!(
            "Configuration version {} non prise en charge ; fichier préservé",
            c.schema_version
        ));
    }
    Ok(c)
}
pub fn save(path: &Path, c: &Config) -> Result<(), String> {
    let p = path.parent().ok_or("Dossier configuration absent")?;
    std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    let raw = serde_json::to_vec_pretty(c).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, raw).map_err(|e| e.to_string())?;
    if path.exists() {
        std::fs::copy(path, path.with_extension("bak")).map_err(|e| e.to_string())?;
    }
    std::fs::rename(tmp, path).map_err(|e| e.to_string())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn previous_config_keeps_custom_position_and_defaults_new_controls() {
        let c: Config = serde_json::from_str(r#"{"schema_version":1,"overlay":{"x":120,"y":85}}"#)
            .expect("legacy configuration");
        assert_eq!(c.overlay.anchor, cotw_overlay::Anchor::Custom);
        assert_eq!((c.overlay.x, c.overlay.y), (120, 85));
        assert!(!c.show_target_info);
        assert!(c.selected("Moose"));
        assert!(!c.hide_gold);
    }
    #[test]
    fn simple_menu_settings_roundtrip() {
        let mut c = Config {
            show_target_info: true,
            only_selected: true,
            species: BTreeSet::from(["Moose".into()]),
            hide_gold: true,
            ..Default::default()
        };
        c.overlay.anchor = cotw_overlay::Anchor::BottomRight;
        let loaded: Config =
            serde_json::from_slice(&serde_json::to_vec(&c).expect("json")).expect("config");
        assert!(loaded.show_target_info);
        assert!(loaded.selected("Moose"));
        assert!(!loaded.selected("Whitetail Deer"));
        assert!(!loaded.allows("Moose", &BTreeSet::from(["Moose".into()])));
        assert!(loaded.allows("Moose", &BTreeSet::new()));
        assert_eq!(loaded.overlay.anchor, c.overlay.anchor);
    }
    #[test]
    fn defaults_only_go() {
        let c: Config = serde_json::from_str("{}").expect("defaults");
        assert_eq!(c.filters, vec![Filter::GreatOne]);
        assert!(!c.show_potential_go);
    }
    #[test]
    fn filters_roundtrip() {
        let c = Config {
            filters: Filter::ALL.to_vec(),
            ..Default::default()
        };
        let r: Config =
            serde_json::from_str(&serde_json::to_string(&c).expect("json")).expect("config");
        assert_eq!(r.filters, c.filters);
    }
}
