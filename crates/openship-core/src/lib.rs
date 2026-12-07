//! OpenShip 的共用核心：CLI 與 Windows 安裝精靈都用這個 crate。

pub mod config;
pub mod pairing;
pub mod signing;
pub mod site;
pub mod source;
pub mod usbmuxd;
pub mod version;

pub use config::{Config, Platform};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("設定檔錯誤：{0}")]
    Config(String),
    #[error("版本號錯誤：{0}")]
    Version(String),
    #[error("source 錯誤：{0}")]
    Source(String),
    #[error("配對檔錯誤：{0}")]
    Pairing(String),
    #[error("裝置連線錯誤：{0}")]
    Device(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}
