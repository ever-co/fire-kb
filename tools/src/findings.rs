//! Findings: what `kb validate` reports. Every finding has a stable code, a file, a line where
//! one is known, and a plain message.

use serde_json::{Value, json};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Notice,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Notice => "notice",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Finding {
    pub file: String,
    pub line: Option<usize>,
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
}

impl Finding {
    pub fn error(
        code: &'static str,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: file.to_string(),
            line,
            severity: Severity::Error,
            code,
            message: message.into(),
        }
    }

    pub fn warning(
        code: &'static str,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: file.to_string(),
            line,
            severity: Severity::Warning,
            code,
            message: message.into(),
        }
    }

    pub fn notice(
        code: &'static str,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: file.to_string(),
            line,
            severity: Severity::Notice,
            code,
            message: message.into(),
        }
    }

    pub fn location(&self) -> String {
        match self.line {
            Some(l) if !self.file.is_empty() => format!("{}:{l}", self.file),
            _ if !self.file.is_empty() => self.file.clone(),
            _ => "-".to_string(),
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "severity": self.severity.as_str(),
            "code": self.code,
            "file": self.file,
            "line": self.line,
            "message": self.message,
        })
    }
}

/// Collects findings, dropping exact duplicates.
#[derive(Debug, Default)]
pub struct Findings {
    items: Vec<Finding>,
}

impl Findings {
    pub fn push(&mut self, f: Finding) {
        if !self.items.contains(&f) {
            self.items.push(f);
        }
    }

    pub fn error(
        &mut self,
        code: &'static str,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) {
        self.push(Finding::error(code, file, line, message));
    }

    pub fn warning(
        &mut self,
        code: &'static str,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) {
        self.push(Finding::warning(code, file, line, message));
    }

    pub fn notice(
        &mut self,
        code: &'static str,
        file: &str,
        line: Option<usize>,
        message: impl Into<String>,
    ) {
        self.push(Finding::notice(code, file, line, message));
    }

    pub fn extend(&mut self, other: impl IntoIterator<Item = Finding>) {
        for f in other {
            self.push(f);
        }
    }

    pub fn errors(&self) -> usize {
        self.items
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count()
    }

    pub fn warnings(&self) -> usize {
        self.items
            .iter()
            .filter(|f| f.severity == Severity::Warning)
            .count()
    }

    pub fn has_code(&self, code: &str) -> bool {
        self.items.iter().any(|f| f.code == code)
    }

    /// Sorted: by file, line, severity, code, message.
    pub fn sorted(&self) -> Vec<Finding> {
        let mut v = self.items.clone();
        v.sort_by(|a, b| {
            (
                a.file.as_str(),
                a.line.unwrap_or(0),
                a.severity,
                a.code,
                a.message.as_str(),
            )
                .cmp(&(
                    b.file.as_str(),
                    b.line.unwrap_or(0),
                    b.severity,
                    b.code,
                    b.message.as_str(),
                ))
        });
        v
    }

    pub fn iter(&self) -> impl Iterator<Item = &Finding> {
        self.items.iter()
    }

    /// Keep only the findings `keep` says yes to.
    pub fn retain(&mut self, keep: impl Fn(&Finding) -> bool) {
        self.items.retain(|f| keep(f));
    }

    /// Rewrite every finding in place (used to withhold confidential terms).
    pub fn rewrite(&mut self, f: impl Fn(&mut Finding)) {
        for item in &mut self.items {
            f(item);
        }
    }
}
