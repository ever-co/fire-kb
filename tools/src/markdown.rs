//! Markdown articles: the YAML frontmatter, and the body split at its H2 sections.

/// An article file split into its frontmatter and its body.
#[derive(Debug, Clone)]
pub struct Split<'a> {
    pub frontmatter: &'a str,
    /// Line of the first frontmatter line (the line after the opening `---`).
    pub frontmatter_line: usize,
    pub body: &'a str,
    /// Line of the first body line.
    pub body_line: usize,
}

/// Split `text` (LF line endings) at the `---` fences. `None` when the file has no frontmatter.
pub fn split_frontmatter(text: &str) -> Option<Split<'_>> {
    let rest = text.strip_prefix("---\n")?;
    let mut offset = 0usize;
    for (line, l) in (2usize..).zip(rest.split_inclusive('\n')) {
        let trimmed = l.trim_end_matches('\n');
        if trimmed == "---" || trimmed == "..." {
            let frontmatter = &rest[..offset];
            let body = &rest[offset + l.len()..];
            return Some(Split {
                frontmatter,
                frontmatter_line: 2,
                body,
                body_line: line + 1,
            });
        }
        offset += l.len();
    }
    None
}

/// One H2 section of an article body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub heading: String,
    pub anchor: String,
    pub text: String,
    /// Line of the `## ` heading in the file.
    pub line: usize,
}

/// Something in the body outside the section structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyIssue {
    /// Non-blank text before the first H2 (line).
    TextBeforeFirstSection(usize),
    /// An H1 heading in the body (line); the title lives in the frontmatter.
    H1InBody(usize),
    /// A fenced code block in a shell language (line, language).
    CommandBlock(usize, String),
}

const SHELL_LANGS: &[&str] = &[
    "sh",
    "bash",
    "zsh",
    "shell",
    "console",
    "powershell",
    "pwsh",
    "ps1",
    "ps",
    "cmd",
    "bat",
    "fish",
    "shell-session",
    "terminal",
];

/// Split the body at its H2 headings. Fenced code blocks are skipped when looking for headings.
pub fn sections(body: &str, body_line: usize) -> (Vec<Section>, Vec<BodyIssue>) {
    let mut out: Vec<Section> = Vec::new();
    let mut issues = Vec::new();
    let mut current: Option<(String, usize, Vec<&str>)> = None;
    let mut fence: Option<String> = None;
    for (i, line) in body.split('\n').enumerate() {
        let n = body_line + i;
        let trimmed = line.trim_start();
        if let Some(f) = &fence {
            if trimmed.starts_with(f.as_str())
                && trimmed
                    .trim_start_matches(f.chars().next().unwrap_or('`'))
                    .trim()
                    .is_empty()
            {
                fence = None;
            }
            if let Some((_, _, lines)) = current.as_mut() {
                lines.push(line);
            }
            continue;
        }
        if let Some(marker) = fence_marker(trimmed) {
            let lang = trimmed[marker.len()..]
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if SHELL_LANGS.contains(&lang.as_str()) {
                issues.push(BodyIssue::CommandBlock(n, lang));
            }
            fence = Some(marker);
            if let Some((_, _, lines)) = current.as_mut() {
                lines.push(line);
            } else {
                issues.push(BodyIssue::TextBeforeFirstSection(n));
            }
            continue;
        }
        if let Some(h) = line.strip_prefix("## ") {
            if let Some((heading, l, lines)) = current.take() {
                out.push(make_section(heading, l, &lines));
            }
            let heading = h.trim().trim_end_matches('#').trim().to_string();
            current = Some((heading, n, Vec::new()));
            continue;
        }
        if line.starts_with("# ") || line == "#" {
            issues.push(BodyIssue::H1InBody(n));
            continue;
        }
        match current.as_mut() {
            Some((_, _, lines)) => lines.push(line),
            None => {
                if !line.trim().is_empty() {
                    issues.push(BodyIssue::TextBeforeFirstSection(n));
                }
            }
        }
    }
    if let Some((heading, l, lines)) = current.take() {
        out.push(make_section(heading, l, &lines));
    }
    // Report text before the first section once.
    let mut seen_before = false;
    issues.retain(|i| match i {
        BodyIssue::TextBeforeFirstSection(_) => !std::mem::replace(&mut seen_before, true),
        _ => true,
    });
    (out, issues)
}

fn fence_marker(trimmed: &str) -> Option<String> {
    for c in ['`', '~'] {
        let count = trimmed.chars().take_while(|x| *x == c).count();
        if count >= 3 {
            return Some(std::iter::repeat_n(c, count).collect());
        }
    }
    None
}

fn make_section(heading: String, line: usize, lines: &[&str]) -> Section {
    let mut start = 0;
    let mut end = lines.len();
    while start < end && lines[start].trim().is_empty() {
        start += 1;
    }
    while end > start && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    let text = lines[start..end]
        .iter()
        .map(|l| l.trim_end())
        .collect::<Vec<_>>()
        .join("\n");
    Section {
        anchor: anchor(&heading),
        heading,
        text,
        line,
    }
}

/// A stable anchor for a heading: lower-case ASCII letters and digits joined by hyphens.
pub fn anchor(heading: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in heading.chars() {
        if c.is_ascii_alphanumeric() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
            dash = false;
        } else {
            dash = true;
        }
    }
    if out.is_empty() {
        "section".to_string()
    } else {
        out
    }
}

/// The deterministic token estimate of the KB: ceil(Unicode scalar values / 4).
pub fn tokens(text: &str) -> u64 {
    (text.chars().count() as u64).div_ceil(4)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_frontmatter_and_sections() {
        let text = "---\nid: engine.example\n---\n\n## When to use\n\nAlways here.\n\n```yaml\n## not a heading\n```\n\n## Limits\nNone.\n";
        let s = split_frontmatter(text).unwrap();
        assert_eq!(s.frontmatter, "id: engine.example\n");
        assert_eq!(s.body_line, 4);
        let (secs, issues) = sections(s.body, s.body_line);
        assert!(issues.is_empty(), "{issues:?}");
        assert_eq!(secs.len(), 2);
        assert_eq!(secs[0].heading, "When to use");
        assert_eq!(secs[0].anchor, "when-to-use");
        assert_eq!(secs[0].line, 5);
        assert!(secs[0].text.contains("## not a heading"));
        assert_eq!(secs[1].text, "None.");
    }

    #[test]
    fn reports_lead_text_h1_and_shell_blocks() {
        let body = "Intro.\n# Title\n## Notes\n```bash\nrm -rf /\n```\n";
        let (_, issues) = sections(body, 10);
        assert_eq!(
            issues,
            vec![
                BodyIssue::TextBeforeFirstSection(10),
                BodyIssue::H1InBody(11),
                BodyIssue::CommandBlock(13, "bash".into())
            ]
        );
    }

    #[test]
    fn token_estimate() {
        assert_eq!(tokens(""), 0);
        assert_eq!(tokens("abcd"), 1);
        assert_eq!(tokens("abcde"), 2);
    }

    #[test]
    fn no_frontmatter() {
        assert!(split_frontmatter("# Title\n").is_none());
        assert!(split_frontmatter("---\nid: x\n").is_none());
    }
}
