//! Decides which of the server's file pages are offered to helpers first
//! by the paths of the files:
//! the server's program file first,
//! then fonts and caches,
//! then other files,
//! and libraries last.

/// What:
///     Gives the priority number of a file's pages by its path:
///     zero for the program file (handled by its caller),
///     one for fonts,
///     two for caches,
///     three for other files,
///     and four for libraries.
/// Why:
///     The lock limit is spent on the server's program file first,
///     then fonts and caches,
///     and libraries last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filePagePriority(path: string): number { if (isFontPath(path)) return 1; if (isCachePath(path)) return 2; if (isLibraryPath(path)) return 4; return 3; }
/// ```
pub(crate) fn file_page_priority(path: &str) -> u8 {
    // `if is_font_path(path) { return 1; }` puts fonts before caches and other files.
    if is_font_path(path) {
        return 1;
    }
    // `if is_cache_path(path) { return 2; }` puts caches next.
    if is_cache_path(path) {
        return 2;
    }
    // `if is_library_path(path) { return 4; }` puts libraries last.
    if is_library_path(path) {
        return 4;
    }
    // Three is every other file.
    return 3;
}

/// What:
///     Whether `path` looks like a font file,
///     as the measurement page's script classified them.
/// Why:
///     Fonts come before libraries when the lock limit is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFontPath(path: string): boolean;
/// ```
fn is_font_path(path: &str) -> bool {
    // `path.to_lowercase()` copies the path in lower case for the extension check; the rest are substring tests.
    let lower = path.to_lowercase();
    return path.contains("/share/fonts/")
        || path.starts_with("/usr/share/fonts")
        || path.starts_with("/usr/local/share/fonts")
        || path.contains("/.local/share/fonts/")
        || lower.ends_with(".ttf")
        || lower.ends_with(".otf")
        || lower.ends_with(".ttc")
        || lower.ends_with(".pfb")
        || lower.ends_with(".pcf")
        || lower.ends_with(".pcf.gz");
}

/// What:
///     Whether `path` looks like a font cache file,
///     as the measurement page's script classified them.
/// Why:
///     Caches come before libraries when the lock limit is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCachePath(path: string): boolean;
/// ```
fn is_cache_path(path: &str) -> bool {
    // `path.contains` and `path.starts_with` are substring and prefix tests.
    return path.contains("/cache/")
        || path.contains("/.cache/")
        || path.contains("fontconfig");
}

/// What:
///     Whether `path` looks like a library file,
///     as the measurement page's script classified them.
/// Why:
///     Libraries are offered last when the lock limit is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLibraryPath(path: string): boolean;
/// ```
fn is_library_path(path: &str) -> bool {
    // What:     `path.rsplit('/').next().unwrap_or(path)` takes the file's name, or the whole path if it has no
    //           slash; `&` lends the borrowed name.
    // Why:      A library's name ends in `.so` or begins with `lib` and has `.so` in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = path.slice(path.lastIndexOf('/') + 1);
    // ```
    let base = path.rsplit('/').next().unwrap_or(path);
    return path.starts_with("/lib/")
        || path.starts_with("/lib64/")
        || path.starts_with("/usr/lib/")
        || base.contains(".so");
}
