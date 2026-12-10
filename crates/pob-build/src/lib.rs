//! The build model: build file I/O, build sharing codes, skill groups and the
//! configuration tab (everything a build holds except item parsing and the passive tree).

pub mod config;
mod document;
pub mod loadouts;
pub mod lua;
pub mod sections;
pub mod share;
pub mod skills;
pub mod xml;

pub use document::BuildDocument;
