//! The line lists `main:OpenAboutPopup` shows: the changelog by version and the help file by
//! section, with the Contents section filled in. Lines are kept unwrapped; the view wraps
//! them to its width.

use pob_lua_pattern::matches;

const TEXT_SIZE: f32 = 16.0;
const SUBTITLE_SIZE: f32 = 20.0;
const TITLE_SIZE: f32 = 24.0;
const DEV_COLOR: &str = "^x8888FF";

/// A `TextListControl` row: its height and up to two columns (the second at x = 135).
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub height: f32,
    pub cols: Vec<String>,
}

impl TextLine {
    fn new(height: f32, cols: Vec<String>) -> Self {
        Self { height, cols }
    }

    fn spacer() -> Self {
        Self { height: TEXT_SIZE / 2.0, cols: Vec::new() }
    }
}

/// A `---[title]` section of the help file and the row its title is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: String,
    pub line: usize,
}

/// A list of rows and the rows where its sections (help) or versions (changelog) start.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextDoc {
    pub lines: Vec<TextLine>,
    pub sections: Vec<Section>,
}

/// Which help section to open: a 1-based index, or a lower-case title such as
/// `"skills tab"`.
#[derive(Clone, Debug, PartialEq)]
pub enum SectionKey {
    Index(usize),
    Title(String),
}

impl TextDoc {
    /// The changelog: a title per `VERSION[x][date]`, `---` lines as subtitles.
    pub fn changelog(text: &str) -> Self {
        let mut doc = Self::default();
        for line in text.lines() {
            if let Some(caps) = matches(line, "^VERSION%[(.+)%]%[(.+)%]$") {
                if !doc.lines.is_empty() {
                    doc.lines.push(TextLine::spacer());
                }
                let title = format!("Version {} ({})", caps.str(0), caps.str(1));
                doc.sections.push(Section { title: title.clone(), line: doc.lines.len() });
                doc.lines.push(TextLine::new(TITLE_SIZE, vec![format!("^7{title}")]));
            } else if line.starts_with("---") {
                doc.lines.push(TextLine::new(SUBTITLE_SIZE, vec![format!("^7{line}")]));
            } else {
                doc.lines.push(TextLine::new(TEXT_SIZE, vec![format!("^7{line}")]));
            }
        }
        doc
    }

    /// The help file: numbered section titles, `outdent<TAB>indent` rows in two columns,
    /// `DEV[...]` lines only in dev mode, and the list of sections under "Contents".
    pub fn help(text: &str, dev: bool) -> Self {
        let mut doc = Self::default();
        for line in text.lines() {
            if let Some(caps) = matches(line, "^---%[(.+)%]$") {
                if !doc.lines.is_empty() {
                    doc.lines.push(TextLine::spacer());
                }
                let title = caps.str(0).into_owned();
                doc.lines.push(TextLine::new(TITLE_SIZE, vec![format!("^7{title} ({})", doc.sections.len() + 1)]));
                doc.sections.push(Section { title, line: doc.lines.len() - 1 });
                continue;
            }
            let dev_line = matches(line, "^DEV%[(.+)%]$").map(|c| c.str(0).into_owned());
            if dev_line.is_some() && !dev {
                continue;
            }
            let color = if dev_line.is_some() { DEV_COLOR } else { "^7" };
            let line = dev_line.as_deref().unwrap_or(line);
            let cols = match matches(line, "(.*)\t+(.*)") {
                Some(caps) => vec![format!("{color}{}", caps.str(0)), format!("{color}{}", caps.str(1))],
                None => vec![format!("{color}{line}")],
            };
            doc.lines.push(TextLine::new(TEXT_SIZE, cols));
        }
        doc.fill_contents();
        doc
    }

    /// Lists every section under the "Contents" title and moves the later sections down.
    fn fill_contents(&mut self) {
        let Some(contents) = self.sections.iter().position(|s| s.title == "Contents") else { return };
        // Lua inserts at `height + sectionIndex` (1-based), which is right below the title
        // only because Contents is the second section.
        let at = self.sections[contents].line + contents;
        let entries = std::iter::once(TextLine::new(TEXT_SIZE, vec!["^7 ".into()]))
            .chain(self.sections.iter().enumerate().map(|(i, s)| TextLine::new(TEXT_SIZE, vec![format!("^7{}. {}", i + 1, s.title)])));
        let added: Vec<TextLine> = entries.collect();
        let count = added.len();
        self.lines.splice(at..at, added);
        for section in &mut self.sections[contents + 1..] {
            section.line += count;
        }
    }

    /// The section `OpenAboutPopup(helpSectionIndex)` opens: the index when it exists,
    /// else the section whose lower-case title matches, else the first.
    pub fn section_index(&self, key: &SectionKey) -> usize {
        if let SectionKey::Index(i) = key
            && (1..=self.sections.len()).contains(i)
        {
            return *i;
        }
        let SectionKey::Title(title) = key else { return 1 };
        self.sections.iter().position(|s| s.title.to_lowercase() == *title).map_or(1, |i| i + 1)
    }
}
