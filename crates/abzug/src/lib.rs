//! Abzug: offloads a memory card to two or more targets with checksums.
//!
//! ```text
//! scan card -> template -> proxies -> copy (one read, N writes, hash) -> verify -> manifests, ASC MHL
//!                                                                    -> project report
//! ```

mod copy;
mod device;
mod error;
mod proxy;
mod report;
mod run;
mod template;
mod verify;

pub use error::AbzugError;
pub use proxy::ProxyPlace;
pub use report::FileState;
pub use run::{run, Config, Progress, SingleTarget, Summary};
pub use template::{Template, DEFAULT as DEFAULT_TEMPLATE};
