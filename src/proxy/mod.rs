//! Proxy engine layer — sing-box process supervision, config generation, stats collection.

pub mod supervisor;
pub mod config_gen;
pub mod stats;

pub use supervisor::SingBoxSupervisor;
pub use config_gen::SingBoxConfigGenerator;
pub use stats::StatsCollector;
