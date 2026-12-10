//! The dat browser against the Lua tool, through PoB's LuaJIT: row filters and cell
//! text on a synthetic table read by `Classes/Dat64File.lua`, and spec edits saved by
//! `writeLuaTable`.

use std::path::PathBuf;

use pob_export::browse::model::Browser;
use pob_export::browse::rows::ColKind;
use pob_export::dat::spec::DataType;
use pob_export::dat::spec_doc::SpecDoc;
use pob_oracle::Oracle;

const SPEC: &str = r#"return {
	mods={
		[1]={ list=false, name="Id", refTo="", type="String", width=150 },
		[2]={ list=false, name="Level", refTo="", type="Int", width=80 },
		[3]={ list=false, name="Parent", refTo="Mods", type="Key", width=150 },
		[4]={ list=true, name="Tags", refTo="", type="Int", width=120 },
		[5]={ list=false, name="Flag", refTo="", type="Bool", width=60 },
		[6]={ list=false, name="Ratio", refTo="", type="Float", width=90 }
	},
	stats={
		[1]={ list=false, name="Id", type="String", width=300 }
	}
}"#;

/// Spec row size (8 + 4 + 16 + 16 + 1 + 4) plus three bytes the spec doesn't cover.
const ROW_SIZE: usize = 52;

struct ModRow {
    id: &'static str,
    level: i32,
    parent: Option<u64>,
    tags: &'static [i32],
    flag: bool,
    ratio: f32,
}

const ROWS: [ModRow; 6] = [
    ModRow { id: "FireResist1", level: 1, parent: None, tags: &[7, 8], flag: true, ratio: 0.5 },
    ModRow { id: "ColdResist2", level: 12, parent: Some(0), tags: &[7], flag: false, ratio: 1.25 },
    ModRow { id: "Life3", level: 30, parent: Some(1), tags: &[], flag: true, ratio: -2.0 },
    ModRow { id: "", level: -4, parent: Some(9), tags: &[1, 2, 3], flag: false, ratio: 0.1 },
    ModRow { id: "Mana10", level: 30, parent: Some(0), tags: &[9], flag: true, ratio: 3.0 },
    ModRow { id: "FireResist2", level: 7, parent: Some(4), tags: &[8, 7], flag: false, ratio: 0.0 },
];

