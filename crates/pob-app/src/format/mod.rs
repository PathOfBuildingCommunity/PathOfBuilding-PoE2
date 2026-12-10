//! Text formatting shared by every screen: `formatNumSep`, the `colorCodes` table and
//! PoB's `^` colour escapes.

mod color;
mod num_sep;
mod planner_note;
mod rich;

pub use color::{ColorCode, color_code, escape_color, parse_hex_color, update_color_code};
pub use num_sep::{NumberFormat, format_num_sep};
pub use planner_note::planner_note_lines;
pub use rich::{append_hidden, append_keeping_escapes, color_runs, colored_job, leading_escapes_and_spaces, plain_text};
