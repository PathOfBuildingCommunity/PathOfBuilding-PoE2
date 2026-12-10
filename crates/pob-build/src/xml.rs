//! The minimal XML reader/writer PoB uses for build files (`runtime/lua/xml.lua`).
//!
//! It is deliberately not a conforming XML parser: whitespace around text is
//! trimmed, only five entities are known (others decode to nothing), comments are
//! stripped before parsing and processing instructions are ignored. Reproducing
//! those quirks keeps files written by either implementation readable by the other.

use std::collections::BTreeMap;
use std::fmt;

use pob_lua_pattern::{Capture, Repl, try_gsub, try_match};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XmlNode {
    pub elem: String,
    pub attrib: BTreeMap<String, String>,
    pub children: Vec<XmlChild>,
    /// Set by the parser for `<x/>` and for elements closed without children.
    pub empty: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum XmlChild {
    Node(XmlNode),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XmlError(pub String);

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for XmlError {}

impl XmlNode {
    pub fn new(elem: impl Into<String>) -> Self {
        Self { elem: elem.into(), ..Default::default() }
    }

    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrib.get(key).map(String::as_str)
    }

    /// Sets an attribute; `None` leaves it unset, like assigning `nil` in Lua.
    pub fn set_attr(&mut self, key: &str, value: Option<impl Into<String>>) {
        match value {
            Some(v) => self.attrib.insert(key.to_string(), v.into()),
            None => self.attrib.remove(key),
        };
    }

    /// `tonumber(node.attrib[key])`.
    pub fn attr_num(&self, key: &str) -> Option<f64> {
        self.attr(key).and_then(crate::lua::lua_tonumber)
    }

    pub fn with_attr(mut self, key: &str, value: impl Into<String>) -> Self {
        self.attrib.insert(key.to_string(), value.into());
        self
    }

    pub fn push(&mut self, node: XmlNode) {
        self.children.push(XmlChild::Node(node));
    }

    pub fn push_text(&mut self, text: impl Into<String>) {
        self.children.push(XmlChild::Text(text.into()));
    }

    /// Element children, skipping text (Lua's `ipairs` over a node, filtered to tables).
    pub fn nodes(&self) -> impl Iterator<Item = &XmlNode> {
        self.children.iter().filter_map(|c| match c {
            XmlChild::Node(n) => Some(n),
            XmlChild::Text(_) => None,
        })
    }

    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.children.iter().filter_map(|c| match c {
            XmlChild::Text(t) => Some(t.as_str()),
            XmlChild::Node(_) => None,
        })
    }

    /// `node[1]` when it is a string.
    pub fn first_text(&self) -> Option<&str> {
        match self.children.first() {
            Some(XmlChild::Text(t)) => Some(t),
            _ => None,
        }
    }
}

/// `xml.ParseXML`: the children of the document root.
pub fn parse(text: &str) -> Result<Vec<XmlChild>, XmlError> {
    let stripped = try_gsub(text.as_bytes(), b"<!%-%-.-%-%->", Repl::Str(""), None).map_err(pattern_err)?.0;
    let s = stripped.as_slice();
    let mut stack: Vec<XmlNode> = vec![XmlNode::default()];
    let mut i = 1usize;
    loop {
        if let Some(c) = try_match(s, br"^%s*([^<]-)%s*<!%[CDATA%[(.-)%]%]>()", i as i64).map_err(pattern_err)? {
            let (content, cdata) = (bytes(&c[0]), bytes(&c[1]));
            let top = stack.last_mut().expect("root");
            if has_non_space(content) {
                top.push_text(decode_content(content)?);
            }
            if has_non_space(cdata) {
                top.push_text(lossy(cdata));
            }
            i = c[2].position().expect("position capture");
            continue;
        }
        let Some(c) =
            try_match(s, br"^%s*([^<]-)%s*<([%?/]?)([%w:]+)(.-)([%?/]?)>()", i as i64).map_err(pattern_err)?
        else {
            break;
        };
        let (content, cs, elem, attrib, ce) =
            (bytes(&c[0]), bytes(&c[1]), lossy(bytes(&c[2])), bytes(&c[3]), bytes(&c[4]));
        if has_non_space(content) {
            stack.last_mut().expect("root").push_text(decode_content(content)?);
        }
        if cs == b"?" || ce == b"?" {
            // Processing instruction
        } else if ce == b"/" {
            let node = XmlNode { elem, attrib: parse_attribs(attrib)?, children: Vec::new(), empty: true };
            stack.last_mut().expect("root").push(node);
        } else if cs.is_empty() {
            stack.push(XmlNode { elem, attrib: parse_attribs(attrib)?, children: Vec::new(), empty: false });
        } else {
            if stack.len() == 1 {
                return Err(XmlError(format!("nothing to close with '{elem}'")));
            }
            let mut closed = stack.pop().expect("open element");
            if closed.elem != elem {
                return Err(XmlError(format!("trying to close <{}> with '{elem}'", closed.elem)));
            }
            if closed.children.is_empty() {
                closed.empty = true;
            }
            stack.last_mut().expect("root").push(closed);
        }
        i = c[5].position().expect("position capture");
    }
    if stack.len() > 1 {
        return Err(XmlError(format!("unclosed element '{}'", stack.last().expect("open element").elem)));
    }
    let mut root = stack.pop().expect("root");
    if let Some(c) = try_match(s, br"^%s*(.-)%s*$", i as i64).map_err(pattern_err)? {
        let content = bytes(&c[0]);
        if has_non_space(content) {
            root.push_text(decode_content(content)?);
        }
    }
    Ok(root.children)
}

