# Salt Noise Maker

English | [中文](README_cn.md)

Add custom sound effects to Hyprland events (workspace switching, window switching, bell, etc.)

## Build & Run

Run:

```
cargo build --release
```

Then execute:

```
target/release/saltnoisemaker
```

Use the `RUST_LOG=(error|warn|info|debug|trace)` environment variable to control the log level.

## Configuration

Configuration file priority:

* File specified by `$SALTNOISEMAKER_CONFIG_PATH`
* `$XDG_CONFIG_HOME/saltnoisemaker.toml`
* `$HOME/.config/saltnoisemaker.toml`

> *A valid configuration file is required for the program to function properly*  
> ~Well, duh—what would it even play without one?~

```toml
[sounds]
# sound-name = "path-to-audio-file"
break = "break.wav"
salt = "喵喵咕噜咕噜.mp3"

[rules]
# Lists keyed by Hyprland event names
# The first matching rule will be used
[[rules.workspacev2]]
# Sound name
sound = "break"
# Regex matching against event data
args = ["^([1-3])$", ".*"]
# Volume (0.0-1.0)
volume = 0.8

[[rules.workspacev2]]
sound = "salt"
args = [".*", "osu!"]
volume = 1.0

[[rules.workspacev2]]
sound = "break"
args = [".*", ".*"]
volume = 0.2


[[rules.bell]]
sound = "break"
args = [".*"]
volume = 1.0
```

For Hyprland events and their data, see the [Hyprland documentation](https://wiki.hypr.land/IPC/#events-list).

> ~Grateful acknowledgment to ChatGPT for translating this README from Chinese, as my English is still a work in progress~
