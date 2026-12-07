//! A line-preserving INI document. Comments, blank lines, ordering, line endings and keys it
//! does not know about are kept exactly as written; only the lines it is asked to change move.

#[derive(Debug, Clone)]
struct Line {
    text: String,
    /// The line terminator as found, empty for a final line without one.
    eol: String,
}

#[derive(Debug, Clone)]
pub struct IniDoc {
    lines: Vec<Line>,
    /// Used for lines this document adds, matching the rest of the file.
    newline: &'static str,
    bom: bool,
}

impl IniDoc {
    pub fn parse(text: &str) -> Self {
        let (bom, body) = match text.strip_prefix('\u{feff}') {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let lines = body
            .split_inclusive('\n')
            .map(|raw| {
                let text = raw.trim_end_matches(['\r', '\n']);
                Line {
                    text: text.to_string(),
                    eol: raw[text.len()..].to_string(),
                }
            })
            .collect();
        Self {
            lines,
            newline: if body.contains("\r\n") { "\r\n" } else { "\n" },
            bom,
        }
    }

    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if self.bom {
            out.push('\u{feff}');
        }
        for line in &self.lines {
            out.push_str(&line.text);
            out.push_str(&line.eol);
        }
        out
    }

    /// Sets a plain `key=value` entry. An existing entry keeps its place; the last one wins in
    /// Unreal, so that is the one changed. A new key goes at the end of its section, and a new
    /// section at the end of the file. Array-style keys (`+Key`, `-Key`) are never touched.
    pub fn set(&mut self, section: &str, key: &str, value: &str) {
        let entry = format!("{key}={value}");

        let Some(header) = self.lines.iter().position(|l| is_header(&l.text, section)) else {
            self.append_section(section, &entry);
            return;
        };
        let end = self.section_end(header);

        let existing = (header + 1..end)
            .rev()
            .find(|&i| key_of(&self.lines[i].text).is_some_and(|k| k.eq_ignore_ascii_case(key)));
        if let Some(index) = existing {
            self.lines[index].text = entry;
            return;
        }

        let at = self.after_last_entry(header, end);
        self.insert(at, entry);
    }

    /// The value of a plain `key=value` entry, trimmed. Unreal lets the last one win.
    pub fn get(&self, section: &str, key: &str) -> Option<String> {
        let header = self
            .lines
            .iter()
            .position(|l| is_header(&l.text, section))?;
        let end = self.section_end(header);
        self.lines[header + 1..end]
            .iter()
            .rev()
            .find(|l| key_of(&l.text).is_some_and(|k| k.eq_ignore_ascii_case(key)))
            .and_then(|l| l.text.split_once('='))
            .map(|(_, value)| value.trim().to_string())
    }

    /// Adds an array entry (`+Key=value`) at the end of its section, unless the same line is
    /// already there. Existing entries are never reordered or changed.
    pub fn add_array(&mut self, section: &str, key: &str, value: &str) {
        let entry = format!("+{key}={value}");
        let Some(header) = self.lines.iter().position(|l| is_header(&l.text, section)) else {
            self.append_section(section, &entry);
            return;
        };
        let end = self.section_end(header);
        if self.lines[header + 1..end]
            .iter()
            .any(|l| l.text.trim() == entry)
        {
            return;
        }
        let at = self.after_last_entry(header, end);
        self.insert(at, entry);
    }

    /// Removes every plain `key=value` line of a section. Returns whether any was removed.
    pub fn remove(&mut self, section: &str, key: &str) -> bool {
        let Some(header) = self.lines.iter().position(|l| is_header(&l.text, section)) else {
            return false;
        };
        let end = self.section_end(header);
        let before = self.lines.len();
        let mut index = 0;
        self.lines.retain(|line| {
            let here = index;
            index += 1;
            let inside = here > header && here < end;
            !(inside && key_of(&line.text).is_some_and(|k| k.eq_ignore_ascii_case(key)))
        });
        self.lines.len() != before
    }

    fn section_end(&self, header: usize) -> usize {
        self.lines[header + 1..]
            .iter()
            .position(|l| l.text.trim_start().starts_with('['))
            .map_or(self.lines.len(), |offset| header + 1 + offset)
    }

    /// After the last meaningful line, so a section's trailing blank lines stay trailing.
    fn after_last_entry(&self, header: usize, end: usize) -> usize {
        (header + 1..end)
            .rev()
            .find(|&i| !self.lines[i].text.trim().is_empty())
            .map_or(header + 1, |i| i + 1)
    }

    fn append_section(&mut self, section: &str, entry: &str) {
        self.ensure_final_newline();
        if self.lines.last().is_some_and(|l| !l.text.trim().is_empty()) {
            self.insert(self.lines.len(), String::new());
        }
        self.insert(self.lines.len(), format!("[{section}]"));
        self.insert(self.lines.len(), entry.to_string());
    }

    fn insert(&mut self, at: usize, text: String) {
        if at == self.lines.len() {
            self.ensure_final_newline();
        }
        self.lines.insert(
            at,
            Line {
                text,
                eol: self.newline.to_string(),
            },
        );
    }