/// `xml.ComposeXML` for a single root element.
pub fn compose(root: &XmlNode) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    compose_node(&mut out, root, 0);
    out
}

fn compose_node(out: &mut String, node: &XmlNode, lvl: usize) {
    push_indent(out, lvl);
    out.push('<');
    out.push_str(&node.elem);
    for (key, val) in &node.attrib {
        out.push(' ');
        out.push_str(key);
        out.push_str("=\"");
        out.push_str(&encode_content(val));
        out.push('"');
    }
    if node.children.is_empty() {
        out.push_str("/>\n");
        return;
    }
    out.push_str(">\n");
    for child in &node.children {
        match child {
            XmlChild::Node(n) => compose_node(out, n, lvl + 1),
            XmlChild::Text(t) => {
                push_indent(out, lvl + 1);
                out.push_str(&encode_content(t));
                out.push('\n');
            }
        }
    }
    push_indent(out, lvl);
    out.push_str("</");
    out.push_str(&node.elem);
    out.push_str(">\n");
}

fn push_indent(out: &mut String, lvl: usize) {
    for _ in 0..lvl {
        out.push('\t');
    }
}

fn parse_attribs(s: &[u8]) -> Result<BTreeMap<String, String>, XmlError> {
    let mut attrib = BTreeMap::new();
    let mut err = None;
    let mut record = |c: &pob_lua_pattern::Captures<'_>| {
        match decode_content(bytes(&c[2])) {
            Ok(v) => {
                attrib.insert(lossy(bytes(&c[0])), v);
            }
            Err(e) => err = Some(e),
        }
        None
    };
    try_gsub(s, br#"(%w+)=(["'])(.-)%2"#, Repl::Func(&mut record), None).map_err(pattern_err)?;
    match err {
        Some(e) => Err(e),
        None => Ok(attrib),
    }
}

fn decode_content(content: &[u8]) -> Result<String, XmlError> {
    let mut entity = |c: &pob_lua_pattern::Captures<'_>| {
        Some(
            match bytes(&c[0]) {
                b"lt" => "<",
                b"gt" => ">",
                b"amp" => "&",
                b"apos" => "'",
                b"quot" => "\"",
                _ => "",
            }
            .to_string(),
        )
    };
    let out = try_gsub(content, b"&(.-);", Repl::Func(&mut entity), None).map_err(pattern_err)?.0;
    Ok(lossy(&out))
}

fn encode_content(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&apos;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}

fn has_non_space(b: &[u8]) -> bool {
    b.iter().any(|c| !c.is_ascii_whitespace() && *c != 0x0b)
}

fn bytes<'s>(c: &Capture<'s>) -> &'s [u8] {
    c.as_bytes().unwrap_or_default()
}

fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn pattern_err(e: pob_lua_pattern::PatternError) -> XmlError {
    XmlError(e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let text = "<?xml version=\"1.0\"?>\n<!-- c --><Root a=\"1&amp;2\" b='x'>\n\t<Child/>\n\thello &lt;world&gt; &bogus;\n\t<E></E>\n</Root>";
        let doc = parse(text).unwrap();
        let XmlChild::Node(root) = &doc[0] else { panic!() };
        assert_eq!(root.attr("a"), Some("1&2"));
        assert_eq!(root.attr("b"), Some("x"));
        assert!(matches!(&root.children[1], XmlChild::Text(t) if t == "hello <world> "));
        let XmlChild::Node(e) = &root.children[2] else { panic!() };
        assert!(e.empty);
        let composed = compose(root);
        assert_eq!(
            composed,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Root a=\"1&amp;2\" b=\"x\">\n\t<Child/>\n\thello &lt;world&gt; \n\t<E/>\n</Root>\n"
        );
    }

    #[test]
    fn errors() {
        assert!(parse("<a></b>").is_err());
        assert!(parse("<a>").is_err());
        assert!(parse("</a>").is_err());
    }
}
