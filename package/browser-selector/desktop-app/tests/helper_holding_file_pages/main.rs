//! Tests of the helper program that holds a waiting server's file pages,
//! with no compositor,
//! no root,
//! no swap and no cgroup:
//! a wrong inode,
//! a missing file,
//! a refused lock and a closed pipe.

/// The tests of the helper's conversation.
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this test program under that module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './holding_file_pages_on_linux.ts';
/// ```
#[path = "holding_file_pages_on_linux.rs"]
mod holding_file_pages;
