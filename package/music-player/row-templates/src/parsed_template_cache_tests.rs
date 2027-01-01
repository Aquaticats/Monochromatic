// Unit tests for `parsed_template_cache.rs`, pulled in by
// `#[cfg(test)] #[path = "parsed_template_cache_tests.rs"] mod tests;`.
//
// The cases prove a repeated text reuses one parsed allocation, each distinct
// text parses once, and the cache keeps the newest texts within its capacity.

use super::*;

// What: `fn cache_with(entries: &[&str]) -> ParsedTemplateCache` parses the texts into a fresh cache.
// Why: each test starts empty and fills only the texts it checks.
//
// In TS you'd write (pseudocode):
// ```ts
// const cacheWith = (entries: string[]) => { const c = newCache(); for (const t of entries) c.parsedFor(t); return c; };
// ```
fn cache_with(entries: &[&str]) -> ParsedTemplateCache {
    let mut cache = ParsedTemplateCache::new();
    for text in entries {
        cache.parsed_for(text);
    }
    return cache;
}

// What: `fn a_repeated_text_reuses_one_parse(...)` asks for the same text twice.
// Why: the second call is a cache hit, returns the same allocation and parses nothing.
#[test]
fn a_repeated_text_reuses_one_parse() {
    let mut cache = ParsedTemplateCache::new();
    let first = cache.parsed_for("$mi(title)$");
    let second = cache.parsed_for("$mi(title)$");
    assert!(Arc::ptr_eq(&first, &second), "hit returns one parse");
    assert_eq!(cache.parse_count(), 1, "only the first call parsed");
}

// What: `fn distinct_texts_parse_separately(...)` asks for two different texts.
// Why: one cache entry never stands in for another text.
#[test]
fn distinct_texts_parse_separately() {
    let mut cache = ParsedTemplateCache::new();
    let first = cache.parsed_for("$mi(title)$");
    let second = cache.parsed_for("$mi(file)$");
    assert!(!Arc::ptr_eq(&first, &second), "different texts differ");
    assert_eq!(cache.parse_count(), 2, "both texts parsed");
}

// What: `fn a_hit_moves_the_text_to_the_newest_end(...)` touches the oldest entry before filling past capacity.
// Why: the touched entry survives eviction and the untouched second entry is parsed again.
#[test]
fn a_hit_moves_the_text_to_the_newest_end() {
    let texts: Vec<String> = (0..PARSED_TEMPLATE_CAPACITY)
        .map(|index| return format!("text {index}"))
        .collect();
    let borrowed: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut cache = cache_with(&borrowed);
    let oldest = texts.first().expect("the cache filled at least one text");
    let second = texts.get(1).expect("the cache filled a second text");
    let touched = cache.parsed_for(oldest);
    let touched_again = cache.parsed_for(oldest);
    assert!(Arc::ptr_eq(&touched, &touched_again), "touch is a hit");
    let extra = cache.parsed_for("one text past the capacity");
    assert_eq!(
        cache.parse_count(),
        PARSED_TEMPLATE_CAPACITY as u32 + 1,
        "only the extra text parsed after the hit"
    );
    let still_held = cache.parsed_for(oldest);
    assert!(Arc::ptr_eq(&touched, &still_held), "touched entry stayed");
    assert_eq!(
        cache.parse_count(),
        PARSED_TEMPLATE_CAPACITY as u32 + 1,
        "still a hit"
    );
    let reparsed = cache.parsed_for(second);
    assert!(
        !Arc::ptr_eq(&touched, &reparsed),
        "second entry was evicted"
    );
    assert_eq!(
        cache.parse_count(),
        PARSED_TEMPLATE_CAPACITY as u32 + 2,
        "evicted entry parsed again"
    );
    assert!(!Arc::ptr_eq(&extra, &reparsed), "different texts differ");
}

// What: `fn the_shared_cache_returns_a_parsed_template(...)` calls the process-wide lookup.
// Why: the global entry point parses and caches through the same cache type.
#[test]
fn the_shared_cache_returns_a_parsed_template() {
    let parsed = parsed_for("$mi(title)$ shared cache test");
    assert_eq!(parsed.errors.len(), 0, "$mi(title)$ parses cleanly");
    assert!(parse_count() >= 1, "the first lookup parsed something");
}
