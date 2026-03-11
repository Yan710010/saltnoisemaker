use log::{info, trace};
use saltnoisemaker::{
    audio::Player,
    config::{self},
    hypr::EventListener,
};

fn main() -> color_eyre::Result<()> {
    env_logger::init();
    let config = config::load_config();
    let mut listener = EventListener::new()?;
    let player = Player::new(&config.sounds)?;
    while let Ok(event) = listener.next() {
        trace!("Event: {}", event.event_type);
        if let Some(rule) = config.matching(&event) {
            info!(
                "A rule matched event {}, play {:.1} {}",
                event.event_type, rule.volume, rule.sound
            );
            player.play(&rule.sound, rule.volume);
        }
    }
    info!("无法从hyprland获取数据，正在退出");
    Ok(())
}
