pub mod turn_based;

#[cfg(feature = "real_time")]
pub mod real_time;

#[cfg(feature = "idle")]
pub mod idle;

#[cfg(feature = "card")]
pub mod card;

pub struct CommandsExt;
