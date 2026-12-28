//! Check 6: artifact pins. Every URL is https on an allowlisted download host and names an
//! immutable revision; images are pinned by digest on an allowlisted registry; files shipped in
//! the bundle match their size and hash. Offline only: the nightly re-download is a later task.

use regex::Regex;
use serde_json::Value;

use crate::findings::Findings;
use crate::index::Index;
use crate::repo::{Doc, Kb};

/// What a pin says about the consent its download needs (artifacts.schema.json).
pub const CONSENT_INPUTS: &[&str] = &["requires_acceptance", "gated", "restricted"];

#[derive(Debug)]
pub struct HostRule {
    pub host: String,
    pub role: String,
    pub patterns: Vec<Regex>,
}

/// The host rules of policy/hosts.yaml (invalid patterns are reported and skipped).
pub fn host_rules(kb: &Kb, findings: &mut Findings) -> Vec<HostRule> {
    let Some(doc) = kb.policy.get("hosts") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (i, h) in doc
        .value
        .get("hosts")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let host = h
            .get("host")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_ascii_lowercase();
        let role = h
            .get("role")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let mut patterns = Vec::new();
        for (j, p) in h
            .get("immutable_paths")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let p = p.as_str().unwrap_or("");
            match Regex::new(p) {
                Ok(r) if p.starts_with('^') => patterns.push(r),
                _ => findings.error(
                    "C06_HOST_RULE",
                    &doc.rel,
                    doc.line(&format!("/hosts/{i}/immutable_paths/{j}")),
                    format!("`{p}` is not an anchored regular expression"),
                ),
            }
        }
        out.push(HostRule {
            host,
            role,
            patterns,
        });
    }
    out
}

/// Split an https URL into (host, path). Refuses userinfo, ports, queries and fragments.
pub fn split_url(url: &str) -> Result<(String, String), String> {
    let rest = url
        .strip_prefix("https://")
        .ok_or("only https URLs are allowed")?;
    let end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..end];
    let path = &rest[end..];
    if authority.contains('@') {
        return Err("a URL may not carry user information".into());
    }
    if authority.contains(':') {
        return Err("a URL may not name a port".into());
    }
    if path.contains('?') || path.contains('#') {
        return Err("a URL may not carry a query or a fragment (they can move)".into());
    }
    if path.is_empty() || path == "/" {
        return Err("a URL must name a file".into());
    }
    Ok((authority.to_ascii_lowercase(), path.to_string()))
}

pub fn check(kb: &Kb, ix: &Index, findings: &mut Findings) {
    let rules = host_rules(kb, findings);
    for pin in ix.pins.values() {
        let doc: &Doc = pin.doc;
        let p = &pin.pointer;
        let id = pin.str("id").unwrap_or("");
        // What a person may have to agree to before a download is stated, never left out. A
        // reader takes an absent value as not known — it is not "no" — so a pin that leaves one
        // out makes every plan that downloads it say "not known" about something the author knew.
        if pin.is_download() {
            let unstated: Vec<&str> = CONSENT_INPUTS
                .iter()
                .copied()
                .filter(|key| pin.value.get(*key).is_none())
                .collect();
            if !unstated.is_empty() {
                findings.error(
                    "C06_PIN_NOT_STATED",
                    &doc.rel,
                    doc.line(p),
                    format!(
                        "`{id}` is downloaded and does not state {}: an absent value is read as not known, never as `false` or `none`",
                        unstated
                            .iter()
                            .map(|key| format!("`{key}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                );
            }
        }
        for (i, url) in pin
            .value
            .get("urls")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            let url = url.as_str().unwrap_or("");
            let ptr = format!("{p}/urls/{i}");
            match split_url(url) {
                Err(why) => findings.error(
                    "C06_MUTABLE_URL",
                    &doc.rel,
                    doc.line(&ptr),
                    format!("`{id}`: {why}"),
                ),
                Ok((host, path)) => match rules.iter().find(|r| r.host == host) {
                    None => findings.error(
                        "C06_HOST_NOT_ALLOWED",
                        &doc.rel,
                        doc.line(&ptr),
                        format!("`{id}`: host `{host}` is not in policy/hosts.yaml"),
                    ),
                    Some(r) if r.role != "download" => findings.error(
                        "C06_HOST_NOT_ALLOWED",
                        &doc.rel,
                        doc.line(&ptr),
                        format!(
                            "`{id}`: host `{host}` is a {} host, not a download host",
                            r.role
                        ),
                    ),
                    Some(r) => {
                        let moving = path.split('/').any(|s| s.eq_ignore_ascii_case("latest"));
                        if moving || !r.patterns.iter().any(|re| re.is_match(&path)) {
                            findings.error(
                                "C06_MUTABLE_URL",
                                &doc.rel,
                                doc.line(&ptr),
                                format!("`{id}`: the path does not name an immutable revision accepted for `{host}`"),
                            );
                        }
                    }
                },
            }
        }
        if let Some(image) = pin.str("image") {
            let registry = image.split('/').next().unwrap_or("").to_ascii_lowercase();
            let ok = rules
                .iter()
                .any(|r| r.host == registry && r.role == "registry");
            if !ok {
                findings.error(
                    "C06_HOST_NOT_ALLOWED",
                    &doc.rel,
                    doc.line(&format!("{p}/image")),
                    format!(
                        "`{id}`: registry `{registry}` is not a registry host in policy/hosts.yaml"
                    ),
                );
            }
            let digest = image.rsplit("@sha256:").next().unwrap_or("");
            if pin.str("sha256").is_some_and(|h| h != digest) {
                findings.error(
                    "C06_PIN_INCOMPLETE",
                    &doc.rel,
                    doc.line(&format!("{p}/sha256")),
                    format!("`{id}`: sha256 must equal the image digest"),
                );
            }
        }
        if let Some(f) = pin.str("kb_file")
            && let Ok(bytes) = std::fs::read(kb.disk(f))
        {
            {
                let bytes = if kb.binary_files.contains(f) {
                    bytes
                } else {
                    crate::util::normalise_text(&String::from_utf8_lossy(&bytes)).into_bytes()
                };
                if pin.bytes() != bytes.len() as u64
                    || pin.str("sha256") != Some(crate::util::sha256_hex(&bytes).as_str())
                {
                    findings.error(
                        "C06_KB_FILE_HASH",
                        &doc.rel,
                        doc.line(p),
                        format!(
                            "`{id}`: bytes or sha256 do not match {f} ({} bytes, sha256 {})",
                            bytes.len(),
                            crate::util::sha256_hex(&bytes)
                        ),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        assert_eq!(
            split_url("https://Example.org/a/b").unwrap(),
            ("example.org".into(), "/a/b".into())
        );
        assert!(split_url("http://example.org/a").is_err());
        assert!(split_url("https://u@example.org/a").is_err());
        assert!(split_url("https://example.org:8443/a").is_err());
        assert!(split_url("https://example.org/a?ref=main").is_err());
        assert!(split_url("https://example.org").is_err());
    }
}
