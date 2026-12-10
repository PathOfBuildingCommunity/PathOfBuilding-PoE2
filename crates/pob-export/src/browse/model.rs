//! The browser's state and actions, independent of the window (`Export/Main.lua`'s
//! `main` minus drawing): the loaded source, the table list, the current table's rows
//! and the spec column editor.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, Result, bail};

use super::filter::build_rows;
use super::rows::{self, ColKind, SortState};
use super::sources::{DatSource, Settings};
use crate::dat::DatStore;
use crate::dat::spec::DataType;
use crate::dat::spec_doc::{SpecCol, SpecDoc, move_col};
use crate::extract::Extractor;

pub struct Browser {
    root: PathBuf,
    settings_path: PathBuf,
    pub settings: Settings,
    pub store: Option<Rc<DatStore>>,
    pub spec: SpecDoc,
    pub spec_path: PathBuf,
    /// The spec was edited since it was loaded or saved.
    pub spec_dirty: bool,
    /// `main.leagueLabel`.
    pub league: Option<String>,
    /// Why the source couldn't be loaded, or the result of the last save.
    pub status: Option<String>,
    /// The table list's search text.
    pub search: String,
    /// "Edit >>" / "Done <<".
    pub edit_spec: bool,
    pub view: Option<TableView>,
    /// `datFile.rowFilter`: each table's last applied filter.
    row_filters: HashMap<usize, String>,
}

/// The current table (`main.curDatFile`) and its row list.
pub struct TableView {
    pub table: usize,
    pub filter: String,
    pub filter_error: Option<String>,
    /// Rows shown, 1-based, in display order.
    pub rows: Vec<usize>,
    pub sort: SortState,
    /// `curSpecColIndex` (0-based).
    pub sel_col: Option<usize>,
}

