//! Engine installation detection and launching a project with a chosen engine.
//!
//! Association repair and migration come later (roadmap phases 2 and 11).

pub mod commands;
mod compat;
mod discovery;
mod inspector;
mod launcher;
mod repository;
mod resolve;
pub(crate) mod size;
mod target;
mod toolchain;

pub(crate) use target::engine_target;
