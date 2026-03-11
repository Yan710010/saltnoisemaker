use std::{
    io::{BufRead, BufReader},
    os::unix::net::UnixStream,
    path::PathBuf,
};

use log::debug;

use crate::error::AppError;

#[derive(Debug)]
pub struct Event {
    pub event_type: String,
    pub args: Vec<String>,
}

impl Event {
    pub fn new(raw: &str) -> Self {
        let (event, args_raw) = raw.trim().split_once(">>").unwrap_or((raw, ""));
        Event {
            event_type: event.into(),
            args: args_raw.split(",").map(|s| s.into()).collect(),
        }
    }
}

pub struct EventListener {
    reader: BufReader<UnixStream>,
}

impl EventListener {
    pub fn new() -> Result<Self, AppError> {
        let socket = get_socket_path()?;
        debug!("socket path: {}", socket.display());
        let stream = UnixStream::connect(socket)?;
        let reader = BufReader::new(stream);
        Ok(EventListener { reader: reader })
    }

    pub fn next(&mut self) -> Result<Event, AppError> {
        let mut buf = String::new();
        let res = self.reader.read_line(&mut buf);
        if res.is_err() || res.is_ok_and(|x| x == 0) {
            return Err(AppError::SocketClose);
        }
        Ok(Event::new(&buf))
    }
}

fn get_socket_path() -> Result<PathBuf, AppError> {
    use std::env::var;
    var("XDG_RUNTIME_DIR")
        .map(|s| PathBuf::from(s).join("hypr"))
        .and_then(|p| var("HYPRLAND_INSTANCE_SIGNATURE").map(|s| p.join(s)))
        .map(|p| p.join(".socket2.sock"))
        .map_err(|_| AppError::SocketNotFound)
}
