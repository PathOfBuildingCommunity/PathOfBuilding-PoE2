//! `main:OpenNoteEditPopup`: the editor of a build planner note (gem notes, item slot
//! notes, passive node notes), with buttons that wrap the selection in BuildPlanner markup
//! and a Save button whose tooltip previews the note.

use std::ops::Range;

use eframe::egui::{self, Context, FontId, Id, Ui, text::CCursor, text::CCursorRange};

use super::edit::Edit;
use super::popup;
use super::tooltip::{self, Doc, Entry, Line};
use crate::format::{ColorCode, colored_job, planner_note_lines};

/// `noteFontTags`: <https://www.pathofexile.com/developer/docs/game#markup-Font>.
const FONT_TAGS: [(&str, &str); 7] = [("r", "Regular"), ("b", "Bold"), ("i", "Italic"), ("u", "Underline"), ("s", "Small"), ("m", "Medium"), ("l", "Large")];

/// `noteColorCodes`.
const COLOR_CODES: [(ColorCode, &str); 18] = [
    (ColorCode::Normal, "NORMAL"),
    (ColorCode::Magic, "MAGIC"),
    (ColorCode::Rare, "RARE"),
    (ColorCode::Unique, "UNIQUE"),
    (ColorCode::Relic, "RELIC"),
    (ColorCode::Gem, "GEM"),
    (ColorCode::Fire, "FIRE"),
    (ColorCode::Cold, "COLD"),
    (ColorCode::Lightning, "LIGHTNING"),
    (ColorCode::Chaos, "CHAOS"),
    (ColorCode::Strength, "STRENGTH"),
    (ColorCode::Dexterity, "DEXTERITY"),
    (ColorCode::Intelligence, "INTELLIGENCE"),
    (ColorCode::Positive, "POSITIVE"),
    (ColorCode::Negative, "NEGATIVE"),
    (ColorCode::Warning, "WARNING"),
    (ColorCode::Tip, "TIP"),
    (ColorCode::Currency, "CURRENCY"),
];

const BUTTONS_PER_ROW: usize = 6;
const HOVER_TEXT: &str = "Click to insert tag, then type inside the curly braces.";
const LABEL: &str = "^7Note shown on this entry in the exported .build (BuildPlanner) file.\nLeave blank to remove.\n^8Buttons below wrap the selected text in BuildPlanner markup.";

/// What closing the editor did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NoteOutcome {
    /// Save: the new note, `None` when the box was left empty (the note is removed).
    Save(Option<String>),
    Cancel,
}

/// An open note editor; keep it while [`NoteEditor::show`] returns `None`.
pub struct NoteEditor {
    title: String,
    text: String,
    /// `generatedText`: what "Add Item Text" inserts.
    generated: Option<String>,
    id: Id,
}

impl NoteEditor {
    pub fn new(title: impl Into<String>, initial: &str, generated: Option<String>) -> Self {
        let title = title.into();
        let id = Id::NULL.with(("note_edit", title.clone()));
        Self { title: if title.is_empty() { "Edit Note".into() } else { title }, text: initial.to_string(), generated, id }
    }

    /// Draws the dialog; returns the outcome once Save or Cancel closes it.
    pub fn show(&mut self, ctx: &Context) -> Option<NoteOutcome> {
        let title = self.title.clone();
        popup::modal_with_id(ctx, self.id.with("popup"), &title, |ui| self.contents(ui))
    }

