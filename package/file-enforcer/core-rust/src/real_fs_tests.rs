//! What:
//!  Tests for reads of the real filesystem that never follow a symbolic link.
//! Why:
//!  A link planted between the old metadata check and the read could redirect bytes from outside the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('real fs reads', () => { it('refuses a link planted in the read window', () => { ... }); });
//! ```

use crate::real_fs::{
    RealState,
    read_real,
    set_before_read_hook,
};
use crate::test_support::scratch_dir;
use std::fs;
use std::os::unix::fs::symlink;

#[test]
fn read_real_refuses_a_link_planted_after_the_metadata_check() {
    let dir = scratch_dir();
    let outside = scratch_dir();
    fs::write(dir.path().join("inside.txt"), "inside").expect("inside file");
    let target = outside.path().join("secret.txt");
    fs::write(&target, "outside").expect("outside file");
    set_before_read_hook(Some(Box::new(move |base, rel| {
        let path = base.join(rel);
        fs::remove_file(&path).expect("the regular file is removed");
        symlink(&target, &path).expect("the link is planted");
    })));
    let state = read_real(dir.path(), "inside.txt").expect("the read answers");
    set_before_read_hook(None);
    assert_eq!(state, RealState::Symlink);
}
