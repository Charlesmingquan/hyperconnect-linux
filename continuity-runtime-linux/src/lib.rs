/// Lyra device type advertised by the Linux runtime.
///
/// Type 14 is the macOS-compatible identity used by the Linux port. Xiaomi
/// phones pick the share-sheet icon from this type while reading the visible
/// device label from `TrustedDeviceInfoFrame` `market_name`, so keeping 14
/// displays "我的 Linux" (whereas type 4 shows a generic PC icon but overrides
/// the label with "小米笔记本").
pub const LYRA_DEVICE_TYPE: u64 = 14;

/// Device label advertised in Lyra `TrustedDeviceInfoFrame` (`market_name` / `model_name`).
pub const LYRA_DEVICE_LABEL: &str = "Linux";

pub mod account;
pub mod advertisement;
pub mod clipboard;
pub(crate) mod clipboard_files;
pub(crate) mod wayland_clipboard;
pub mod file_channel;
pub mod file_offer;
pub mod file_protocol;
pub mod file_store;
pub mod file_stream;
pub mod file_transport;
pub mod handshake;
pub mod http;
pub mod mdns;
pub mod message_center;
pub mod networking;
pub mod private;
pub mod scrcpy;
pub mod share_queue;
pub mod share_sender;
pub mod transport;
pub mod wire;
