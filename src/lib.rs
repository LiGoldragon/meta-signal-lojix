pub mod generated;
pub use generated::signal::*;

mod reserved;
#[doc(hidden)]
pub use reserved::ReservedDeployArchive;

pub const ETHOS: &str = include_str!("../ethos/signal.ethos");
