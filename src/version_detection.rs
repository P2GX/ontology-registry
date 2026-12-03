//! # Version Normalisation and Detection
//!
//! Helpers that turn the many ways ontologies advertise their version into a short,
//! file-name-safe label such as `2024-01-15` or `2.0.11`.
//!
//! * [`sanitize_version`] cleans a free-text version string, e.g. one reported by a metadata
//!   provider (`"Version Release: 0.5.8"` → `"0.5.8"`, `"releases/2024-01-15"` → `"2024-01-15"`).
//! * [`detect_version`] reads the header of a downloaded OBO, OWL or OBO Graph JSON file and
//!   extracts its version from `data-version:`, `owl:versionIRI`, the JSON `meta.version` or
//!   `owl:versionInfo`.

/// How many bytes from the start of a file [`detect_version`] is expected to look at.
pub const VERSION_HEADER_BYTES: usize = 1024 * 1024;

const RESERVED: [&str; 7] = ["latest", "unknown", "dev", "none", "null", "n/a", "current"];

fn is_safe_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')
}

/// Finds the first `YYYY-MM-DD` date in `s`.
fn find_date(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.len() < 10 {
        return None;
    }
    (0..=b.len() - 10).find_map(|i| {
        let w = &b[i..i + 10];
        let digits = [0, 1, 2, 3, 5, 6, 8, 9];
        let shape = w[4] == b'-' && w[7] == b'-' && digits.iter().all(|&j| w[j].is_ascii_digit());
        let bounded_left = i == 0 || !b[i - 1].is_ascii_digit();
        let bounded_right = i + 10 == b.len() || !b[i + 10].is_ascii_digit();
        (shape && bounded_left && bounded_right).then(|| s[i..i + 10].to_string())
    })
}

/// Finds an OBO 1.2 style `DD:MM:YYYY` date (as in `date: 05:02:2021 13:48`) and returns
/// it as `YYYY-MM-DD`.
fn find_obo_date(s: &str) -> Option<String> {
    let b = s.as_bytes();
    if b.len() < 10 {
        return None;
    }
    (0..=b.len() - 10).find_map(|i| {
        let w = &b[i..i + 10];
        let digits = [0, 1, 3, 4, 6, 7, 8, 9];
        let shape = w[2] == b':' && w[5] == b':' && digits.iter().all(|&j| w[j].is_ascii_digit());
        let bounded_left = i == 0 || !b[i - 1].is_ascii_digit();
        let bounded_right = i + 10 == b.len() || !b[i + 10].is_ascii_digit();
        if !(shape && bounded_left && bounded_right) {
            return None;
        }
        let (day, month, year) = (&s[i..i + 2], &s[i + 3..i + 5], &s[i + 6..i + 10]);
        let valid =
            matches!(month.parse::<u8>(), Ok(1..=12)) && matches!(day.parse::<u8>(), Ok(1..=31));
        valid.then(|| format!("{year}-{month}-{day}"))
    })
}

/// Finds the first dotted numeric version (`1.2`, `2.0.11`, …) in `s`.
fn find_dotted_version(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
            let start = i;
            let mut end = i;
            let mut dots = 0;
            while end < b.len() && (b[end].is_ascii_digit() || b[end] == b'.') {
                if b[end] == b'.' {
                    dots += 1;
                }
                end += 1;
            }
            let candidate = s[start..end].trim_end_matches('.');
            if dots > 0 && candidate.contains('.') {
                return Some(candidate.to_string());
            }
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    None
}

/// Extracts a version from a version IRI such as
/// `http://purl.obolibrary.org/obo/hp/releases/2024-01-15/hp.owl`.
fn version_from_iri(iri: &str) -> Option<String> {
    if let Some(d) = find_date(iri) {
        return Some(d);
    }
    // ".../releases/2.0.11/x.owl", ".../releases/download/v2.0.11/x.owl"
    if let Some((_, rest)) = iri.split_once("/releases/")
        && let Some(segment) = rest.split('/').find(|s| {
            (s.chars().any(|c| c.is_ascii_digit()) && !s.contains('.')) || is_versionish(s)
        })
        && let Some(v) = sanitize_plain(segment)
    {
        return Some(v);
    }
    let path = iri.split_once("://").map_or(iri, |(_, p)| p);
    let segments: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if segments.len() >= 3 {
        let candidate = segments[segments.len() - 2];
        if candidate.chars().any(|c| c.is_ascii_digit()) {
            return sanitize_plain(candidate);
        }
    }
    None
}

