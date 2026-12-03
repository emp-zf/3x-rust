//! Database model definitions mirroring the 3x-ui schema.

pub mod inbound;
pub mod client;
pub mod host;
pub mod setting;
pub mod user;

pub use inbound::Inbound;
pub use client::Client;
pub use host::Host;
pub use setting::Setting;
pub use user::User;
