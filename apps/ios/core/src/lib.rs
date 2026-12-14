//! iOS 26 / iPadOS 26 输入法与主应用的 Rust 核心桥接层。
//!
//! 直接复用青简官方跨平台核心 crates，并经 C FFI 暴露给 Swift 6（主应用与 Keyboard Extension）。

pub mod appearance;
pub mod assembly;
pub mod cloud;
pub mod error;
pub mod ffi;
pub mod frame;
pub mod handle;
pub mod options;
pub mod session;
pub mod store;
pub mod voice;

pub use assembly::{assemble, assemble_translation, has_glossary};
pub use cloud::{CloudSettings, test_connection};
pub use error::IosError;
pub use frame::{Frame, FrameCandidate, FrameSense, VoiceEvent};
pub use handle::Handle;
pub use options::InputOptions;
pub use session::Session;
pub use voice::{VoiceSettings, test_voice};