/// A path segment that is a version rather than a file name: `2.0.11`, `v1.2`, `257`.
fn is_versionish(segment: &str) -> bool {
    let s = segment.strip_prefix('v').unwrap_or(segment);
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_digit() || c == '.')
        && s.starts_with(|c: char| c.is_ascii_digit())
}

fn sanitize_plain(raw: &str) -> Option<String> {
    let t = raw.trim().trim_matches(|c| c == '"' || c == '\'');
    if t.is_empty() || RESERVED.contains(&t.to_ascii_lowercase().as_str()) {
        return None;
    }
    if let Some(d) = find_date(t).or_else(|| find_obo_date(t)) {
        return Some(d);
    }
    if t.chars().all(is_safe_char) {
        let stripped = t
            .strip_prefix('v')
            .filter(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        return Some(stripped.unwrap_or(t).to_string());
    }
    if let Some(v) = find_dotted_version(t) {
        return Some(v);
    }
    // e.g. "Working version 06102015" → "06102015"; give up if several tokens could be it
    let mut tokens = t
        .split(|c: char| c.is_whitespace() || matches!(c, ':' | '$' | '/' | ',' | ';'))
        .filter(|tok| !tok.is_empty() && tok.chars().all(is_safe_char))
        .filter(|tok| tok.chars().any(|c| c.is_ascii_digit()));
    match (tokens.next(), tokens.next()) {
        (Some(only), None) => Some(only.to_string()),
        _ => None,
    }
}

/// Normalises a free-text version string into a label that is safe to use in a file name
/// and in a release URL. Returns `None` for values that do not identify a version
/// (empty, `"unknown"`, `"latest"`, …).
///
/// ```
/// use ontology_registry::version_detection::sanitize_version;
/// assert_eq!(sanitize_version("2024-01-15").as_deref(), Some("2024-01-15"));
/// assert_eq!(sanitize_version("Version Release: 0.5.8").as_deref(), Some("0.5.8"));
/// assert_eq!(sanitize_version("$Revision: 1.512 $").as_deref(), Some("1.512"));
/// assert_eq!(sanitize_version("http://purl.obolibrary.org/obo/go/releases/2024-01-17/go.owl").as_deref(), Some("2024-01-17"));
/// assert_eq!(sanitize_version("unknown"), None);
/// ```
pub fn sanitize_version(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.contains("://") {
        return version_from_iri(t);
    }
    sanitize_plain(t)
}

/// Returns the text after `key`, stopping at the first character in `stop`.
fn value_after<'a>(text: &'a str, key: &str, stop: &[char]) -> Option<&'a str> {
    let idx = text.find(key)?;
    let rest = &text[idx + key.len()..];
    let end = rest.find(|c| stop.contains(&c)).unwrap_or(rest.len());
    Some(&rest[..end])
}

/// Returns the first `http(s)://…` IRI that starts within a short window after `key`.
fn iri_after<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let idx = text.find(key)?;
    let window_end = (idx + key.len() + 300).min(text.len());
    let window_end = (window_end..=text.len())
        .find(|&i| text.is_char_boundary(i))
        .unwrap_or(text.len());
    let window = &text[idx + key.len()..window_end];
    let start = window.find("http")?;
    let rest = &text[idx + key.len() + start..];
    let end = rest
        .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')'))
        .unwrap_or(rest.len());
    Some(&rest[..end])
}

/// OWL functional syntax: `Ontology(<ontology-iri> <version-iri> …`.
fn functional_syntax_version_iri(text: &str) -> Option<&str> {
    let idx = text.find("Ontology(")?;
    let rest = text[idx + "Ontology(".len()..].trim_start();
    let rest = rest.strip_prefix('<')?;
    let rest = rest[rest.find('>')? + 1..].trim_start();
    let rest = rest.strip_prefix('<')?;
    Some(&rest[..rest.find('>')?])
}

