use std::{collections::HashMap, fmt::Display, fs::File, io::BufReader, path::Path};

use log::{error, warn};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Source, source::Buffered};

use crate::error::AppError;

type Sound = Decoder<BufReader<File>>;

pub struct Player {
    handle: MixerDeviceSink,
    soundmap: HashMap<String, Buffered<Sound>>,
}

impl Player {
    pub fn new<I, K, P>(sound_paths: I) -> Result<Self, AppError>
    where
        I: IntoIterator<Item = (K, P)>,
        K: Into<String>,
        P: AsRef<Path> + Display,
    {
        let handle = DeviceSinkBuilder::open_default_sink()?;
        let mut soundmap: HashMap<String, Buffered<Sound>> = HashMap::new();
        for (name, path) in sound_paths {
            let Ok(file) = File::open(&path) else {
                warn!("Can not read sound file {path}");
                continue;
            };
            let Ok(decoder) = Decoder::try_from(file) else {
                warn!("Can not load sound file {path}");
                continue;
            };

            soundmap.insert(name.into(), decoder.buffered());
        }
        return Ok(Player {
            handle: handle,
            soundmap: soundmap,
        });
    }

    pub fn play(&self, name: &str, volume: f32) {
        let Some(sound) = self.soundmap.get(name) else {
            error!("Sound {name} does not exist!");
            return;
        };
        self.handle
            .mixer()
            .add(sound.clone().amplify_normalized(volume));
    }
}
