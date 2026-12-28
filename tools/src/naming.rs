//! The naming rule (check 9): a confidential deny-list of terms that must never appear.
//!
//! Self-contained so the product repository's CI can reuse it. The list lives outside the
//! repository. Its format:
//!
//! - UTF-8 text, one entry per line; blank lines and lines starting with `#` are ignored;
//!   surrounding whitespace is trimmed.
//! - A plain entry matches case-insensitively as a whole word: the character before and after the
//!   match is not a Unicode letter, digit or `_`. An entry may contain spaces, dots, slashes or
//!   hyphens and then matches as that exact sequence, with the word boundary at its two ends.
//! - `cs:<entry>` matches case-sensitively as a whole word.
//! - `re:<regex>` is a regular expression (Rust `regex` syntax), used as written.
//!
//! A hit reports where it is, never what matched: the list is confidential and CI logs must not
//! reveal it.

use regex::{Regex, RegexBuilder};

/// The code every naming finding carries.
pub const CODE: &str = "C09_NAMING";

#[derive(Debug)]
enum Matcher {
    /// Whole-word match of an escaped literal (case-insensitive or not).
    Word(Regex),
    /// A raw regular expression.
    Raw(Regex),
}

#[derive(Debug)]
pub struct DenyList {
    entries: Vec<Matcher>,
}

/// A problem with the list itself. It names the list line, never the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "deny-list line {}: {}", self.line, self.message)
    }
}

impl DenyList {
    pub fn parse(text: &str) -> Result<DenyList, ListError> {
        let mut entries = Vec::new();
        for (i, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let err = |message: &str| ListError {
                line: i + 1,
                message: message.to_string(),
            };
            let m = if let Some(re) = line.strip_prefix("re:") {
                if re.is_empty() {
                    return Err(err("empty regular expression"));
                }
                let r = Regex::new(re).map_err(|_| err("not a valid regular expression"))?;
                Matcher::Raw(r)
            } else if let Some(term) = line.strip_prefix("cs:") {
                let term = term.trim();
                if term.is_empty() {
                    return Err(err("empty entry"));
                }
                Matcher::Word(
                    Regex::new(&regex::escape(term)).map_err(|_| err("entry does not compile"))?,
                )
            } else {
                Matcher::Word(
                    RegexBuilder::new(&regex::escape(line))
                        .case_insensitive(true)
                        .build()
                        .map_err(|_| err("entry does not compile"))?,
                )
            };
            entries.push(m);
        }
        Ok(DenyList { entries })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Does `text` (one line, or a file name) contain a deny-listed term?
    pub fn hits(&self, text: &str) -> bool {
        self.entries.iter().any(|m| match m {
            Matcher::Raw(r) => r.is_match(text),
            Matcher::Word(r) => word_match(r, text),
        })
    }

    /// Where every deny-listed term stands in `text`, as byte ranges; two entries may overlap.
    pub fn spans(&self, text: &str) -> Vec<std::ops::Range<usize>> {
        self.entries
            .iter()
            .flat_map(|m| match m {
                Matcher::Raw(r) => r.find_iter(text).map(|m| m.range()).collect(),
                Matcher::Word(r) => word_spans(r, text),
            })
            .collect()
    }

    /// The 1-based lines of `text` that contain a deny-listed term.
    pub fn scan(&self, text: &str) -> Vec<usize> {
        text.lines()
            .enumerate()
            .filter(|(_, l)| self.hits(l))
            .map(|(i, _)| i + 1)
            .collect()
    }

    /// `rel` (a `/`-separated path under `root`) with every segment that holds a deny-listed term
    /// replaced by `<withheld:N>`, N being the segment's 1-based position among its parent's
    /// entries sorted by name, so an author can still find it (`ls | sed -n Np`).
    pub fn redact_path(&self, root: &std::path::Path, rel: &str) -> String {
        let segs: Vec<&str> = rel.split('/').collect();
        let mut out = Vec::with_capacity(segs.len());
        for (i, seg) in segs.iter().enumerate() {
            if !self.hits(seg) {
                out.push((*seg).to_string());
                continue;
            }
            let parent = root.join(segs[..i].join("/"));
            let position = std::fs::read_dir(&parent).ok().and_then(|rd| {
                let mut names: Vec<String> = rd
                    .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string()))
                    .collect();
                names.sort();
                names.iter().position(|n| n == seg).map(|p| p + 1)
            });
            out.push(match position {
                Some(n) => format!("<withheld:{n}>"),
                None => "<withheld>".to_string(),
            });
        }
        out.join("/")
    }

    /// `text` unchanged, or a placeholder when it quotes a deny-listed term.
    pub fn redact_text(&self, text: &str) -> String {
        if text.lines().any(|l| self.hits(l)) {
            "(withheld: this text quotes a deny-listed term)".to_string()
        } else {
            text.to_string()
        }
    }
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_match(r: &Regex, text: &str) -> bool {
    next_word(r, text, 0).is_some()
}

