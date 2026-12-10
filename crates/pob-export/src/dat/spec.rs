//! Column schema from `src/Export/spec.lua`.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataType {
    Bool,
    Int,
    UInt16,
    UInt,
    Interval,
    Float,
    String,
    Enum,
    ShortKey,
    Key,
}

impl DataType {
    /// The choices of the spec editor's type dropdown (`main.typeDrop`), in its order.
    pub const ALL: [DataType; 10] = [Self::Bool, Self::Int, Self::UInt16, Self::UInt, Self::Interval, Self::Float, Self::String, Self::Enum, Self::ShortKey, Self::Key];

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "Bool" => Self::Bool,
            "Int" => Self::Int,
            "UInt16" => Self::UInt16,
            "UInt" => Self::UInt,
            "Interval" => Self::Interval,
            "Float" => Self::Float,
            "String" => Self::String,
            "Enum" => Self::Enum,
            "ShortKey" => Self::ShortKey,
            "Key" => Self::Key,
            _ => return None,
        })
    }

    pub fn size(self) -> usize {
        match self {
            Self::Bool => 1,
            Self::UInt16 => 2,
            Self::Int | Self::UInt | Self::Float | Self::Enum => 4,
            Self::Interval | Self::String | Self::ShortKey => 8,
            Self::Key => 16,
        }
    }

    pub fn is_ref(self) -> bool {
        matches!(self, Self::Enum | Self::ShortKey | Self::Key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Bool => "Bool",
            Self::Int => "Int",
            Self::UInt16 => "UInt16",
            Self::UInt => "UInt",
            Self::Interval => "Interval",
            Self::Float => "Float",
            Self::String => "String",
            Self::Enum => "Enum",
            Self::ShortKey => "ShortKey",
            Self::Key => "Key",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ColSpec {
    pub name: String,
    pub ty: DataType,
    pub list: bool,
    /// Lower-cased name of the referenced table (empty when none).
    pub ref_to: String,
    pub enum_base: i64,
}

pub type Specs = HashMap<String, Vec<ColSpec>>;

pub fn load(path: &Path) -> Result<Specs> {
    Ok(super::spec_doc::SpecDoc::load(path)?.to_specs())
}
