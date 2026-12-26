//! In-memory cache folder and app folder with faults at each operation.

/// What:
/// `mod faults;` declares the sibling module `music_folder_library_test_folder/faults.rs` that holds the shared fault queue.
/// Why:
/// both in-memory folders arm and fire faults through one queue type,
/// so the fault names and their error wording live in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as faults from "./music_folder_library_test_folder/faults";
/// ```
#[path = "music_folder_library_test_folder/faults.rs"]
mod faults;

/// What each write,
/// force and name change of a session was.
#[path = "music_folder_library_test_folder/steps.rs"]
mod steps;

/// The open handle the cache folder gives out.
#[path = "music_folder_library_test_folder/record_handle.rs"]
mod record_handle;

/// What:
/// `mod in_memory_cache_folder;` declares the sibling module `music_folder_library_test_folder/in_memory_cache_folder.rs` that holds the cache fixture.
/// Why:
/// the cache folder's files,
/// handles and listing live apart from the app folder's notes and writer number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as inMemoryCacheFolder from "./music_folder_library_test_folder/in_memory_cache_folder";
/// ```
#[path = "music_folder_library_test_folder/in_memory_cache_folder.rs"]
mod in_memory_cache_folder;

/// The test-facing controls over the in-memory cache folder.
#[path = "music_folder_library_test_folder/in_memory_cache_folder_test_controls.rs"]
mod in_memory_cache_folder_test_controls;

/// What:
/// `mod in_memory_app_folder;` declares the sibling module `music_folder_library_test_folder/in_memory_app_folder.rs` that holds the app fixture.
/// Why:
/// the app folder's notes and writer number live apart from the cache folder's files and handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as inMemoryAppFolder from "./music_folder_library_test_folder/in_memory_app_folder";
/// ```
#[path = "music_folder_library_test_folder/in_memory_app_folder.rs"]
mod in_memory_app_folder;

/// Re-exports the fault names that tests arm on the fixture.
/// What:
///     `Fault` names each operation of the in-memory folders that a test can make fail once.
/// Why:
///     the unit tests arm faults by name through `test_folder::Fault`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Fault } from "./music_folder_library_test_folder/faults";
/// ```
pub(crate) use self::faults::Fault;

/// Re-exports the in-memory cache folder fixture.
/// What:
///     `InMemoryCache` is the cache folder holding files in memory that tests drive instead of a real folder.
/// Why:
///     the unit tests build and inspect one through `test_folder::InMemoryCache`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { InMemoryCache } from "./music_folder_library_test_folder/in_memory_cache_folder";
/// ```
pub(crate) use self::in_memory_cache_folder::InMemoryCache;

/// The noted steps,
/// which the power-loss tests replay.
pub(crate) use self::steps::Step;

/// Re-exports the in-memory app folder fixture.
/// What:
///     `InMemoryApp` is the app folder holding notes and a writer number in memory that tests drive instead of a real folder.
/// Why:
///     the unit tests build and inspect one through `test_folder::InMemoryApp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { InMemoryApp } from "./music_folder_library_test_folder/in_memory_app_folder";
/// ```
pub(crate) use self::in_memory_app_folder::InMemoryApp;
