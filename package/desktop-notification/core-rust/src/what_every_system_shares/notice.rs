//! What an app says of itself and of one notification,
//! the same on every system.

/// What:
///     `AppIdentity` names the app to the desktop.
///     `String` is an owned text (its sibling `&str` is a borrowed view,
///     which could not travel to a notifier's thread).
/// Why:
///     A notification shows the app's name and icon,
///     and the desktop entry ties it to the installed app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppIdentity = { desktopEntry: string; appName: string; appIcon: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppIdentity {
    /// The macOS bundle identifier,
    /// as in the bundle's `Info.plist`.
    pub bundle_identifier: String,
    /// The Windows AppUserModelID,
    /// for example `Company.Product`.
    pub windows_app_user_model_id: String,
    /// The Windows URI scheme every toast's body opens,
    /// for example `org.example.app`,
    /// or `None` for a toast body that opens the app itself.
    /// The library registers `scheme:bring-to-front` under `HKCU\Software\Classes` when the app passes one.
    pub windows_toast_body_scheme: Option<String>,
    /// A file holding the app's icon,
    /// for a system that wants a file and not a name:
    /// on Windows the executable or an `.ico` for the Start menu shortcut.
    /// `Option<PathBuf>` is "a path or nothing".
    pub icon_file: Option<std::path::PathBuf>,
    /// The desktop file name without `.desktop`,
    /// for example `org.example.player`.
    pub desktop_entry: String,
    /// The name shown in the header.
    pub app_name: String,
    /// The icon name shown in the header,
    /// used when the desktop file is not installed.
    pub app_icon: String,
}

/// How much a notification asks for attention;
/// an `enum` is TypeScript's union of names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Urgency {
    /// Waits in the list.
    Low,
    /// Shown as notifications usually are.
    Normal,
    /// Something the person has to know about now.
    ///
    /// Linux:
    /// sent as the urgency byte 2.
    /// The specification says such a notification should not expire by itself,
    /// and Plasma pops it up in do not disturb too,
    /// unless the person switched that off.
    ///
    /// Windows and macOS:
    /// posted exactly as `Normal` is.
    /// Their louder ways each need something more:
    /// Windows' `urgent` scenario breaks through only as the person's settings for the app allow,
    /// macOS' time sensitive level is a capability the app's signing has to carry,
    /// and its critical level an entitlement Apple approves.
    Critical,
}

/// Whether the desktop may play a sound for a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    /// The desktop decides.
    Allowed,
    /// No sound.
    Silent,
}

/// How long a notification stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lifetime {
    /// Until the app withdraws it or the person dismisses it.
    UntilWithdrawn,
    /// The desktop takes it away by its own rule.
    GoesByItself,
}

/// What pressing a button does to its notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterPress {
    /// It stays and can be pressed again.
    Stays,
    /// It goes,
    /// and no further press is heard.
    Goes,
}

/// One button of a notification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    /// What the callback is given when this button is pressed.
    pub key: String,
    /// The words on the button.
    pub label: String,
}

/// What:
///     `Channel` is one kind of a program's notifications,
///     as the person meets it.
///     A `struct` is a record type,
///     TypeScript's object type.
///     Its texts are owned `String`s (their sibling `&str` only borrows one),
///     so a channel travels to a notifier's thread with its notice.
/// Why:
///     The desktop keeps switches for each kind:
///     whether it pops up and whether it stays in the history.
///     The program that posts says these five things and the crate creates the channel,
///     as an Android app creates its own.
///
/// Linux only,
/// and only Plasma has anything to create.
/// Windows and macOS leave all of it unused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Channel = { name: string; title: string; description: string; icon: string; startsWithoutPopUp: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Channel {
    /// Which kind it is,
    /// never shown:
    /// the name of its `<name>.notifyrc` file and of the person's switches.
    /// ASCII letters,
    /// digits,
    /// `.`,
    /// `-` and `_`,
    /// beginning with a letter or a digit;
    /// any other name is refused,
    /// and the notification is posted without a channel.
    pub name: String,
    /// The words System Settings lists the channel by.
    pub title: String,
    /// The sentence that says what the channel is for.
    pub description: String,
    /// The icon name System Settings shows beside the title,
    /// empty for none.
    pub icon: String,
    /// `bool` is TypeScript's `boolean`.
    /// Whether its notifications go to the history without a pop-up,
    /// until the person switches the pop-up on.
    pub starts_without_pop_up: bool,
}

/// One notification.
/// `Vec<Button>` is a growable list (its sibling `&[Button]` only borrows one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// The bold line.
    pub title: String,
    /// The text under it,
    /// empty when the title says all.
    pub body: String,
    /// How much it asks for attention.
    pub urgency: Urgency,
    /// What:
    ///     `channel` is the kind of notification this is,
    ///     or nothing.
    ///     `Option<Channel>` is "a channel or nothing",
    ///     `Some(…)` or `None`.
    /// Why:
    ///     The person can then switch this kind on and off apart from the app's other kinds.
    ///     It is said here and not in `AppIdentity`,
    ///     because one program may send several kinds through one `Poster`,
    ///     which keeps the one identity it was built with.
    ///
    /// Linux only:
    /// its name is sent as the hint `x-kde-appname`,
    /// which Plasma reads as the name of a `<name>.notifyrc` file,
    /// and the crate creates that file where it is missing.
    /// Without a channel the hint is left out.
    /// Windows and macOS send nothing of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channel?: Channel;
    /// ```
    pub channel: Option<Channel>,
    /// Whether it may make a sound.
    pub sound: Sound,
    /// How long it stays.
    pub lifetime: Lifetime,
    /// Its buttons,
    /// left out where the server draws none.
    pub buttons: Vec<Button>,
    /// What a press does to it.
    pub after_press: AfterPress,
}

/// Whether the person lets this app notify them,
/// as far as the system says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// The system has no such permission,
    /// or has no way to say (a plain Linux desktop).
    NothingToAsk,
    /// The person allowed it.
    Allowed,
    /// The person was not asked yet.
    NotAsked,
    /// The person refused it.
    Refused,
}
