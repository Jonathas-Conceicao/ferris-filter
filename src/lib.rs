// FerrisFilter library crate.
//
// Exposes all modules so that integration tests and other binaries can call
// sync/generate logic directly via `ferrisfilter::sync::*` etc., without any
// live network access.
//
// The dual [[bin]] targets (ferrisfilter + ff) both compile src/main.rs which
// re-uses these modules via `use ferrisfilter::...`.

pub mod build_info;
pub mod cli;
pub mod compile;
pub mod defaults;
pub mod dynamic;
pub mod emitter;
pub mod error;
pub mod filter;
pub mod install;
pub mod item_icons;
pub mod loader;
pub mod locations;
pub mod overlay;
pub mod picker;
pub mod run;
pub mod safe_write;
pub mod settings;
pub mod skin;
pub mod styled;
pub mod throttle;
pub mod update;
pub use run::run;
pub mod models;
pub mod pricer;
pub mod sync;