    fn contents(&mut self, ui: &mut Ui) -> Option<NoteOutcome> {
        ui.set_width(604.0);
        ui.vertical_centered(|ui| ui.label(colored_job(LABEL, FontId::proportional(14.0), ColorCode::Normal.color())));
        ui.add_space(8.0);
        let edit_id = self.id.with("edit");
        let mut insert: Option<String> = None;
        ui.label("Font");
        ui.horizontal(|ui| {
            for (tag, label) in FONT_TAGS {
                if ui.add_sized([82.0, 18.0], egui::Button::new(label)).on_hover_text(HOVER_TEXT).clicked() {
                    insert = Some(format!("<{tag}>"));
                }
            }
        });
        ui.add_space(4.0);
        ui.label("Colour");
        for row in COLOR_CODES.chunks(BUTTONS_PER_ROW) {
            ui.horizontal(|ui| {
                for (code, name) in row {
                    let text = colored_job(&format!("{}{name}", code.escape()), FontId::proportional(14.0), ColorCode::Normal.color());
                    if ui.add_sized([96.0, 18.0], egui::Button::new(text)).on_hover_text(HOVER_TEXT).clicked() {
                        insert = Some(markup_colour(code.escape()));
                    }
                }
            });
        }
        if self.offers_item_text() {
            ui.add_space(4.0);
            let add = ui.add_sized([120.0, 18.0], egui::Button::new("Add Item Text")).on_hover_text("Insert the generated item text at the caret");
            if add.clicked() {
                let at = caret(ui.ctx(), edit_id, &self.text);
                let caret = self.add_item_text(at).unwrap_or_default();
                set_selection(ui.ctx(), edit_id, caret..caret);
                ui.memory_mut(|m| m.request_focus(edit_id));
            }
        }
        ui.add_space(6.0);
        let edit = egui::ScrollArea::vertical()
            .max_height(240.0)
            .show(ui, |ui| ui.add(Edit::multiline(&mut self.text, 14).id(edit_id).width(598.0)))
            .inner;
        if edit.changed() {
            self.text.retain(|c| !c.is_control() || c == '\t' || c == '\n');
        }
        popup::default_focus(&edit);
        if let Some(tag) = insert {
            let selection = caret(ui.ctx(), edit_id, &self.text);
            let (text, selection) = insert_markup(&self.text, selection, &tag);
            self.text = text;
            set_selection(ui.ctx(), edit_id, selection);
            ui.memory_mut(|m| m.request_focus(edit_id));
        }
        ui.add_space(8.0);
        let mut outcome = None;
        ui.horizontal(|ui| {
            ui.add_space(ui.available_width() / 2.0 - 88.0);
            let save = ui.add_sized([80.0, 20.0], egui::Button::new("Save"));
            tooltip::hover(&save, &self.save_tooltip());
            if save.clicked() || popup::enter(ui) {
                outcome = Some(self.save());
            }
            if ui.add_sized([80.0, 20.0], egui::Button::new("Cancel")).clicked() || popup::escape(ui) {
                outcome = Some(NoteOutcome::Cancel);
            }
        });
        outcome
    }

    /// Whether the "Add Item Text" button shows: the note belongs to a slot holding an item.
    pub fn offers_item_text(&self) -> bool {
        self.generated.is_some()
    }

    /// "Add Item Text": inserts the generated text at `at` (a character selection); returns
    /// the caret after it.
    fn add_item_text(&mut self, at: Range<usize>) -> Option<usize> {
        let (text, caret) = insert_at(&self.text, at, self.generated.as_deref()?);
        self.text = text;
        Some(caret)
    }

    fn save(&self) -> NoteOutcome {
        NoteOutcome::Save((!self.text.is_empty()).then(|| self.text.clone()))
    }

    fn save_tooltip(&self) -> Doc {
        let entries = if self.text.is_empty() {
            vec![Entry::Text(Line::new(14.0, "Save an empty note to remove it."))]
        } else {
            planner_note_lines(14.0, &self.text, "").into_iter().map(Entry::Text).collect()
        };
        Doc { entries, ..Doc::default() }
    }
}

/// `colorCodeToMarkupColour`: `^xRRGGBB` as `<rgb(r, g, b)>`.
pub fn markup_colour(escape: &str) -> String {
    let hex = escape.trim_start_matches("^x");
    let channel = |at: usize| hex.get(at..at + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).unwrap_or(0);
    format!("<rgb({}, {}, {})>", channel(0), channel(2), channel(4))
}

/// `insertMarkup`: wraps the selected characters in `open_tag{..}`, or inserts `open_tag{}`
/// at the caret and puts the caret between the braces. Ranges count characters; returns the
/// new text and selection.
pub fn insert_markup(text: &str, selection: Range<usize>, open_tag: &str) -> (String, Range<usize>) {
    if selection.start != selection.end {
        let (start, end) = (byte_at(text, selection.start), byte_at(text, selection.end));
        let wrapped = format!("{open_tag}{{{}}}", &text[start..end]);
        let caret = selection.start + wrapped.chars().count();
        return (format!("{}{wrapped}{}", &text[..start], &text[end..]), caret..caret);
    }
    let (text, caret) = insert_at(text, selection, &format!("{open_tag}{{}}"));
    (text, caret - 1..caret - 1)
}

