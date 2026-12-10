//! What:
//!  Write a fixture's configuration file with the mode the root modes' reader requires,
//!  so the mask a control's own shell carries decides nothing about it.
//! Why:
//!  The configuration names the datasets root acts on,
//!  and `crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::file_only_root_may_write` refuses a file carrying a group or other write bit,
//!  while `std::fs::write` takes a new file's mode from the process's umask:
//!  a runner's shell carries 022,
//!  a fresh shell on a rented machine carries 002,
//!  which wrote 0664 and refused a configuration nothing was wrong with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeAFixtureConfigurationOnlyThisAccountMayWrite(places.configuration, document); // 0644, whatever the umask
//! ```

/// What:
///  `PermissionsExt` adds `from_mode` to `std::fs::Permissions`,
///  which is how a mode is stated rather than inherited.
/// Why:
///  A file written and then given its mode carries the one mode the reader requires,
///  whatever mask the process that wrote it runs under.
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` is a borrowed filesystem path of raw OS bytes,
///  whose siblings are `PathBuf` and `&str`.
/// Why:
///  The caller hands the path it holds and this module only borrows it.
use std::path::Path;

/// The mode every fixture's configuration carries:
/// a file this account alone writes and every reader may read.
const CONFIGURATION_MODE: u32 = 0o644;

/// What:
///  Write `text` to `path` and give the file the mode every fixture's configuration carries,
///  making the folder it sits in when that folder is not there.
/// Why:
///  Every fixture that writes a configuration a root mode reads wants exactly this,
///  and one helper keeps them from each stating the mode and each forgetting it.
/// Gotcha:
///  The write and the mode are two steps of one file,
///  so a reader that looked between them would see the mode the mask gave;
///  every reader here reads after the control wrote,
///  and a configuration is refused rather than trusted when its mode is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAFixtureConfigurationOnlyThisAccountMayWrite(path: string, text: string): void {
///   mkdirSync(dirname(path), { recursive: true });
///   writeFileSync(path, text);
///   chmodSync(path, 0o644); // not the process's umask
/// }
/// ```
pub(crate) fn write_a_fixture_configuration_only_this_account_may_write(
    path: &Path,
    text: &str,
) {
    // What: `parent` is the file's folder,
    //  `&Option` borrows the answer rather than taking it,
    //  and the arm runs only where `path` names a folder above itself.
    // Why: a configuration a control names under a folder it has not made yet is written where the control meant,
    //  rather than failing on a missing folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (dirname(path)) { mkdirSync(dirname(path), { recursive: true }); }
    // ```
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("a configuration file's folder");
    }
    // What: `std::fs::write` creates the file or replaces what it holds,
    //  `.as_bytes()` lends the text's bytes,
    //  and `expect` ends the control with the message it is given where the write fails.
    // Why: the fixture's document is the subject of every control that reads it,
    //  so a write that failed stops the control here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, text); // a failure throws
    // ```
    std::fs::write(path, text.as_bytes()).expect("a fixture configuration");
    // What: `Permissions::from_mode` builds the permission value `CONFIGURATION_MODE` names,
    //  and `set_permissions` applies it to the file,
    //  which is the one step that takes the mode out of the shell's hands.
    // Why: `file_only_root_may_write` refuses a group or other write bit,
    //  so a file left at 0664 is refused as another account's rather than read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o644);
    // ```
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(CONFIGURATION_MODE))
        .expect("a fixture configuration's mode");
}
