//! Controls shared by every screen, with the behaviour of the Lua UI classes in
//! `src/Classes` (`DropDownControl`, `ListControl`, `EditControl`, `PopupDialog`,
//! `CheckBoxControl`, `SliderControl`, `ScrollBarControl`, tab groups) that egui's own widgets
//! lack.

pub mod bitmap_font;
pub mod check;
pub mod dropdown;
pub mod edit;
pub mod input;
pub mod list;
pub mod note_edit;
pub mod popup;
pub mod scroll;
pub mod search;
pub mod slider;
pub mod tab_group;
pub mod tooltip;
pub mod zoom;

pub use input::Prefs;
