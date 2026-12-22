//! What:
//!  Installing the native stand-in program under the three names a driver calls.
//! Why:
//!  The fixture environment has one fixed PATH folder holding `node`,
//!  `mvm` and `tar` as links to the one inert native stand-in executable.
//!  No guest or
//!  external runner is reached.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeStandInNodePrograms({ folder, programs: { node, mvm, tar } });
//! ```

/// Import filesystem creation and symlink for the three program names.
/// What:
///     `create_dir_all` makes the fixed PATH folder and `symlink` links each
///     program name to the stand-in binary (sibling `hard_link` would share
///     one inode but a symlink keeps the build executable's path clear).
/// Why:
///     `Command::new("mvm")` finds the link first on the fixed PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, symlink } from 'node:fs/promises';
/// ```
use std::fs::create_dir_all;
use std::os::unix::fs::symlink;
use std::path::Path;

/// The program names a driver starts through its PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = ['node', 'mvm', 'tar'];
/// ```
const STAND_IN_NAMES: [&str; 3] = ["node", "mvm", "tar"];

/// Install the three stand-in links in one fixed PATH folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeStandInNodePrograms({ folder, programs: { node, mvm, tar } });
/// ```
pub fn install_stand_ins(bin_dir: &Path) {
    // What: Make the fixed PATH folder if it is not there.
    // Why:  The links land inside it before any child starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(binDir, { recursive: true });
    // ```
    create_dir_all(bin_dir).expect("the stand-in PATH folder is made");
    // What: Read the compiled stand-in binary's absolute path.
    // Why:  Each link target is the same native program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = process.execPath;
    // ```
    let target: &str = env!("CARGO_BIN_EXE_check_guest_deferred_origin_stand_in");
    // What: Link each program name to the one native stand-in binary.
    // Why:  The stand-in reads the invoked link's basename to learn its role.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) await symlink(target, join(binDir, name));
    // ```
    for name in STAND_IN_NAMES {
        // What: Build one link path inside the fixed PATH folder.
        // Why:  PATH lookup resolves the program name to this link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = join(binDir, name);
        // ```
        let link_path = bin_dir.join(name);
        symlink(target, link_path).expect("the stand-in link is made");
    }
}