/// A `.datc64` file: the row count, fixed-size rows, then the `0xBB` marker and the
/// strings and lists the rows point at.
fn mods_datc64() -> Vec<u8> {
    let mut data = vec![0xBBu8; 8];
    let mut rows = Vec::new();
    for (i, r) in ROWS.iter().enumerate() {
        let string_at = data.len() as u64;
        data.extend(r.id.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        let list_at = data.len() as u64;
        data.extend(r.tags.iter().flat_map(|t| t.to_le_bytes()));
        let mut row = Vec::new();
        row.extend(string_at.to_le_bytes());
        row.extend(r.level.to_le_bytes());
        let parent = r.parent.unwrap_or(0xFEFE_FEFE_FEFE_FEFE);
        row.extend(parent.to_le_bytes());
        row.extend(0u64.to_le_bytes());
        row.extend((r.tags.len() as u64).to_le_bytes());
        row.extend(list_at.to_le_bytes());
        row.push(r.flag as u8);
        row.extend(r.ratio.to_le_bytes());
        row.extend([0xA0, i as u8, 0x0F]);
        assert_eq!(row.len(), ROW_SIZE);
        rows.extend(row);
    }
    let mut out = (ROWS.len() as u32).to_le_bytes().to_vec();
    out.extend(rows);
    out.extend(data);
    out
}

/// A data folder holding `mods.datc64`, the spec, and the settings pointing at both.
struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pob-export-browse-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("data/balance")).unwrap();
        std::fs::write(dir.join("data/balance/mods.datc64"), mods_datc64()).unwrap();
        std::fs::write(dir.join("spec.lua"), SPEC).unwrap();
        let settings = serde_json::json!({
            "sources": [{ "label": "Test", "datFilePath": dir.to_string_lossy(), "spec": dir.join("spec.lua").to_string_lossy() }],
            "current": "Test",
        });
        std::fs::write(dir.join("settings.json"), settings.to_string()).unwrap();
        Self { dir }
    }

    fn browser(&self) -> Browser {
        let browser = Browser::open(&Oracle::repo_root(), &self.dir.join("settings.json"));
        assert!(browser.store.is_some(), "{:?}", browser.status);
        browser
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn select_mods(browser: &mut Browser) {
    let index = browser.store.as_ref().unwrap().try_dat("mods").unwrap().index();
    browser.select_table(Some(index));
}

/// Loads the Lua tool's `Dat64File` for the fixture's table as `__mods`, with
/// `__buildRows` and `__rowValue` from `RowListControl`.
fn load_lua_mods(oracle: &Oracle, fixture: &Fixture) {
    let lua = oracle.lua();
    lua.globals().set("__raw", lua.create_string(mods_datc64()).unwrap()).unwrap();
    lua.globals().set("__spec", fixture.dir.join("spec.lua").to_string_lossy().to_string()).unwrap();
    oracle
        .exec(
            r#"
            main.datSpecs = dofile(__spec)
            main.datFileByName = { }
            LoadModule("Export/Classes/Dat64File.lua")
            __mods = new("Dat64File"):Dat64File("Mods", __raw)
            main.datFileByName.mods = __mods

            -- RowListClass:BuildRows, returning the list and filterError's text
            function __buildRows(datFile, filter)
                local list, err, filterFunc = { }, nil, nil
                if filter:match("%S") then
                    local e
                    filterFunc, e = loadstring([[
			return ]]..filter..[[
		]])
                    if e then err = e end
                end
                for rowIndex in ipairs(datFile.rows) do
                    if filterFunc then
                        setfenv(filterFunc, datFile:GetRowByIndex(rowIndex))
                        local ok, result = pcall(filterFunc)
                        if not ok then
                            return list, string.format("Row %d: %s", rowIndex, result)
                        end
                        if result then table.insert(list, rowIndex) end
                    else
                        table.insert(list, rowIndex)
                    end
                end
                return list, err
            end

            -- RowListClass:GetRowValue with IsKeyDown("ALT") as `alt`
            function __rowValue(datFile, column, row, alt)
                if column == 1 then
                    return string.format("%5d", row)
                end
                if not datFile.spec[column - 1] or alt then
                    local out = { datFile:ReadCellRaw(row, column - 1) }
                    for i, b in ipairs(out) do
                        out[i] = string.format("%02X", b)
                    end
                    return table.concat(out, datFile.spec[column - 1] and "" or " ")
                end
                local data = datFile:ReadCellText(row, column - 1)
                if type(data) == "table" then
                    for i, v in ipairs(data) do
                        data[i] = tostring(v)
                    end
                    return table.concat(data, ", ")
                end
                return tostring(data)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn row_filters_and_cell_text_match_lua() {
    let fixture = Fixture::new("filter");
    let mut browser = fixture.browser();
    select_mods(&mut browser);
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    load_lua_mods(&oracle, &fixture);
    let lua = oracle.lua();

    let filters = [
        "",
        "   ",
        r#"Id:match("Resist")"#,
        "Level > 5 and Flag",
        r#"Parent and Parent.Id:match("Fire")"#,
        "Parent and Parent.Parent == nil",
        "#Tags >= 2",
        "Tags[1] == 7 or Ratio < 0",
        "Id == ''",
        r#"Id:sub(1, 4):upper() == "FIRE""#,
        r#"("%s:%d"):format(Id, Level):find(":30", 1, true)"#,
        "_rowIndex % 2 == 0",
        "Nope == 1",
        r#"Parent.Id == "x""#,
        "Parent.Parent.Id",
        "Id.x.y",
        "Nope()",
        "Level + Ratio > 12",
        "Level < Id",
        r#"Id:match("#,
        "Level >",
    ];
    for filter in filters {
        browser.apply_filter(filter);
        let view = browser.view.as_ref().unwrap();
        let (rows, error): (Vec<usize>, Option<String>) = lua.load(format!("return __buildRows(__mods, {filter:?})")).eval().unwrap();
        assert_eq!(view.rows, rows, "rows for {filter:?}");
        if let (Some(rust), Some(lua)) = (&view.filter_error, &error)
            && lua.starts_with("[string")
        {
            assert!(rust.starts_with(r#"[string "..."]:"#), "syntax error for {filter:?}: rust {rust:?}, lua {lua:?}");
            continue;
        }
        assert_eq!(view.filter_error.as_deref().map(unknown_key_at_filter), error.as_deref().map(unknown_key_at_filter), "error for {filter:?}");
    }

    let cols = browser.columns();
    assert_eq!(cols.last(), Some(&ColKind::Trailing));
    for row in 1..=ROWS.len() {
        for (c, col) in cols.iter().enumerate() {
            for raw in [false, true] {
                let expected: String = lua.load(format!("return __rowValue(__mods, {}, {row}, {raw})", c + 1)).eval().unwrap();
                assert_eq!(browser.cell(row, *col, raw), expected, "row {row}, column {c} ({col:?}), raw {raw}");
            }
        }
    }
}

/// Lua raises "Unknown key" from the row's `__index` in `Dat64File.lua`; the Rust
/// rows have no Lua source, so the message carries the filter's position instead.
fn unknown_key_at_filter(message: &str) -> String {
    let Some(at) = message.find("Unknown key") else { return message.to_string() };
    let row = message.split(": ").next().unwrap_or_default();
    format!("{row}: {}", &message[at..])
}

#[test]
fn sorting_puts_blanks_last_and_toggles() {
    let fixture = Fixture::new("sort");
    let mut browser = fixture.browser();
    select_mods(&mut browser);
    let id = ColKind::Spec(0);
    browser.sort_by(id, false);
    assert_eq!(browser.view.as_ref().unwrap().rows, [2, 1, 6, 3, 5, 4]);
    browser.sort_by(id, false);
    assert_eq!(browser.view.as_ref().unwrap().rows, [5, 3, 6, 1, 2, 4]);
    let level = ColKind::Spec(1);
    browser.sort_by(level, false);
    assert_eq!(browser.view.as_ref().unwrap().rows, [4, 1, 6, 2, 5, 3]);
    browser.sort_by(ColKind::RowNumber, false);
    assert_eq!(browser.view.as_ref().unwrap().rows, [1, 2, 3, 4, 5, 6]);
}

#[test]
fn spec_edits_save_like_lua() {
    let fixture = Fixture::new("edit");
    let mut browser = fixture.browser();
    select_mods(&mut browser);
    assert!(browser.can_add_col());
    browser.resize_col(5, 230.0);
    assert_eq!(browser.view.as_ref().unwrap().sel_col, Some(5));
    browser.select_col(Some(0));
    browser.set_col_name("Renamed \"q\"\nline");
    browser.select_col(Some(1));
    browser.set_col_type(DataType::Float);
    browser.select_col(Some(3));
    browser.set_col_list(false);
    browser.select_col(Some(2));
    browser.set_col_ref_to("Stats");
    browser.set_col_enum_base("2");
    browser.set_col_width("12a3");
    browser.add_col();
    assert_eq!(browser.view.as_ref().unwrap().sel_col, Some(6));
    browser.move_col(0, 3);
    assert_eq!(browser.view.as_ref().unwrap().sel_col, Some(3));
    browser.select_col(Some(4));
    browser.delete_col();
    assert_eq!(browser.view.as_ref().unwrap().sel_col, None);
    assert!(browser.spec_dirty);
    browser.save_spec().unwrap();
    let rust = std::fs::read(fixture.dir.join("spec.lua")).unwrap();

    let loaded: Vec<String> = browser.store.as_ref().unwrap().tables.iter().map(|t| t.name.clone()).collect();
    let oracle = Oracle::boot(&Oracle::repo_root()).unwrap();
    let lua_out = fixture.dir.join("spec_lua.lua");
    oracle.lua().globals().set("__loaded", loaded).unwrap();
    oracle.lua().globals().set("__in", SPEC).unwrap();
    oracle.lua().globals().set("__out", lua_out.to_string_lossy().to_string()).unwrap();
    oracle
        .exec(
            r#"
            local specs = loadstring(__in)()
            for _, name in ipairs(__loaded) do
                specs[name] = specs[name] or { }
            end
            local t = specs.mods
            t[6].width = 230
            t[1].name = 'Renamed "q"\nline'
            t[2].type = "Float"
            t[4].list = false
            t[3].refTo = "Stats"
            t[3].enumBase = tonumber("2") or 0
            t[3].width = math.max(tonumber("123") or 150, 20)
            table.insert(t, { name = "", type = "Int", list = false, refTo = "", width = 150 })
            table.insert(t, 4, table.remove(t, 1))
            table.remove(t, 5)
            local out = io.open(__out, "w")
            out:write("return ")
            writeLuaTable(out, specs, 1)
            out:close()
            "#,
        )
        .unwrap();
    let lua = std::fs::read(&lua_out).unwrap();
    assert_eq!(String::from_utf8_lossy(&rust), String::from_utf8_lossy(&lua));
}

/// `SpecDoc` reproduces `src/Export/spec.lua` (a file `writeLuaTable` wrote) byte for byte.
#[test]
fn spec_lua_round_trips() {
    let path = Oracle::repo_root().join("src/Export/spec.lua");
    let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
    let written = SpecDoc::parse(&text).unwrap().to_lua();
    if let Some((line, (a, b))) = written.lines().zip(text.lines()).enumerate().find(|(_, (a, b))| a != b) {
        panic!("line {}: wrote {a:?}, file has {b:?}", line + 1);
    }
    assert_eq!(written.len(), text.len());
}

/// The whole spec through Lua's writer and through `SpecDoc`, unchanged.
#[test]
fn spec_lua_saves_like_lua() {
    let root = Oracle::repo_root();
    let dir = std::env::temp_dir().join(format!("pob-export-spec-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (rust_out, lua_out) = (dir.join("rust.lua"), dir.join("lua.lua"));
    SpecDoc::load(&root.join("src/Export/spec.lua")).unwrap().save(&rust_out).unwrap();
    let oracle = Oracle::boot(&root).unwrap();
    oracle.lua().globals().set("__out", lua_out.to_string_lossy().to_string()).unwrap();
    oracle.exec(r#"local out = io.open(__out, "w") out:write("return ") writeLuaTable(out, dofile("Export/spec.lua"), 1) out:close()"#).unwrap();
    let same = std::fs::read(&rust_out).unwrap() == std::fs::read(&lua_out).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(same, "spec.lua saved differently from Lua's writeLuaTable");
}
