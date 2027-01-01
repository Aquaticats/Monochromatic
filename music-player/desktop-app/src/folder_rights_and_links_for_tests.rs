//! What a test does to a real folder to make the system refuse it or give no answer about it,
//! by the means each system has:
//! permission bits and symbolic links on Unix,
//! access lists and junctions on Windows.

/// Import the borrowed and the owned path type.
/// What:
///     `Path` is a borrowed path,
///     as a `string` somebody lent;
///     its owned sibling `PathBuf` is one this code keeps.
/// Why:
///     The helpers take borrowed paths and the guards keep their own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `EVERYONE` is the identifier Windows gives the group every account is in;
///     the `*` tells `icacls` that an identifier follows and not a name.
/// Why:
///     A refusal for everyone holds for the account that runs the tests,
///     whose name is then not asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVERYONE = '*S-1-1-0';
/// ```
#[cfg(windows)]
const EVERYONE: &str = "*S-1-1-0";

/// What:
///     `spelled_natively` rebuilds a path from its parts,
///     so every separator in it is Windows' own.
///     `collect` joins the parts into the type named after `->`.
/// Why:
///     The tests name files with `/`,
///     which `icacls` and `mklink` read as the start of an option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spelledNatively = (path: string): string => path.split('/').join('\\');
/// ```
#[cfg(windows)]
fn spelled_natively(path: &Path) -> PathBuf {
    return path.components().collect();
}

/// What:
///     `run` starts a program of Windows and ends the test if it reports a failure.
///     `Command` is a program about to be started,
///     and `&mut` lends it to be changed while it runs.
/// Why:
///     A refusal or a link that was not made would leave a test that proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(command: Command): void { if (command.outputSync().status !== 0) throw new Error(); }
/// ```
#[cfg(windows)]
fn run(command: &mut std::process::Command) {
    // `output` waits for the program and keeps what it printed, for the message.
    let output: std::process::Output = command.output().expect("the Windows program starts");
    assert!(
        output.status.success(),
        "{command:?}: {}",
        String::from_utf8_lossy(&output.stdout)
    );
}

/// What:
///     `refuse` adds an entry to the access list of `path` that denies `rights` to everyone.
///     On a folder `(OI)(CI)` hands the entry down to the files and folders in it.
/// Why:
///     Windows has no permission bits;
///     an access list is how it refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(path: string, rights: string): void
/// ```
#[cfg(windows)]
fn refuse(
    path: &Path,
    rights: &str,
) {
    // `if` is used as a value here: a folder hands the entry down, a file cannot.
    let handed_down: &str = if path.is_dir() { "(OI)(CI)" } else { "" };
    run(std::process::Command::new("icacls")
        .arg(spelled_natively(path))
        .arg("/deny")
        .arg(format!("{EVERYONE}:{handed_down}({rights})")));
}

/// What:
///     `allow_again` removes the denying entries of everyone from the access list of `path`.
/// Why:
///     The temporary folder cannot be removed or changed back while the refusal stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowAgain(path: string): void
/// ```
#[cfg(windows)]
fn allow_again(path: &Path) {
    run(std::process::Command::new("icacls")
        .arg(spelled_natively(path))
        .arg("/remove:d")
        .arg(EVERYONE));
}

/// What:
///     `set_mode` sets the Unix permission bits of `path`;
///     `u32` is a whole number without a sign,
///     the type the bits have (not `i32`,
///     not `u8`).
///     The `use` inside the body brings in the Unix-only method `from_mode`.
/// Why:
///     The bits are how Unix refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setMode = (path: string, mode: number) => fs.chmodSync(path, mode);
/// ```
#[cfg(unix)]
fn set_mode(
    path: &Path,
    mode: u32,
) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    return std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode));
}

/// What:
///     A folder nobody may list or ask about,
///     or a file nobody may read,
///     open again when this value goes out of scope (`Drop`).
///     The one field has no name and holds the path.
/// Why:
///     The temporary folder cannot be removed while a folder in it is locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Locked implements Disposable { constructor(private path: string) {} }
/// ```
pub(crate) struct Locked(PathBuf);

/// What:
///     `impl Locked` holds the ways to lock.
/// Why:
///     Each makes the refusal and the value that takes it back in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // static methods of `Locked`
/// ```
impl Locked {
    /// What:
    ///     `new` takes every right to read,
    ///     write and add from `path`;
    ///     `0o000` is the number with no permission bit,
    ///     and `RD,RA,WD,AD` are Windows' names for reading,
    ///     asking,
    ///     writing and adding.
    ///     Exactly one of the two `#[cfg]` blocks is compiled.
    /// Why:
    ///     The player has to meet a real refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static take(path: string): Locked
    /// ```
    pub(crate) fn new(path: &Path) -> Locked {
        #[cfg(unix)]
        set_mode(path, 0o000).expect("locked");
        #[cfg(windows)]
        refuse(
            path,
            if path.is_dir() {
                "RD,RA,WD,AD"
            } else {
                "RD,WD,AD"
            },
        );
        // `to_path_buf` copies the borrowed path into one this value keeps.
        return Locked(path.to_path_buf());
    }

