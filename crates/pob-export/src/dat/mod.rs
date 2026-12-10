//! `.datc64` tables read through the `spec.lua` column schema (`Classes/Dat64File.lua`).

pub mod spec;
pub mod spec_doc;
mod store;
pub mod table;
mod text;
mod value;

pub use store::{DatStore, Table};
pub use value::{Row, Value};