/// Detects the version of an ontology from the start of its file.
///
/// Recognises the OBO `data-version:` header, `owl:versionIRI` (RDF/XML, Turtle,
/// functional and Manchester syntax), the `"version"` field of OBO Graph JSON and, as a last
/// resort, `owl:versionInfo`. Pass at least the first few kilobytes of the file;
/// [`VERSION_HEADER_BYTES`] is plenty.
///
/// ```
/// use ontology_registry::version_detection::detect_version;
/// let obo = b"format-version: 1.2\ndata-version: hp/releases/2024-01-15\n";
/// assert_eq!(detect_version(obo).as_deref(), Some("2024-01-15"));
/// ```
pub fn detect_version(header: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(header);

    if let Some(v) = value_after(&text, "\ndata-version:", &['\n', '\r'])
        .or_else(|| value_after(&text, "data-version:", &['\n', '\r']))
        .and_then(sanitize_version)
    {
        return Some(v);
    }
    if let Some(v) = iri_after(&text, "versionIRI").and_then(version_from_iri) {
        return Some(v);
    }
    if let Some(v) = functional_syntax_version_iri(&text).and_then(version_from_iri) {
        return Some(v);
    }
    if let Some(idx) = text.find("\"version\"") {
        let rest = &text[idx + "\"version\"".len()..];
        let rest = rest.trim_start().strip_prefix(':').map(str::trim_start);
        if let Some(value) = rest.and_then(|r| r.strip_prefix('"'))
            && let Some(end) = value.find('"')
            && let Some(v) = sanitize_version(&value[..end])
        {
            return Some(v);
        }
    }
    if let Some(v) = version_info(&text) {
        return Some(v);
    }
    // OBO 1.2 headers without data-version: "date: 05:02:2021 13:48"
    if text.starts_with("format-version:")
        && let Some(v) = value_after(&text, "\ndate:", &['\n', '\r']).and_then(find_obo_date)
    {
        return Some(v);
    }
    None
}