/// Inserts `insert` at the caret (replacing a selection); returns the text and the caret
/// after the insertion.
fn insert_at(text: &str, selection: Range<usize>, insert: &str) -> (String, usize) {
    let (start, end) = (byte_at(text, selection.start), byte_at(text, selection.end));
    (format!("{}{insert}{}", &text[..start], &text[end..]), selection.start + insert.chars().count())
}

fn byte_at(text: &str, chars: usize) -> usize {
    text.char_indices().nth(chars).map_or(text.len(), |(i, _)| i)
}

/// The box's selection in characters, ordered; the end of the text when it was never focused.
fn caret(ctx: &Context, id: Id, text: &str) -> Range<usize> {
    let end = text.chars().count();
    let Some(range) = egui::TextEdit::load_state(ctx, id).and_then(|s| s.cursor.char_range()) else { return end..end };
    let (a, b): (usize, usize) = (range.primary.index.into(), range.secondary.index.into());
    let (a, b) = (a.min(end), b.min(end));
    a.min(b)..a.max(b)
}

fn set_selection(ctx: &Context, id: Id, selection: Range<usize>) {
    let mut state = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(selection.start), CCursor::new(selection.end))));
    egui::TextEdit::store_state(ctx, id, state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markup_wraps_the_selection_or_opens_braces_at_the_caret() {
        assert_eq!(insert_markup("hello world", 6..11, "<b>"), ("hello <b>{world}".to_string(), 16..16));
        assert_eq!(insert_markup("ab", 1..1, "<i>"), ("a<i>{}b".to_string(), 5..5));
        assert_eq!(insert_markup("é", 1..1, "<l>"), ("é<l>{}".to_string(), 5..5));
    }

    /// `BuildPlanner note popup > does not add an item-text control to ordinary note popups`.
    #[test]
    fn ordinary_note_popups_have_no_item_text_button() {
        assert!(!NoteEditor::new("Test note", "", None).offers_item_text());
    }

    /// `BuildPlanner note popup > inserts exact generated item text at the edit caret`.
    #[test]
    fn inserts_generated_item_text_at_the_caret() {
        let generated = "<rgb(255, 255, 119)>{<b>{Export Ring\nGold Ring}}\n+10 to maximum Life";
        let mut editor = NoteEditor::new("Ring 1", "prefix\n\nsuffix", Some(generated.into()));
        let caret = editor.add_item_text(7..7).unwrap();
        assert_eq!(editor.text, format!("prefix\n{generated}\nsuffix"));
        assert_eq!(caret, 7 + generated.chars().count());
    }

    /// `BuildPlanner note popup > saves generated item text when the existing note is over
    /// 960 bytes`: the note has no length limit.
    #[test]
    fn saves_generated_item_text_past_960_bytes() {
        let prefix = "x".repeat(961);
        let mut editor = NoteEditor::new("Ring 1", &prefix, Some("generated".into()));
        let end = editor.text.chars().count();
        assert_eq!(editor.add_item_text(end..end), Some(970));
        assert_eq!(editor.save(), NoteOutcome::Save(Some(format!("{prefix}generated"))));
    }

    /// `BuildPlanner note popup > builds the save tooltip from the current formatted buffer`.
    #[test]
    fn save_tooltip_previews_the_current_buffer() {
        let mut editor = NoteEditor::new("Test note", "", None);
        let lines = |editor: &NoteEditor| -> Vec<Line> {
            editor.save_tooltip().entries.into_iter().filter_map(|e| if let Entry::Text(line) = e { Some(line) } else { None }).collect()
        };
        editor.text = "<rgb(1, 2, 3)>{coloured}\n<b>{bold}".into();
        let shown = lines(&editor);
        assert_eq!(shown.len(), 2);
        assert_eq!(shown[0].text, "^x010203coloured^7");
        assert_eq!((shown[1].text.as_str(), shown[1].font), ("bold", tooltip::Font::VarBold));
        editor.text = "updated".into();
        assert_eq!(lines(&editor).iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["updated"]);
        editor.text.clear();
        assert_eq!(lines(&editor)[0].text, "Save an empty note to remove it.");
    }

    #[test]
    fn colour_codes_become_rgb_tags() {
        assert_eq!(markup_colour("^xFF0000"), "<rgb(255, 0, 0)>");
        assert_eq!(markup_colour(ColorCode::Gem.escape()), "<rgb(116, 202, 191)>");
    }
}
