//! TCP utility types.

pub(crate) mod listener;

// switch-patch: tcp socket submodule — gated out on switch (socket2 dep).
#[cfg(all(not(target_os = "wasi"), not(target_os = "switch")))]
pub(crate) mod socket;

mod split;
pub use split::{ReadHalf, WriteHalf};

mod split_owned;
pub use split_owned::{OwnedReadHalf, OwnedWriteHalf, ReuniteError};

pub(crate) mod stream;
pub(crate) use stream::TcpStream;
