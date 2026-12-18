//! Minimal JSON field helpers (no external crates).
pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

pub fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == 'e' || c == 'E' || c == '+' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 { return None; }
    rest[..end].parse().ok()
}

pub fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") { Some(true) }
    else if rest.starts_with("false") { Some(false) }
    else { None }
}

/// Objects inside the array stored under `key` (depth-aware, string-naive but
/// sufficient for the documented scenario shape).
pub fn array_objects(input: &str, key: &str) -> Vec<String> {
    let pat = format!("\"{}\"", key);
    let Some(i) = input.find(&pat) else { return Vec::new() };
    let Some(open) = input[i..].find('[') else { return Vec::new() };
    let arr = &input[i + open..];
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (j, c) in arr.char_indices() {
        match c {
            '{' => { if depth == 0 { start = Some(j); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(s) = start.take() { out.push(arr[s..=j].to_string()); }
                }
            }
            ']' if depth == 0 => break,
            _ => {}
        }
    }
    out
}
