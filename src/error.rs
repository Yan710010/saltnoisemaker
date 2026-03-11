#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("无法连接到socket: {0}")]
    OpenSocket(#[from] std::io::Error),
    #[error("未找到hyprland IPC socket")]
    SocketNotFound,
    #[error("从socket读取数据失败(hyprland是否关闭?)")]
    SocketClose,

    #[error("{0}")]
    OpenSink(#[from] rodio::DeviceSinkError),
}