/// Every match of `r` as a whole word, overlapping ones too.
fn word_spans(r: &Regex, text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    while let Some(span) = next_word(r, text, start) {
        start = span.start + text[span.start..].chars().next().map_or(1, char::len_utf8);
        out.push(span);
    }
    out
}

/// The first match of `r` in `text` from `start` on whose neighbours are not word characters.
/// Overlapping candidates are tried one character further on, so a failed boundary does not hide
/// a later real hit.
fn next_word(r: &Regex, text: &str, mut start: usize) -> Option<std::ops::Range<usize>> {
    while start <= text.len() {
        let m = r.find_at(text, start)?;
        let before_ok = text[..m.start()]
            .chars()
            .next_back()
            .is_none_or(|c| !is_word_char(c));
        let after_ok = text[m.end()..]
            .chars()
            .next()
            .is_none_or(|c| !is_word_char(c));
        let first_is_word = text[m.start()..].chars().next().is_some_and(is_word_char);
        let last_is_word = text[..m.end()]
            .chars()
            .next_back()
            .is_some_and(is_word_char);
        // The boundary applies where the entry itself starts or ends with a word character.
        if (before_ok || !first_is_word) && (after_ok || !last_is_word) && m.end() > m.start() {
            return Some(m.range());
        }
        // Advance one character past the start of this candidate.
        let step = text[m.start()..].chars().next().map_or(1, char::len_utf8);
        start = m.start() + step;
    }
    None
}

/// A built-in self-test with a throw-away list, proving the three entry kinds.
pub fn self_test() -> Result<(), String> {
    let list = DenyList::parse(
        "# throw-away list for the self-test\n\nplainterm\n cs:CaseTerm \nre:ab+c[0-9]\nexample.org/sub-path\n",
    )
    .map_err(|e| e.to_string())?;
    let cases: &[(&str, bool)] = &[
        ("a PlainTerm here", true),
        ("plaintermx", false),
        ("xplainterm", false),
        ("_plainterm", false),
        ("(plainterm)", true),
        ("plain-term", false),
        ("ÄplaintermÖ", false),
        ("CaseTerm.", true),
        ("caseterm", false),
        ("abbbc7", true),
        ("zabc9z", true),
        ("abc", false),
        ("see example.org/sub-path now", true),
        ("see EXAMPLE.ORG/SUB-PATH", true),
        ("see example.org/sub-pathx", false),
        ("nothing to see", false),
    ];
    for (text, want) in cases {
        if list.hits(text) != *want {
            return Err(format!("self-test case {:?} expected {want}", text));
        }
    }
    if list.scan("ok\nplainterm\nok\nCaseTerm\n") != vec![2, 4] {
        return Err("self-test: line numbers are wrong".into());
    }
    if DenyList::parse("re:(").is_ok() {
        return Err("self-test: an invalid regular expression was accepted".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_entry_kinds() {
        self_test().unwrap();
    }

    #[test]
    fn list_errors_never_echo_the_entry() {
        let e = DenyList::parse("secretword\nre:([unclosed\n").unwrap_err();
        assert_eq!(e.line, 2);
        assert!(!e.to_string().contains("unclosed"));
    }

    #[test]
    fn entries_with_punctuation_at_the_edges() {
        let l = DenyList::parse(".hidden-thing\n").unwrap();
        assert!(l.hits("a.hidden-thing b"));
        assert!(l.hits("x.hidden-thing"));
        assert!(!l.hits(".hidden-thingy"));
    }
}
