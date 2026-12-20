//! Tab-separated output lines for the raw logs and figure checking.

/// Format a duration in milliseconds with three decimal places.
pub fn fmt_ms(value: f64) -> String {
    return format!("{value:.3}");
}

/// Print one raw log line as `TAG<TAB>key=value...`.
pub fn line(
    tag: &str,
    fields: &[(&str, String)],
) {
    let mut text: String = tag.to_string();
    for (key, value) in fields {
        text.push('\t');
        text.push_str(key);
        text.push('=');
        text.push_str(value);
    }
    println!("{text}");
}

/// Compare two floats for sorting with equal values kept adjacent.
fn compare_f64(left: &f64, right: &f64) -> std::cmp::Ordering {
    return left.partial_cmp(right).unwrap_or(std::cmp::Ordering::Equal);
}

/// Sort values and return minimum,
/// median,
/// and maximum.
pub fn stats(values: &[f64]) -> (f64, f64, f64) {
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_by(compare_f64);
    let min: f64 = sorted[0];
    let median: f64 = sorted[sorted.len() / 2];
    let max: f64 = sorted[sorted.len() - 1];
    return (min, median, max);
}