/// The value of `owl:versionInfo` in RDF/XML (`<owl:versionInfo xml:lang="en">1.2</…>`),
/// Turtle, functional or Manchester syntax (`owl:versionInfo "1.2"`).
fn version_info(text: &str) -> Option<String> {
    let idx = text.find("versionInfo")?;
    let rest = &text[idx + "versionInfo".len()..];
    let in_xml_tag = text[..idx]
        .rfind(['<', '>', '\n'])
        .is_some_and(|i| text.as_bytes()[i] == b'<');
    let value = if in_xml_tag {
        let after_tag = &rest[rest.find('>')? + 1..];
        &after_tag[..after_tag.find('<').unwrap_or(after_tag.len())]
    } else {
        let quoted = &rest[rest.find('"')? + 1..];
        &quoted[..quoted.find('"').unwrap_or(quoted.len())]
    };
    sanitize_version(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_examples_seen_in_bioregistry() {
        let cases = [
            ("2026-09-01", Some("2026-09-01")),
            ("257", Some("257")),
            ("73.1", Some("73.1")),
            ("2.0.11", Some("2.0.11")),
            ("v2.0.11", Some("2.0.11")),
            ("Version Release: 0.5.8", Some("0.5.8")),
            ("Vision Release: 1.0.59", Some("1.0.59")),
            ("$Revision: 1.512 $", Some("1.512")),
            ("Recommendation version 2013-04-30", Some("2013-04-30")),
            ("Working version 06102015", Some("06102015")),
            ("releases/2024-01-15", Some("2024-01-15")),
            ("28:08:2021 03:13", Some("2021-08-28")),
            ("build 12 rev 7", None),
            ("unknown", None),
            ("dev", None),
            ("latest", None),
            ("   ", None),
        ];
        for (raw, expected) in cases {
            assert_eq!(sanitize_version(raw).as_deref(), expected, "input {raw:?}");
        }
    }

    #[test]
    fn sanitize_result_is_file_name_safe() {
        for raw in ["Version Release: 0.5.8", "$Revision: 1.512 $", "a/b c"] {
            if let Some(v) = sanitize_version(raw) {
                assert!(v.chars().all(is_safe_char), "{v:?}");
            }
        }
    }

    #[test]
    fn version_from_iris() {
        let cases = [
            (
                "http://purl.obolibrary.org/obo/hp/releases/2024-01-15/hp.owl",
                "2024-01-15",
            ),
            (
                "http://purl.obolibrary.org/obo/gsso/releases/2.0.11/gsso.owl",
                "2.0.11",
            ),
            (
                "http://purl.obolibrary.org/obo/uo/2026-10-12/uo.owl",
                "2026-10-12",
            ),
            ("http://purl.obolibrary.org/obo/chebi/257/chebi.owl", "257"),
            (
                "https://raw.githubusercontent.com/x/ons/releases/download/2026-02-06/ons.owl",
                "2026-02-06",
            ),
            ("https://github.com/x/y/releases/download/v1.4/y.owl", "1.4"),
        ];
        for (iri, expected) in cases {
            assert_eq!(sanitize_version(iri).as_deref(), Some(expected), "{iri}");
        }
    }

    #[test]
    fn detect_obo_data_version() {
        let header = b"format-version: 1.2\ndata-version: releases/2024-02-01\nontology: go\n";
        assert_eq!(detect_version(header).as_deref(), Some("2024-02-01"));
        let header = b"format-version: 1.4\ndata-version: 257\nontology: chebi\n";
        assert_eq!(detect_version(header).as_deref(), Some("257"));
    }

    #[test]
    fn detect_rdf_xml_version_iri() {
        let header = br#"<?xml version="1.0"?>
<rdf:RDF xmlns="http://purl.obolibrary.org/obo/mondo.owl#">
    <owl:Ontology rdf:about="http://purl.obolibrary.org/obo/mondo.owl">
        <owl:versionIRI rdf:resource="http://purl.obolibrary.org/obo/mondo/releases/2024-03-04/mondo.owl"/>
        <owl:versionInfo>2024-03-04</owl:versionInfo>"#;
        assert_eq!(detect_version(header).as_deref(), Some("2024-03-04"));
    }

    #[test]
    fn detect_functional_and_turtle_version_iri() {
        let ofn = b"Prefix(:=<http://purl.obolibrary.org/obo/ro.owl#>)\nOntology(<http://purl.obolibrary.org/obo/ro.owl>\n<http://purl.obolibrary.org/obo/ro/releases/2024-04-24/ro.owl>\n";
        assert_eq!(detect_version(ofn).as_deref(), Some("2024-04-24"));
        let ttl = b"<http://purl.obolibrary.org/obo/pato.owl> a owl:Ontology ;\n    owl:versionIRI <http://purl.obolibrary.org/obo/pato/releases/2024-03-28/pato.owl> .";
        assert_eq!(detect_version(ttl).as_deref(), Some("2024-03-28"));
    }

    #[test]
    fn detect_obograph_json_version() {
        let json = br#"{ "graphs" : [ { "id" : "http://purl.obolibrary.org/obo/uo.owl", "meta" : { "basicPropertyValues" : [ ], "version" : "http://purl.obolibrary.org/obo/uo/releases/2026-01-16/uo.owl" }, "nodes" : [ ] } ] }"#;
        assert_eq!(detect_version(json).as_deref(), Some("2026-01-16"));
    }

    #[test]
    fn detect_version_info_only() {
        let header = br#"<owl:Ontology rdf:about="http://purl.obolibrary.org/obo/cto.owl"><owl:versionInfo>Version Release: 1.0.0</owl:versionInfo>"#;
        assert_eq!(detect_version(header).as_deref(), Some("1.0.0"));
    }

    #[test]
    fn detect_version_info_with_xml_attributes() {
        let lang = br#"<owl:Ontology rdf:about="x"><owl:versionInfo xml:lang="en">1.1.13</owl:versionInfo>"#;
        assert_eq!(detect_version(lang).as_deref(), Some("1.1.13"));
        let typed = br#"<owl:Ontology rdf:about="x">
        <owl:versionInfo rdf:datatype="http://www.w3.org/2001/XMLSchema#decimal">2.1</owl:versionInfo>"#;
        assert_eq!(detect_version(typed).as_deref(), Some("2.1"));
        let entity = br#"<owl:versionInfo rdf:datatype="&xsd;string">2.1.0</owl:versionInfo>"#;
        assert_eq!(detect_version(entity).as_deref(), Some("2.1.0"));
        let ttl = br#"<x> a owl:Ontology ; owl:versionInfo "Version Release: 1.0.0" ."#;
        assert_eq!(detect_version(ttl).as_deref(), Some("1.0.0"));
    }

    #[test]
    fn detect_obo_date_header() {
        let header = b"format-version: 1.2\ndate: 05:02:2021 13:48\nsaved-by: fbb\n";
        assert_eq!(detect_version(header).as_deref(), Some("2021-02-05"));
    }

    #[test]
    fn detect_nothing() {
        assert_eq!(detect_version(b"<rdf:RDF></rdf:RDF>"), None);
        assert_eq!(detect_version(b""), None);
    }
}
