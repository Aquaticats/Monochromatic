//! The cache of parsed template texts.
//!
//! What:
//! `parsed_for` returns the parsed form of a template text from a bounded,
//! least-recently-used cache of 16 texts,
//! parsing it only when the cache does not hold it.
//! Why:
//! a screen of rows repeats one template for every row on every composition,
//! and the editor sends a new text on every keystroke;
//! caching the last parsed texts keeps both stored templates resident while the
//! typing history does not pile up.

/// Import shared ownership and the lock holding the process-wide cache.
/// What:
/// `Arc<T>` shares one immutable value between the cache and every caller;
/// `Mutex<T>` guards the list;
/// `OnceLock<T>` creates the cache on first use.
/// Why:
/// the cache holds one parsed template and each caller borrows the same parse work,
/// without copying the tree or keeping the cache locked while it is evaluated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS shares object references and runs on one thread; no lock types are needed.
/// ```
use std::sync::{
    Arc,
    Mutex,
    OnceLock,
};

/// Import the parsed template type and splitter.
/// What:
/// `ParsedTemplate` is the pieces and parse mistakes of one text;
/// `parse_template` builds it.
/// Why:
/// the cache stores what the splitter builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseTemplate, type ParsedTemplate } from "./template_parse";
/// ```
use crate::template_parse::{
    ParsedTemplate,
    parse_template,
};

/// What:
/// `const PARSED_TEMPLATE_CAPACITY: usize = 16` is how many distinct template texts stay parsed.
/// Why:
/// the app has two stored templates,
/// and the editor sends a new text on every keystroke;
/// a small bound keeps the typing history from piling up while both stored
/// templates stay resident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PARSED_TEMPLATE_CAPACITY = 16;
/// ```
const PARSED_TEMPLATE_CAPACITY: usize = 16;

/// What:
/// `struct ParsedTemplateCache { entries, parse_count }` is the cache state behind one lock.
/// Why:
/// `entries` is an access-ordered list whose oldest entry is first,
/// and `parse_count` records how many texts had to be parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedTemplateCache = { entries: [string, ParsedTemplate][]; parseCount: number };
/// ```
struct ParsedTemplateCache {
    /// Parsed templates by text,
    /// least recently used first.
    entries: Vec<(String, Arc<ParsedTemplate>)>,
    /// Number of times a text was parsed because the cache did not hold it.
    parse_count: u32,
}

/// What:
/// the cache operations.
/// Why:
/// tests make their own cache and the global one is one of these behind its lock.
impl ParsedTemplateCache {
    /// What:
    /// `fn new() -> ParsedTemplateCache` starts an empty cache.
    /// Why:
    /// the test cases make their own cache,
    /// and the global cache starts empty on first use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newCache = () => ({ entries: [], parseCount: 0 });
    /// ```
    fn new() -> ParsedTemplateCache {
        return ParsedTemplateCache {
            // What: `Vec::new()` builds an empty owned list; a borrowed slice is `&[T]`.
            // Why: the cache starts with no entries.
            entries: Vec::new(),
            // What: `0` is the count before any text is parsed.
            // Why: tests read it to prove a cache hit parses nothing.
            parse_count: 0,
        };
    }

    /// What:
    /// `fn parsed_for(&mut self, text: &str) -> Arc<ParsedTemplate>` returns the parsed form of one text,
    /// parsing it only when it is not already held.
    /// Why:
    /// a hit moves the text to the newest end of the list,
    /// and a miss parses once and drops the oldest entry past the capacity.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parsedFor = (text: string): ParsedTemplate => {
    ///   const at = entries.findIndex(([held]) => held === text);
    ///   if (at >= 0) { const entry = entries.splice(at, 1)[0]; entries.push(entry); return entry[1]; }
    ///   const parsed = parseTemplate(text);
    ///   parseCount++;
    ///   entries.push([text, parsed]);
    ///   if (entries.length > PARSED_TEMPLATE_CAPACITY) entries.shift();
    ///   return parsed;
    /// };
    /// ```
    fn parsed_for(
        &mut self,
        text: &str,
    ) -> Arc<ParsedTemplate> {
        // What: `position` is the index of a held entry for this exact text, or `None`.
        // Why: two texts that differ at all parse separately.
        let position: Option<usize> = self
            .entries
            .iter()
            .position(|(held, _)| return held == text);
        if let Some(found) = position {
            // What: `entry` is the held pair removed so it can be appended as the newest entry.
            // Why: the access-order list keeps the least recently used text first.
            let entry: (String, Arc<ParsedTemplate>) = self.entries.remove(found);
            // What: `parsed` clones the shared pointer, not the parsed tree.
            // Why: the caller keeps the same immutable parsed form.
            let parsed: Arc<ParsedTemplate> = Arc::clone(&entry.1);
            self.entries.push(entry);
            return parsed;
        }
        // What: `parsed` is the fresh parse wrapped in a shared pointer.
        // Why: storing and returning one allocation keeps hits pointer-equal.
        let parsed: Arc<ParsedTemplate> = Arc::new(parse_template(text));
        // What: `self.parse_count += 1` records one cache miss.
        // Why: tests check the cache did not parse a text already held.
        self.parse_count += 1;
        self.entries.push((text.to_string(), Arc::clone(&parsed)));
        if self.entries.len() > PARSED_TEMPLATE_CAPACITY {
            // What: `remove(0)` drops the oldest entry past the capacity.
            // Why: the cache stays bounded while both stored templates remain resident.
            self.entries.remove(0);
        }
        return parsed;
    }