impl Browser {
    /// Reads the settings at `settings_path` and loads the current source.
    pub fn open(root: &Path, settings_path: &Path) -> Self {
        let (settings, status) = match Settings::load(settings_path) {
            Ok(s) => (s, None),
            Err(e) => (Settings::default(), Some(format!("{e:#}"))),
        };
        let mut browser = Self {
            root: root.to_path_buf(),
            settings_path: settings_path.to_path_buf(),
            settings,
            store: None,
            spec: SpecDoc::default(),
            spec_path: PathBuf::new(),
            spec_dirty: false,
            league: None,
            status,
            search: String::new(),
            edit_spec: false,
            view: None,
            row_filters: HashMap::new(),
        };
        if let Some(index) = browser.settings.current_index().or((!browser.settings.sources.is_empty()).then_some(0)) {
            browser.load_source(index);
        }
        browser
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn save_settings(&self) -> Result<()> {
        self.settings.save(&self.settings_path)
    }

    pub fn current_source(&self) -> Option<&DatSource> {
        self.settings.current_index().map(|i| &self.settings.sources[i])
    }

    /// `LoadDatSource`: the source's spec (or, when its file doesn't exist yet, the spec in
    /// use) and its tables.
    pub fn load_source(&mut self, index: usize) {
        let Some(source) = self.settings.sources.get(index).cloned() else { return };
        self.settings.current = Some(source.label.clone());
        self.view = None;
        self.store = None;
        self.league = None;
        self.status = None;
        if let Err(e) = self.load(&source) {
            self.status = Some(format!("{e:#}"));
        }
    }

    fn load(&mut self, source: &DatSource) -> Result<()> {
        let spec_path = source.spec_path(&self.root);
        if spec_path.exists() {
            self.spec = SpecDoc::load(&spec_path)?;
            self.spec_dirty = false;
        } else {
            self.spec_dirty = true;
        }
        self.spec_path = spec_path;
        let data = source.data_dir(&self.root);
        if !data.join("data/balance").exists() {
            bail!("no extracted tables under {} (re-extract, or run `pob-export extract`)", data.display());
        }
        crate::scripts::enums::write_all(&data)?;
        let (store, missing) = DatStore::load(&data, &self.spec.to_specs())?;
        if missing > 0 {
            self.status = Some(format!("Skipped {missing} missing cached GGPK data files. Re-extract to refresh them."));
        }
        for table in &store.tables {
            self.spec.table_mut(&table.name);
        }
        self.league = rows::league_label(&store);
        self.store = Some(Rc::new(store));
        self.row_filters.clear();
        Ok(())
    }

    /// `DatListClass:BuildFilteredList`: tables whose name contains the search text, ignoring case.
    pub fn table_list(&self) -> Vec<usize> {
        let Some(store) = &self.store else { return Vec::new() };
        let search = self.search.to_lowercase();
        (0..store.tables.len()).filter(|&i| search.is_empty() || store.tables[i].name.contains(&search)).collect()
    }

    /// `SetCurrentDat`: shows a table with its last filter, its first spec column selected.
    pub fn select_table(&mut self, table: Option<usize>) {
        let (Some(table), Some(store)) = (table, &self.store) else {
            self.view = None;
            return;
        };
        let filter = self.row_filters.get(&table).cloned().unwrap_or_default();
        let filtered = build_rows(store, table, &filter);
        let sel_col = (!store.tables[table].spec.is_empty()).then_some(0);
        self.view = Some(TableView { table, filter, filter_error: filtered.error, rows: filtered.rows, sort: SortState::default(), sel_col });
    }

    /// The filter box's Enter: `BuildRows(filter)`, remembered for the table.
    pub fn apply_filter(&mut self, filter: &str) {
        let (Some(view), Some(store)) = (&mut self.view, &self.store) else { return };
        let filtered = build_rows(store, view.table, filter);
        view.filter = filter.to_string();
        view.rows = filtered.rows;
        view.filter_error = filtered.error;
        self.row_filters.insert(view.table, filter.to_string());
    }

    /// A click on a column header: `ReSort`.
    pub fn sort_by(&mut self, col: ColKind, raw: bool) {
        let (Some(view), Some(store)) = (&mut self.view, &self.store) else { return };
        let table = view.table;
        let mut rows = std::mem::take(&mut view.rows);
        view.sort.sort(&mut rows, col, |row| rows::cell_text(store, table, row, col, raw));
        view.rows = rows;
    }

    pub fn columns(&self) -> Vec<ColKind> {
        match (&self.view, &self.store) {
            (Some(view), Some(store)) => rows::columns(&store.tables[view.table]),
            _ => Vec::new(),
        }
    }

    pub fn cell(&self, row: usize, col: ColKind, raw: bool) -> String {
        match (&self.view, &self.store) {
            (Some(view), Some(store)) => rows::cell_text(store, view.table, row, col, raw),
            _ => String::new(),
        }
    }

    pub fn table_name(&self) -> Option<&str> {
        Some(&self.store.as_ref()?.tables[self.view.as_ref()?.table].name)
    }

    /// The current table's spec columns.
    pub fn spec_cols(&self) -> &[SpecCol] {
        self.table_name().map_or(&[], |name| self.spec.columns(name))
    }

    pub fn selected_col(&self) -> Option<&SpecCol> {
        self.spec_cols().get(self.view.as_ref()?.sel_col?)
    }

    /// `SetCurrentCol`.
    pub fn select_col(&mut self, index: Option<usize>) {
        let count = self.spec_cols().len();
        if let Some(view) = &mut self.view {
            view.sel_col = index.filter(|&i| i < count);
        }
    }

    /// `curDatFile.specSize < curDatFile.rowSize`: the "Add" button's condition.
    pub fn can_add_col(&self) -> bool {
        match (&self.view, &self.store) {
            (Some(view), Some(store)) => store.tables[view.table].spec_size < store.tables[view.table].row_size,
            _ => false,
        }
    }

    /// `AddSpecCol`: appends an unnamed `Int` column and selects it.
    pub fn add_col(&mut self) {
        let Some(cols) = self.cols_mut() else { return };
        cols.push(SpecCol::new_int());
        let last = cols.len() - 1;
        self.spec_changed();
        self.select_col(Some(last));
    }

    /// `colDelete` / Delete key: removes the selected column and clears the selection.
    pub fn delete_col(&mut self) {
        let Some(index) = self.view.as_ref().and_then(|v| v.sel_col) else { return };
        let Some(cols) = self.cols_mut() else { return };
        if index < cols.len() {
            cols.remove(index);
        }
        self.spec_changed();
        self.select_col(None);
    }

    /// Drag reorder in the spec column list (0-based positions); the moved column stays selected.
    pub fn move_col(&mut self, from: usize, to: usize) {
        let Some(cols) = self.cols_mut() else { return };
        move_col(cols, from, to);
        let to = to.min(cols.len().saturating_sub(1));
        self.spec_changed();
        self.select_col(Some(to));
    }

    pub fn set_col_name(&mut self, name: &str) {
        self.edit_col(|c| c.name = name.to_string());
    }

    pub fn set_col_type(&mut self, ty: DataType) {
        self.edit_col(|c| c.ty = ty);
    }

    pub fn set_col_list(&mut self, list: bool) {
        self.edit_col(|c| c.list = list);
    }

    pub fn set_col_ref_to(&mut self, ref_to: &str) {
        self.edit_col(|c| c.ref_to = Some(ref_to.to_string()));
    }

    /// `colWidth`: digits only, at least 20, 150 when empty.
    pub fn set_col_width(&mut self, text: &str) {
        let width = digits(text).map_or(150.0, |w| w.max(20.0));
        self.edit_col(|c| c.width = width);
    }

    /// Header sizing in the grid: selects the column and sets its width.
    pub fn resize_col(&mut self, index: usize, width: f64) {
        self.select_col(Some(index));
        self.edit_col(|c| c.width = width);
    }

    /// `enumBase`: digits only, 0 when empty.
    pub fn set_col_enum_base(&mut self, text: &str) {
        let base = digits(text).unwrap_or(0.0);
        self.edit_col(|c| c.enum_base = Some(base));
    }

    /// `main:Shutdown`'s write of the spec, on demand.
    pub fn save_spec(&mut self) -> Result<()> {
        self.spec.save(&self.spec_path)?;
        self.spec_dirty = false;
        self.status = Some(format!("Saved {}", self.spec_path.display()));
        Ok(())
    }

    fn edit_col(&mut self, f: impl FnOnce(&mut SpecCol)) {
        let Some(index) = self.view.as_ref().and_then(|v| v.sel_col) else { return };
        let Some(col) = self.cols_mut().and_then(|cols| cols.get_mut(index)) else { return };
        f(col);
        self.spec_changed();
    }

    fn cols_mut(&mut self) -> Option<&mut Vec<SpecCol>> {
        let name = self.table_name()?.to_string();
        Some(self.spec.table_mut(&name))
    }

    /// `Dat64File:OnSpecChanged`: the table reads its cells through the new spec.
    fn spec_changed(&mut self) {
        let (Some(view), Some(store)) = (&self.view, &mut self.store) else { return };
        let name = store.tables[view.table].name.clone();
        let cols = self.spec.columns(&name).iter().map(SpecCol::to_col_spec).collect();
        Rc::get_mut(store).expect("the store is only shared while a filter runs").set_spec(view.table, cols);
        self.spec_dirty = true;
    }
}

/// `GGPKData` with `reExport` (Ctrl+F5): deletes the old extraction and extracts the
/// tables again from the source's game install.
pub fn reextract(root: &Path, source: &DatSource) -> Result<usize> {
    if source.ggpk_path.trim().is_empty() {
        bail!("{} reads extracted files from {}; it has no game path to extract from", source.label, source.dat_file_path);
    }
    let data = source.data_dir(root);
    Extractor::clean_dir(&data)?;
    let bun = root.join("src/Export/ggpk/bun_extract_file.exe");
    let extractor = Extractor::new(Path::new(source.ggpk_path.trim()), &data, Some(bun)).context("opening the game files")?;
    extractor.extract_needed()
}

/// The digits of an edit box with the `%D` filter, as a number.
fn digits(text: &str) -> Option<f64> {
    let digits: String = text.chars().filter(char::is_ascii_digit).collect();
    digits.parse().ok()
}