    /// What:
    ///     `without_search` lets `folder` be listed and nothing in it be asked about.
    ///     Unix only:
    ///     Windows always answers about an entry to whoever may list the folder it is in,
    ///     so it has no such folder.
    /// Why:
    ///     A denied drive looks like this from the folder above it on macOS and Linux.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withoutSearch(folder: string): Locked
    /// ```
    #[cfg(unix)]
    pub(crate) fn without_search(folder: &Path) -> Locked {
        set_mode(folder, 0o600).expect("locked");
        return Locked(folder.to_path_buf());
    }
}

/// What:
///     `Drop` is what runs when a value goes out of scope,
///     also when a test fails.
/// Why:
///     It unlocks on the way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose](): void
/// ```
impl Drop for Locked {
    /// What:
    ///     `drop` gets `&mut self`,
    ///     the value itself lent for changing.
    /// Why:
    ///     The path to unlock is in it,
    ///     as `self.0`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose](): void
    /// ```
    fn drop(&mut self) {
        // `let _ =` throws the result away: a folder that is gone needs no unlocking.
        #[cfg(unix)]
        let _ = set_mode(&self.0, 0o700);
        #[cfg(windows)]
        allow_again(&self.0);
    }
}

/// What:
///     `take_writing_away` makes `folder` and the files directly in it refuse writes.
/// Why:
///     The read-only attribute of Windows does not stop a new file in a folder,
///     so setting it,
///     as `Permissions::set_readonly` does,
///     would refuse nothing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeWritingAway(folder: string): void
/// ```
pub(crate) fn take_writing_away(folder: &Path) {
    #[cfg(unix)]
    {
        set_mode(folder, 0o555).expect("the folder refuses writes");
        // `read_dir` gives the entries one by one; `filter_map` with `ok` leaves out those that failed.
        for entry in std::fs::read_dir(folder)
            .expect("the folder is listed")
            .filter_map(|entry| return entry.ok())
        {
            let _ = set_mode(&entry.path(), 0o444);
        }
    }
    // `WD,AD` are writing a file's data and adding to it, or a file and a folder to a folder.
    #[cfg(windows)]
    refuse(folder, "WD,AD");
}

/// What:
///     `writing_cannot_be_taken_away` says whether this account still writes into a folder
///     after `take_writing_away`,
///     as root does on Unix.
///     `bool` is true or false.
///     Its sibling `rights_cannot_be_taken_away` asks about listing,
///     which a Windows administrator passes while still being refused a write.
/// Why:
///     Such a run proves nothing about a refused write,
///     so a test that needs one ends at once and says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writingCannotBeTakenAway(): boolean
/// ```
pub(crate) fn writing_cannot_be_taken_away() -> bool {
    let tree = crate::refresh_test_support::TempTree::new("writing-probe");
    take_writing_away(&tree.root);
    // `is_ok` is true if the file was made.
    let writes: bool = std::fs::write(tree.path("probe"), b"x").is_ok();
    give_writing_back(&tree.root);
    if writes {
        // `eprintln!` prints a line to the error output, which the test runner shows.
        eprintln!("skipped: this account writes into any folder, as root does");
    }
    return writes;
}

/// What:
///     `give_writing_back` undoes `take_writing_away`.
/// Why:
///     The tests go on to see a write work again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveWritingBack(folder: string): void
/// ```
pub(crate) fn give_writing_back(folder: &Path) {
    #[cfg(unix)]
    {
        set_mode(folder, 0o755).expect("the folder takes writes");
        for entry in std::fs::read_dir(folder)
            .expect("the folder is listed")
            .filter_map(|entry| return entry.ok())
        {
            let _ = set_mode(&entry.path(), 0o644);
        }
    }
    #[cfg(windows)]
    allow_again(folder);
}

/// What:
///     `take_listing_away` keeps `folder` from being listed,
///     while the files in it can still be opened by name.
/// Why:
///     A drive with a short failure looks like that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeListingAway(folder: string): void
/// ```
pub(crate) fn take_listing_away(folder: &Path) {
    #[cfg(unix)]
    set_mode(folder, 0o300).expect("no listing");
    // Only on the folder itself: nothing is handed down to the files.
    #[cfg(windows)]
    run(std::process::Command::new("icacls")
        .arg(spelled_natively(folder))
        .arg("/deny")
        .arg(format!("{EVERYONE}:(RD)")));
}

/// What:
///     `give_listing_back` undoes `take_listing_away`.
/// Why:
///     The temporary folder cannot be removed while it cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function giveListingBack(folder: string): void
/// ```
pub(crate) fn give_listing_back(folder: &Path) {
    #[cfg(unix)]
    set_mode(folder, 0o700).expect("listing again");
    #[cfg(windows)]
    allow_again(folder);
}

/// What:
///     `link_to` makes `link` lead to `target`,
///     which need not exist and may be the link itself.
///     Unix makes a symbolic link.
///     Windows makes a junction,
///     a folder that leads to another one,
///     because an account without administrator rights may not make a symbolic link there.
/// Why:
///     A link that leads in a circle gives no answer,
///     and one that leads nowhere is not there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linkTo = (target: string, link: string) => fs.symlinkSync(target, link, 'junction');
/// ```
pub(crate) fn link_to(
    target: &Path,
    link: &Path,
) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).expect("the link is made");
    // `mklink` is built into `cmd`; `/d` skips the person's startup commands.
    #[cfg(windows)]
    run(std::process::Command::new("cmd")
        .args(["/d", "/c", "mklink", "/J"])
        .arg(spelled_natively(link))
        .arg(spelled_natively(target)));
}