    /// What:
    /// `fn parse_count(&self) -> u32` reads how many cache misses parsed a text.
    /// Why:
    /// tests and diagnostics read one count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parseCount = cache.parseCount;
    /// ```
    fn parse_count(&self) -> u32 {
        return self.parse_count;
    }
}

/// What:
/// `static CACHE: OnceLock<Mutex<ParsedTemplateCache>>` is the process-wide parsed template cache.
/// Why:
/// every template text goes through one cache so stored templates and the editor's
/// recent drafts share it across rows and threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cache = { entries: [], parseCount: 0 }; // guarded by a mutex
/// ```
static CACHE: OnceLock<Mutex<ParsedTemplateCache>> = OnceLock::new();

/// What:
/// `fn cache() -> &'static Mutex<ParsedTemplateCache>` returns the process-wide cache,
/// creating it on first use.
/// Why:
/// the lock protects the access-ordered list from concurrent callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cache: Cache | undefined;
/// const getCache = () => (cache ??= newCache());
/// ```
fn cache() -> &'static Mutex<ParsedTemplateCache> {
    return CACHE.get_or_init(|| return Mutex::new(ParsedTemplateCache::new()));
}

/// What:
/// `pub fn parsed_for(text: &str) -> Arc<ParsedTemplate>` returns the parsed form of a template text,
/// parsing it only when the shared cache does not already hold it.
/// Why:
/// callers share one immutable parse result across rows and threads,
/// so a repeated text costs a lookup instead of a parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsedFor = (text: string): ParsedTemplate => parsedTemplateCache.parsedFor(text);
/// ```
pub fn parsed_for(text: &str) -> Arc<ParsedTemplate> {
    // What: `guard` locks the cache, recovering the state if a previous caller panicked while holding it.
    // Why: a poisoned lock still holds a valid parsed list, and no panic should lose the cache forever.
    let mut guard = match cache().lock() {
        // What: `Ok(acquired)` holds the lock guard when the mutex was not poisoned.
        // Why: the common path uses the guard as is.
        Ok(acquired) => acquired,
        // What: `Err(poisoned)` returns the poison error, whose inner guard still holds the cache.
        // Why: keeping the entries after a panic avoids reparsing for the rest of the process.
        Err(poisoned) => poisoned.into_inner(),
    };
    return guard.parsed_for(text);
}

/// What:
/// `pub fn parse_count() -> u32` returns how many texts the shared cache had to parse.
/// Why:
/// the count shows whether repeated template texts hit the cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseCount = (): number => cache.parseCount;
/// ```
pub fn parse_count() -> u32 {
    // What: `guard` locks the shared cache to read its counter, recovering a poisoned lock.
    // Why: the counter is updated under the same lock as the entries.
    let guard = match cache().lock() {
        Ok(acquired) => acquired,
        Err(poisoned) => poisoned.into_inner(),
    };
    return guard.parse_count();
}

/// What:
/// `mod tests;` pulls in the unit tests from `parsed_template_cache_tests.rs`.
/// Why:
/// the tests sit beside the code without adding to the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit tests in a sidecar file
/// ```
#[cfg(test)]
#[path = "parsed_template_cache_tests.rs"]
mod tests;
