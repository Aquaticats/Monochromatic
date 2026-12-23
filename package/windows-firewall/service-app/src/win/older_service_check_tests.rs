//! Controls for reading the installed service configuration on Windows.

/// What:
///     `super::*` brings the service-configuration readers of `older_service_check.rs`
///     into this test file,
///     private names included:
///     `service_config_buffer_words` and `multi_strings`.
/// Why:
///     The controls check the aligned buffer helper and the double-null UTF-16
///     dependency list parser against `QUERY_SERVICE_CONFIGW` and `PWSTR` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as olderServiceCheck from './older_service_check.ts';
/// ```
use super::*;

/// The buffer helper yields alignment that fits QUERY_SERVICE_CONFIGW.
#[test]
fn service_config_word_buffer_is_struct_aligned() {
    for needed in [0u32, 1, 7, 8, 9, 127, 4095] {
        let words: usize = service_config_buffer_words(needed);
        let buffer: Vec<usize> = vec![0usize; words];
        let pointer: *const QUERY_SERVICE_CONFIGW = buffer.as_ptr().cast();
        assert_eq!(
            pointer as usize % std::mem::align_of::<QUERY_SERVICE_CONFIGW>(),
            0
        );
        assert!(buffer.len() * std::mem::size_of::<usize>() >= needed as usize);
    }
}

/// Double-null-terminated UTF-16 dependencies parse into their names.
#[test]
fn multi_string_list_reads_every_dependency() {
    let mut wide: Vec<u16> = Vec::new();
    for word in ["BFE", "EventLog"] {
        wide.extend(word.encode_utf16());
        wide.push(0);
    }
    wide.push(0);
    let start: usize = wide.as_ptr() as usize;
    let end: usize = start + wide.len() * std::mem::size_of::<u16>();
    // SAFETY: the wide buffer stays alive and its pointer lies inside its own range.
    let parsed: Vec<String> = unsafe { multi_strings(PWSTR(wide.as_mut_ptr()), start, end) };
    assert_eq!(parsed, vec!["BFE".to_string(), "EventLog".to_string()]);
}

/// An empty dependency pointer yields no names.
#[test]
fn null_multi_string_yields_empty_list() {
    // SAFETY: a null pointer is handled before any read.
    let parsed: Vec<String> = unsafe { multi_strings(PWSTR::null(), 0, 0) };
    assert!(parsed.is_empty());
}
