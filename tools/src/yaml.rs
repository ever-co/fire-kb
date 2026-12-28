//! YAML 1.2 to JSON values, with the line of every node.
//!
//! KB YAML is data a reviewer must be able to read where it applies, so anchors, aliases and tags
//! are refused, a mapping key may appear once, and a file holds exactly one document. Scalars are
//! resolved with the YAML 1.2 core schema: dates and `yes`/`no` stay strings.

use std::collections::BTreeMap;

use saphyr_parser::{Event, Parser, ScalarStyle};
use serde_json::{Map, Number, Value};

/// JSON pointer → 1-based line in the source text.
#[derive(Debug, Clone, Default)]
pub struct LineMap {
    lines: BTreeMap<String, usize>,
}

impl LineMap {
    pub fn insert(&mut self, pointer: String, line: usize) {
        self.lines.entry(pointer).or_insert(line);
    }

    /// The line of `pointer`, or of its nearest ancestor that has one.
    pub fn line(&self, pointer: &str) -> Option<usize> {
        let mut p = pointer;
        loop {
            if let Some(l) = self.lines.get(p) {
                return Some(*l);
            }
            p = &p[..p.rfind('/')?];
        }
    }

    /// Shift every line by `offset` (frontmatter starts below the `---` line).
    pub fn offset(mut self, offset: usize) -> Self {
        for v in self.lines.values_mut() {
            *v += offset;
        }
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YamlError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for YamlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// Escape one JSON pointer segment (RFC 6901).
pub fn escape_segment(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

enum Frame {
    Map {
        map: Map<String, Value>,
        pointer: String,
        key: Option<(String, usize)>,
    },
    Seq {
        items: Vec<Value>,
        pointer: String,
    },
}

/// Parse one YAML document into a JSON value and its line map. An empty file is `null`.
pub fn parse(text: &str) -> Result<(Value, LineMap), YamlError> {
    let mut parser = Parser::new_from_str(text);
    let mut stack: Vec<Frame> = Vec::new();
    let mut lines = LineMap::default();
    let mut root: Option<Value> = None;
    let mut documents = 0usize;

    loop {
        let (event, span) = match parser.next_event() {
            None => break,
            Some(Err(e)) => {
                return Err(YamlError {
                    line: e.marker().line(),
                    message: e.info().to_string(),
                });
            }
            Some(Ok(ev)) => ev,
        };
        let line = span.start.line().max(1);
        match event {
            Event::StreamStart | Event::Nothing | Event::DocumentEnd => {}
            Event::StreamEnd => break,
            Event::DocumentStart(_) => {
                documents += 1;
                if documents > 1 {
                    return Err(YamlError {
                        line,
                        message: "a KB file holds exactly one YAML document".into(),
                    });
                }
            }
            Event::Alias(_) => {
                return Err(YamlError {
                    line,
                    message: "aliases are not allowed in KB files; write the value out".into(),
                });
            }
            Event::Scalar(text, style, anchor, tag) => {
                refuse_anchor_tag(anchor, tag.is_some(), line)?;
                let value =
                    resolve_scalar(&text, style).map_err(|m| YamlError { line, message: m })?;
                // A scalar is either a mapping key or a value.
                if let Some(Frame::Map {
                    key, pointer, map, ..
                }) = stack.last_mut()
                    && key.is_none()
                {
                    let k = match &value {
                        Value::String(s) => s.clone(),
                        Value::Null => {
                            return Err(YamlError {
                                line,
                                message: "an empty mapping key".into(),
                            });
                        }
                        other => other.to_string(),
                    };
                    if map.contains_key(&k) {
                        return Err(YamlError {
                            line,
                            message: format!("duplicate key `{k}`"),
                        });
                    }
                    let child = format!("{pointer}/{}", escape_segment(&k));
                    lines.insert(child, line);
                    *key = Some((k, line));
                    continue;
                }
                place(&mut stack, &mut root, &mut lines, value, line)?;
            }
            Event::SequenceStart(anchor, tag) => {
                refuse_anchor_tag(anchor, tag.is_some(), line)?;
                let pointer = child_pointer(&stack);
                lines.insert(pointer.clone(), line);
                stack.push(Frame::Seq {
                    items: Vec::new(),
                    pointer,
                });
            }
            Event::MappingStart(anchor, tag) => {
                refuse_anchor_tag(anchor, tag.is_some(), line)?;
                let pointer = child_pointer(&stack);
                lines.insert(pointer.clone(), line);
                stack.push(Frame::Map {
                    map: Map::new(),
                    pointer,
                    key: None,
                });
            }
            Event::SequenceEnd => {
                let Some(Frame::Seq { items, .. }) = stack.pop() else {
                    return Err(YamlError {
                        line,
                        message: "unbalanced sequence".into(),
                    });
                };
                place(&mut stack, &mut root, &mut lines, Value::Array(items), line)?;
            }
            Event::MappingEnd => {
                let Some(Frame::Map { map, .. }) = stack.pop() else {
                    return Err(YamlError {
                        line,
                        message: "unbalanced mapping".into(),
                    });
                };
                place(&mut stack, &mut root, &mut lines, Value::Object(map), line)?;
            }
        }
    }
    lines.insert(String::new(), 1);
    Ok((root.unwrap_or(Value::Null), lines))
}

fn refuse_anchor_tag(anchor: usize, tagged: bool, line: usize) -> Result<(), YamlError> {
    if anchor != 0 {
        return Err(YamlError {
            line,
            message: "anchors are not allowed in KB files; write the value out".into(),
        });
    }
    if tagged {
        return Err(YamlError {
            line,
            message: "YAML tags are not allowed in KB files".into(),
        });
    }
    Ok(())
}

/// The pointer of the node about to start inside the current top frame.
fn child_pointer(stack: &[Frame]) -> String {
    match stack.last() {
        None => String::new(),
        Some(Frame::Map { pointer, key, .. }) => match key {
            Some((k, _)) => format!("{pointer}/{}", escape_segment(k)),
            None => format!("{pointer}/?"),
        },
        Some(Frame::Seq { items, pointer }) => format!("{pointer}/{}", items.len()),
    }
}

fn place(
    stack: &mut [Frame],
    root: &mut Option<Value>,
    lines: &mut LineMap,
    value: Value,
    line: usize,
) -> Result<(), YamlError> {
    match stack.last_mut() {
        None => {
            *root = Some(value);
        }
        Some(Frame::Map { map, key, .. }) => {
            let Some((k, _)) = key.take() else {
                return Err(YamlError {
                    line,
                    message: "a mapping key must be a plain value".into(),
                });
            };
            map.insert(k, value);
        }
        Some(Frame::Seq { items, pointer }) => {
            lines.insert(format!("{pointer}/{}", items.len()), line);
            items.push(value);
        }
    }
    Ok(())
}

/// Resolve a scalar with the YAML 1.2 core schema. Quoted and block scalars are strings.
fn resolve_scalar(text: &str, style: ScalarStyle) -> Result<Value, String> {
    if style != ScalarStyle::Plain {
        return Ok(Value::String(text.to_string()));
    }
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Ok(Value::Null),
        "true" | "True" | "TRUE" => return Ok(Value::Bool(true)),
        "false" | "False" | "FALSE" => return Ok(Value::Bool(false)),
        _ => {}
    }
    if is_decimal_int(text) {
        // Digits beyond i64 (an all-digit hash, say) cannot be a KB number: keep the text.
        return Ok(text
            .parse::<i64>()
            .map(|n| Value::Number(n.into()))
            .unwrap_or_else(|_| Value::String(text.to_string())));
    }
    if let Some(oct) = text.strip_prefix("0o")
        && !oct.is_empty()
        && oct.bytes().all(|b| (b'0'..=b'7').contains(&b))
    {
        return i64::from_str_radix(oct, 8)
            .map(|n| Value::Number(n.into()))
            .map_err(|_| format!("integer `{text}` is out of range"));
    }
    if let Some(hex) = text.strip_prefix("0x")
        && !hex.is_empty()
        && hex.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return i64::from_str_radix(hex, 16)
            .map(|n| Value::Number(n.into()))
            .map_err(|_| format!("integer `{text}` is out of range"));
    }
    if is_float(text) {
        let f: f64 = text
            .parse()
            .map_err(|_| format!("number `{text}` is not valid"))?;
        return Number::from_f64(f)
            .map(Value::Number)
            .ok_or_else(|| format!("number `{text}` is not finite"));
    }
    let lower = text.to_ascii_lowercase();
    if matches!(lower.as_str(), ".inf" | "+.inf" | "-.inf" | ".nan") {
        return Err(format!("`{text}` is not allowed: KB numbers are finite"));
    }
    Ok(Value::String(text.to_string()))
}

fn is_decimal_int(s: &str) -> bool {
    let digits = s.strip_prefix(['-', '+']).unwrap_or(s);
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn is_float(s: &str) -> bool {
    // [-+]? ( \.[0-9]+ | [0-9]+ ( \.[0-9]* )? ) ( [eE] [-+]? [0-9]+ )?
    let b = s.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let int_start = i;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
    }
    let int_digits = i - int_start;
    let mut frac_digits = 0;
    if i < b.len() && b[i] == b'.' {
        i += 1;
        let fs = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        frac_digits = i - fs;
        if int_digits == 0 && frac_digits == 0 {
            return false;
        }
    } else if int_digits == 0 {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
            i += 1;
        }
        let es = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == es {
            return false;
        }
    }
    i == b.len() && (int_digits > 0 || frac_digits > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn scalars_follow_yaml_1_2() {
        let (v, _) =
            parse("a: 2026-11-11\nb: yes\nc: off\nd: 580.0\ne: \"580.0\"\nf: ~\ng: 12\nh: 0x10\n")
                .unwrap();
        assert_eq!(
            v,
            json!({"a": "2026-11-11", "b": "yes", "c": "off", "d": 580.0, "e": "580.0", "f": null, "g": 12, "h": 16})
        );
    }

    #[test]
    fn lines_are_recorded_per_pointer() {
        let text = "id: x\nvariants:\n  - id: a\n    steps:\n      - { id: s, kind: fetch }\n";
        let (_, lines) = parse(text).unwrap();
        assert_eq!(lines.line("/id"), Some(1));
        assert_eq!(lines.line("/variants/0"), Some(3));
        assert_eq!(lines.line("/variants/0/steps/0/kind"), Some(5));
        assert_eq!(lines.line("/variants/0/steps/0/missing"), Some(5));
    }

    #[test]
    fn anchors_aliases_tags_and_duplicates_are_refused() {
        assert!(parse("a: &x 1\nb: *x\n").is_err());
        assert!(parse("a: !!str 1\n").is_err());
        assert!(parse("a: 1\na: 2\n").is_err());
        assert!(parse("a: 1\n---\nb: 2\n").is_err());
    }

    #[test]
    fn empty_is_null_and_flow_works() {
        assert_eq!(parse("").unwrap().0, Value::Null);
        assert_eq!(parse("[1, {a: b}]").unwrap().0, json!([1, {"a": "b"}]));
    }
}
