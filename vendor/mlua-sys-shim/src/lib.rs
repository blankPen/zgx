//! The crates.io `mlua-sys` name over zgx's vendored Luau.
//!
//! crates.io `mlua` depends on `mlua-sys`; `zgx-mlua` depends on `zgx-mlua-sys`,
//! and both of those link `lua`, so an app using both (Nia: crates.io `mlua`
//! for its visuals, zgx for its interface) cannot resolve. An app puts this
//! over the crates.io crate with
//!
//! ```toml
//! [patch.crates-io]
//! mlua-sys = { git = "https://github.com/blankPen/zgx", rev = "<the rev its zgx crates are on>" }
//! ```
//!
//! and crates.io `mlua` then runs on zgx's Luau: one `zgx-mlua-sys` is linked,
//! and its features are the ones asked of this crate.
pub use zgx_sys::*;
