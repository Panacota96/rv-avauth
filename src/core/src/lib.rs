//! RV AvAuth core library.
//!
//! The core does all the work and never prints: front-ends (CLI, GUI) call [`run::run`] and
//! render the [`events::Event`] stream it emits.
//!
//! ```text
//! input ──► hash (1–2 algorithms, one read) ──► analyzer ──► duplicates ──► reports
//!                                                  │ media files: worker process (worker.rs)
//!                                                  └► mediascan ──► rv_avauth_media parsers + signals
//!   └──────────────── every step appended to the hash-chained audit log ───────────┘
//! ```

pub mod analyzer;
pub mod audit;
pub mod case;
pub mod casepath;
pub mod env;
pub mod events;
pub mod hash;
pub mod i18n;
pub mod input;
pub mod mediascan;
pub mod outputs;
pub mod report;
pub mod review;
pub mod run;
pub mod time;
pub mod trust;
pub mod update;
pub mod verify;
pub mod worker;

pub use case::CaseRole;
pub use events::Event;
pub use hash::HashAlgo;
pub use run::{RunConfig, RunSummary, run};

pub const TOOL_NAME: &str = "rv-avauth";
/// Product version = version.txt (bumped by release-please). The crate versions in Cargo.toml stay fixed so a
/// release never changes Cargo.lock (CI builds with --locked).
pub const TOOL_VERSION: &str = env!("RV_VERSION");

/// This tool uses the analysis role in a shared case. RV HashInv owns evidence registration.
/// See docs/case-folder.md for the distinction between intake and analysis.
pub const CASE_ROLE: CaseRole = CaseRole::Analysis;
