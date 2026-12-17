//! What:
//!  Tests for reads of the real filesystem that never follow a symbolic link.
//! Why:
//!  The open must refuse a link itself,
//!  so a link present when the read runs never redirects bytes from outside the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('real fs reads', () => { it('refuses a link instead of reading through it', () => { ... }); });
//! ```

use crate::real_fs::{
    RealState,
    read_real,
};
use crate::test_support::scratch_dir;
use std::fs;
use std::os::unix::fs::symlink;

#[test]
fn read_real_refuses_a_link_instead_of_reading_through_it() {
    let dir = scratch_dir();
    let outside = scratch_dir();
    let target = outside.path().join("secret.txt");
    fs::write(&target, "outside").expect("outside file");
    symlink(&target, dir.path().join("link.txt")).expect("the link is planted");
    let state = read_real(dir.path(), "link.txt").expect("the read answers");
    assert_eq!(state, RealState::Symlink);
}
