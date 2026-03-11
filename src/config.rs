use log::{info, trace, warn};
use regex::Regex;
use serde::{Deserialize, Deserializer};
use std::{collections::HashMap, fs::read_to_string, path::PathBuf};

use crate::hypr::Event;

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    pub sounds: HashMap<String, String>,
    pub rules: HashMap<String, Vec<Rule>>,
}

#[derive(Debug, Deserialize, Default)]
pub struct Rule {
    pub sound: String,
    #[serde(alias = "args", deserialize_with = "vec_regex")]
    pub args_regex: Vec<Regex>,
    pub volume: f32,
}

fn vec_regex<'de, D>(d: D) -> Result<Vec<Regex>, D::Error>
where
    D: Deserializer<'de>,
{
    let strs: Vec<String> = Vec::deserialize(d)?;
    let mut regexs: Vec<Regex> = Vec::new();
    for s in strs {
        let Ok(r) = Regex::new(&s) else {
            warn!("Incorrect regex: {s}");
            return Err(serde::de::Error::custom("Not a regex"));
        };
        regexs.push(r);
    }
    Ok(regexs)
}

pub fn load_config() -> Config {
    let config_paths = [
        std::env::var("SALTNOISEMAKER_CONFIG_PATH")
            .map(|s| PathBuf::from(s))
            .ok(),
        dirs::config_dir().map(|p| p.join("saltnoisemaker.toml")),
    ];
    for path in config_paths {
        let Some(path) = path else {
            continue;
        };
        info!("Try loading config at {}", path.display());
        let Ok(doc) = read_to_string(&path) else {
            warn!("Can not read {}", path.display());
            continue;
        };
        let config = match toml::from_str::<Config>(&doc) {
            Ok(config) => config,
            Err(e) => {
                warn!("Could not parse {}: {}", path.display(), e);
                continue;
            }
        };
        info!("Success");
        return config;
    }
    warn!("Did not find any available config file");
    Config::default()
}

impl Config {
    pub fn matching(&self, event: &Event) -> Option<&Rule> {
        if !self.rules.contains_key(&event.event_type) {
            return None;
        }
        let rules = self.rules.get(&event.event_type).unwrap();
        'rule: for rule in rules {
            for (i, arg) in event.args.iter().enumerate() {
                let Some(arg_regex) = rule.args_regex.get(i) else {
                    trace!("不匹配的arg数量");
                    continue 'rule;
                };
                trace!("{} -> {}", arg_regex, arg);
                if !arg_regex.is_match(arg) {
                    trace!("fail");
                    continue 'rule;
                }
            }
            return Some(rule);
        }
        None
    }
}