    fn ensure_final_newline(&mut self) {
        if let Some(last) = self.lines.last_mut()
            && last.eol.is_empty()
        {
            last.eol = self.newline.to_string();
        }
    }
}

fn is_header(line: &str, section: &str) -> bool {
    line.trim()
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .is_some_and(|name| name.eq_ignore_ascii_case(section))
}

/// The key of a plain `key=value` line. Comments and array operators have none.
fn key_of(line: &str) -> Option<&str> {
    let line = line.trim_start();
    if line.starts_with([';', '+', '-', '.', '!', '[']) {
        return None;
    }
    line.split_once('=').map(|(key, _)| key.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "; engine settings\n[/Script/Engine.RendererSettings]\nr.A=1\n\n; keep me\nr.Shadow.Virtual.Enable=1\n+Array=(X=1)\n\n[Other]\nKeep=Yes\n";

    #[test]
    fn untouched_text_round_trips_exactly() {
        for text in [SAMPLE, "\u{feff}[A]\r\nk=v\r\n", "[A]\nk=v", ""] {
            assert_eq!(IniDoc::parse(text).to_text(), text);
        }
    }

    #[test]
    fn changes_an_existing_key_in_place() {
        let mut doc = IniDoc::parse(SAMPLE);
        doc.set("/Script/Engine.RendererSettings", "r.A", "0");
        assert_eq!(doc.to_text(), SAMPLE.replace("r.A=1", "r.A=0"));
    }

    #[test]
    fn adds_a_key_after_the_last_line_of_its_section() {
        let mut doc = IniDoc::parse(SAMPLE);
        doc.set("/Script/Engine.RendererSettings", "r.New", "True");
        assert_eq!(
            doc.to_text(),
            SAMPLE.replace("+Array=(X=1)\n", "+Array=(X=1)\nr.New=True\n")
        );
    }

    #[test]
    fn adds_a_missing_section_at_the_end() {
        let mut doc = IniDoc::parse("[A]\nk=v\n");
        doc.set("B", "x", "1");
        assert_eq!(doc.to_text(), "[A]\nk=v\n\n[B]\nx=1\n");
    }

    #[test]
    fn a_file_without_a_final_newline_is_handled() {
        let mut doc = IniDoc::parse("[A]\nk=v");
        doc.set("B", "x", "1");
        assert_eq!(doc.to_text(), "[A]\nk=v\n\n[B]\nx=1\n");
    }

    #[test]
    fn keeps_crlf_endings_and_the_byte_order_mark() {
        let mut doc = IniDoc::parse("\u{feff}[A]\r\nk=v\r\n");
        doc.set("A", "k", "w");
        doc.set("A", "n", "1");
        assert_eq!(doc.to_text(), "\u{feff}[A]\r\nk=w\r\nn=1\r\n");
    }

    #[test]
    fn matches_sections_and_keys_without_regard_to_case() {
        let mut doc = IniDoc::parse("[Sec]\nKey=1\n");
        doc.set("sec", "key", "2");
        assert_eq!(doc.to_text(), "[Sec]\nkey=2\n");
    }

    #[test]
    fn array_entries_and_comments_are_never_overwritten() {
        let mut doc = IniDoc::parse("[A]\n+k=1\n;k=2\n");
        doc.set("A", "k", "3");
        assert_eq!(doc.to_text(), "[A]\n+k=1\n;k=2\nk=3\n");
    }

    #[test]
    fn reads_the_last_plain_value_of_a_key() {
        let doc = IniDoc::parse("[A]\nk = 1\n+k=2\nK=3 \n[B]\nk=9\n");
        assert_eq!(doc.get("a", "k").as_deref(), Some("3"));
        assert_eq!(doc.get("B", "k").as_deref(), Some("9"));
        assert_eq!(doc.get("A", "missing"), None);
        assert_eq!(doc.get("C", "k"), None);
    }

    #[test]
    fn adds_an_array_entry_once() {
        let mut doc = IniDoc::parse("[A]\n+k=1\n\n[B]\nx=1\n");
        doc.add_array("A", "k", "2");
        doc.add_array("A", "k", "2");
        assert_eq!(doc.to_text(), "[A]\n+k=1\n+k=2\n\n[B]\nx=1\n");
        doc.add_array("C", "k", "3");
        assert!(doc.to_text().ends_with("\n[C]\n+k=3\n"));
    }

    #[test]
    fn removes_a_key_only_inside_its_section() {
        let mut doc = IniDoc::parse("[A]\nid=1\nkeep=1\n[B]\nid=2\n");
        assert!(doc.remove("A", "ID"));
        assert!(!doc.remove("A", "id"));
        assert_eq!(doc.to_text(), "[A]\nkeep=1\n[B]\nid=2\n");
    }

    #[test]
    fn the_last_duplicate_is_the_one_changed() {
        let mut doc = IniDoc::parse("[A]\nk=1\nk=2\n");
        doc.set("A", "k", "9");
        assert_eq!(doc.to_text(), "[A]\nk=1\nk=9\n");
    }
}
