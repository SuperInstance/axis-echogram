use crate::error::EchogramError;
use crate::input::SliceInput;

/// Depth-over-time slice from the local hyperdim experiment.
/// Axes `time`, `depth`. Shape `[16, 8]`. 128 cells. Unused axes at 0.
pub const TIME_DEPTH_16X8_JSON: &str = include_str!("../fixtures/time_depth_16x8.json");

/// Load the bundled `[16, 8]` time-first fixture.
pub fn load_time_depth_fixture() -> Result<SliceInput, EchogramError> {
    parse_fixture(TIME_DEPTH_16X8_JSON)
}

fn parse_fixture(text: &str) -> Result<SliceInput, EchogramError> {
    let axes = extract_string_array(text, "axes").ok_or(EchogramError::WrongRank { rank: 0 })?;
    let shape = extract_usize_array(text, "shape").ok_or(EchogramError::WrongRank { rank: 0 })?;
    let time_axis = extract_string(text, "time_axis").unwrap_or_default();
    let values = extract_f64_array(text, "cells").ok_or(EchogramError::CellCountMismatch {
        expected: 0,
        got: 0,
    })?;
    Ok(SliceInput::from_f64(axes, shape, values, time_axis))
}

fn extract_string(text: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = text.find(&needle)?;
    let after = &text[start + needle.len()..];
    let colon = after.find(':')?;
    let rest = after[colon + 1..].trim_start();
    if !rest.starts_with('"') {
        return None;
    }
    let body = &rest[1..];
    let end = body.find('"')?;
    Some(body[..end].to_string())
}

fn extract_string_array(text: &str, key: &str) -> Option<Vec<String>> {
    let body = array_body(text, key)?;
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(q) = rest.find('"') {
        rest = &rest[q + 1..];
        let end = rest.find('"')?;
        out.push(rest[..end].to_string());
        rest = &rest[end + 1..];
    }
    Some(out)
}

fn extract_usize_array(text: &str, key: &str) -> Option<Vec<usize>> {
    let body = array_body(text, key)?;
    let mut out = Vec::new();
    for token in body.split(|c: char| !c.is_ascii_digit()) {
        if token.is_empty() {
            continue;
        }
        out.push(token.parse().ok()?);
    }
    Some(out)
}

fn extract_f64_array(text: &str, key: &str) -> Option<Vec<f64>> {
    let body = array_body(text, key)?;
    let mut out = Vec::new();
    for token in body.split(|c: char| c == ',' || c.is_whitespace()) {
        if token.is_empty() {
            continue;
        }
        out.push(token.parse().ok()?);
    }
    Some(out)
}

fn array_body<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let start = text.find(&needle)?;
    let after = &text[start + needle.len()..];
    let open = after.find('[')?;
    let close = after[open + 1..].find(']')?;
    Some(&after[open + 1..open + 1 + close])
}
