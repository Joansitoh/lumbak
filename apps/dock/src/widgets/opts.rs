//! Readers for a widget's `opts` JSON (Settings' `migrate` rules): key by key, a missing or
//! wrong-typed key keeps its default, numbers are clamped to their range.
use serde_json::Value;

pub fn flag(o: &Value, k: &str, def: bool) -> bool {
    o.get(k).and_then(Value::as_bool).unwrap_or(def)
}

pub fn st<'a>(o: &'a Value, k: &str) -> Option<&'a str> {
    o.get(k).and_then(Value::as_str)
}

pub fn num64(o: &Value, k: &str, def: f64, lo: f64, hi: f64) -> f64 {
    o.get(k).and_then(Value::as_f64).filter(|v| v.is_finite()).map_or(def, |v| v.clamp(lo, hi))
}

pub fn num(o: &Value, k: &str, def: f32, lo: f32, hi: f32) -> f32 {
    num64(o, k, def.into(), lo.into(), hi.into()) as f32
}

/// Index of the saved string among `all`, or `def`.
pub fn one_of(o: &Value, k: &str, all: &[&str], def: usize) -> usize {
    st(o, k).and_then(|s| all.iter().position(|a| *a == s)).unwrap_or(def)
}

/// A list of names → indexes into `all`, without duplicates and unknown names, in the saved order.
pub fn list(o: &Value, k: &str, all: &[&str]) -> Option<Vec<usize>> {
    let a = o.get(k)?.as_array()?;
    let mut out: Vec<usize> = Vec::new();
    for i in a.iter().filter_map(Value::as_str).filter_map(|s| all.iter().position(|x| *x == s)) {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    Some(out)
}

/// A list of strings (non-strings skipped).
pub fn strings(o: &Value, k: &str) -> Option<Vec<String>> {
    Some(o.get(k)?.as_array()?.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
}
