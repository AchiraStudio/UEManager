//! Project discovery, the project library, launching, and creating projects from templates.

pub mod commands;
mod creator;
mod custom_templates;
mod detector;
mod launcher;
pub(crate) mod repository;
pub(crate) mod scanner;
mod templates;
