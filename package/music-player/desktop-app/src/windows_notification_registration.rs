//! The player makes itself known to Windows' notifications,
//! once in a run,
//! before its first notification.
//!
//! The entry is a registry key of the player's own for the current person,
//! with the player's name and the path of its icon.
//! It shows nowhere by itself,
//! so nobody is asked.
//! On Linux and macOS there is nothing to do,
//! and in a test run nothing is written.

/// What:
///     `register_before_a_notification` is called by every notifier right before it shows something.
///     The first call of a run does the work and later calls return at once;
///     a call that comes while the first one works waits for it.
///     `pub(crate)` means "for this program only".
/// Why:
///     Without the entry Windows shows nothing.
///     Every caller is a notifier's own thread,
///     so the window never waits for the registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const registerBeforeANotification = once(registerThisPlayer);
/// ```
pub(crate) fn register_before_a_notification() {
    // What:
    //     `#[cfg(all(windows, not(test)))]` compiles the block only for Windows and never into the unit tests.
    // Why:
    //     No test writes the registry of whoever runs it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.platform === 'win32' && !isTest) { ... }
    // ```
    #[cfg(all(windows, not(test)))]
    {
        /// What:
        ///     `std::sync::Once` is a flag that lets a function run one time,
        ///     also with several threads asking.
        ///     `static` is one value for the whole program;
        ///     `::new()` makes it not yet run.
        /// Why:
        ///     Four notifiers,
        ///     one registration.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// let registered = false;
        /// ```
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(register_this_player);
    }
}

/// What:
///     `register_this_player` writes the icon into the player's own folder
///     and asks the notification crate to register the player,
///     which writes only an entry that is missing or different.
///     A test of the built program has named a folder of its own and is left alone.
///     A failure is logged and the notification then answers that there is no service.
/// Why:
///     A toast shows a picture from a picture file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registerThisPlayer(): void
/// ```
#[cfg(all(windows, not(test)))]
fn register_this_player() {
    // A test of the binary links this library without `cfg(test)` and fills this slot first.
    if crate::identity::is_a_test_run() {
        return;
    }
    /// What:
    ///     `include_bytes!` puts the file's bytes into the program while it is built.
    /// Why:
    ///     The installed program is one file,
    ///     so the icon travels inside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import icon from '../asset/music-player.ico' with { type: 'bytes' };
    /// ```
    const ICON: &[u8] = include_bytes!("../asset/music-player.ico");
    // What:
    //     `config_dir()` answers `Option<PathBuf>`, a path or nothing; `.and_then` goes on only with a path,
    //     `.join` adds a file name, `.then_some` hands the path on only when the file holds the icon.
    //     `std::fs::read(..).is_ok_and(..)` is "it could be read and is the same"; `||` writes only otherwise.
    //     `create_dir_all` makes the folder on a first run; `.and_then` then writes.
    // Why:
    //     The file is written once, and again only when the icon changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!sameContents(file, icon)) writeFileSync(file, icon);
    // ```
    let icon_file = crate::identity::config_dir().and_then(|folder| {
        let file = folder.join("notification-icon.ico");
        let there = std::fs::read(&file).is_ok_and(|held| return held == ICON)
            || std::fs::create_dir_all(&folder)
                .and_then(|()| return std::fs::write(&file, ICON))
                .inspect_err(|error| tracing::warn!(error = %error, "the notification icon could not be written"))
                .is_ok();
        return there.then_some(file);
    });
    // What:
    //     `AppIdentity` is the notification crate's record of who the app is; `String::new()` is an empty text,
    //     `.to_string()` an owned copy of a built-in one.
    // Why:
    //     Windows reads the id, the name and the icon; the other fields are for other systems.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const who = { windowsAppUserModelId: ID, appName: NAME, iconFile };
    // ```
    let who = monochromatic_desktop_notification::notice::AppIdentity {
        windows_toast_body_scheme: Some(crate::identity::WINDOWS_TOAST_BODY_SCHEME.to_string()),
        bundle_identifier: String::new(),
        windows_app_user_model_id: crate::identity::WINDOWS_APP_USER_MODEL_ID.to_string(),
        icon_file,
        desktop_entry: String::new(),
        app_name: crate::identity::APP_NAME.to_string(),
        app_icon: String::new(),
    };
    // What:
    //     `match` takes the `Result` apart: `Ok(wrote)` or `Err(error)`.
    // Why:
    //     The log says whether something was written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { const wrote = register(who); } catch (error) { warn(error); }
    // ```
    match monochromatic_desktop_notification::windows::register(&who) {
        Ok(wrote) => tracing::info!(wrote, "the player is registered for Windows notifications"),
        Err(error) => {
            tracing::warn!(error = %error, "the player could not register for Windows notifications")
        }
    }
    // A click on a toast's body opens the scheme given beside the identity, which starts this
    // program again with no songs. Any page or program can call a scheme, so the address carries
    // no data: it only brings the player to the front.
    match std::env::current_exe() {
        Ok(executable) => match monochromatic_desktop_notification::windows::register_toast_body_scheme(&who, &executable) {
            Ok(wrote) => tracing::info!(wrote, "the toast click scheme is registered"),
            Err(error) => {
                tracing::warn!(error = %error, "the toast click scheme could not be registered")
            }
        },
        Err(error) => tracing::warn!(error = %error, "the player's own path could not be read for the toast click scheme"),
    }
}
