//! The `--input-method` value:
//!  which fcitx program to start,
//!  and whether the session's private profile names a Chinese input method.

/// The way fcitx is started.
///
/// What:
///      `pub enum InputMethodLaunch { Fcitx5, Launcher }`.
///  `Fcitx5` starts `/usr/bin/fcitx5` as `org.fcitx.Fcitx5.desktop` names it;
///  `Launcher` starts fcitx's `fcitx5-wayland-launcher --reopen` beside the running fcitx
///  and lets it hand over a Wayland connection of its own.
/// Why:
///       The two launch methods behave differently on a compositor,
///  and the owner wants both measured;
///  the plain Fcitx 5 desktop entry stays the default because fcitx documents it as the
///  recommended choice and calls the launcher experimental.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodLaunch = "fcitx5" | "launcher";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMethodLaunch {
    /// Start fcitx directly,
    /// as the `Fcitx 5` desktop entry does.
    Fcitx5,
    /// Start fcitx's Wayland launcher with `--reopen`.
    Launcher,
}

/// The Chinese input method a private fcitx profile makes the default.
///
/// What:
///      `pub enum InputMethodProfile { None, Pinyin, Shuangpin }`.
///  `Pinyin` and `Shuangpin` both come from `fcitx5-chinese-addons`;
///  the `pinyin` addon serves both input method names.
/// Why:
///       Without a profile naming one,
///      fcitx starts with only `keyboard-us`,
///  so typing `nihao` would never compose Chinese;
///  the owner types with Pinyin and asked that Shuangpin be tried once Pinyin works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodProfile = "none" | "pinyin" | "shuangpin";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMethodProfile {
    /// Leave fcitx's default keyboard-only profile.
    None,
    /// Make Pinyin the default input method.
    Pinyin,
    /// Make Shuangpin the default input method.
    Shuangpin,
}

/// One parsed `--input-method` choice.
///
/// What:
///      `pub struct InputMethodChoice { pub launch: InputMethodLaunch, pub profile: InputMethodProfile }`.
///  Both fields are plain copied enums,
///  so the choice is cheap to pass through startup.
/// Why:
///       The launch method and the profile are independent:
///  either launch method can write either profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InputMethodChoice = { launch: InputMethodLaunch; profile: InputMethodProfile };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputMethodChoice {
    /// How fcitx is started.
    pub launch: InputMethodLaunch,
    /// Which profile the private `fcitx5/profile` carries.
    pub profile: InputMethodProfile,
}

/// Parse an `--input-method` value by the words it carries.
///
/// What:
///      `pub fn parse(value: &str) -> Result<InputMethodChoice, String>`.
///  A word holding `launcher` chooses the launcher;
///  a word holding `shuangpin` or `pinyin` chooses that profile;
///  anything else names the choices in the error.
/// Why:
///       The desktop entry names (`org.fcitx.Fcitx5.desktop`,
///  `fcitx5-wayland-launcher.desktop`),
///  the plain words (`fcitx`,
///      `launcher`,
///      `pinyin`,
///      `shuangpin`)
///  and their joined forms all describe the same two independent choices,
///  so one rule accepts every way a test or a person spells them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseInputMethod(value: string): InputMethodChoice {
///   const word = value.trim().toLowerCase();
///   if (!/^(fcitx5?|launcher|pinyin|shuangpin|org\.fcitx\.fcitx5)([-.:](desktop|pinyin|shuangpin|launcher))*$/.test(word)) throw new Error(...);
///   return { launch: word.includes("launcher") ? "launcher" : "fcitx5", profile: word.includes("shuangpin") ? "shuangpin" : word.includes("pinyin") ? "pinyin" : "none" };
/// }
/// ```
pub fn parse(value: &str) -> Result<InputMethodChoice, String> {
    let lowered = value.trim().to_ascii_lowercase();
    if lowered.is_empty() {
        return Err(choices_message(value));
    }
    let known_words = [
        "fcitx",
        "fcitx5",
        "launcher",
        "wayland",
        "pinyin",
        "shuangpin",
        "org.fcitx.fcitx5",
        "org.fcitx.fcitx5.desktop",
        "fcitx5-wayland-launcher",
        "fcitx5-wayland-launcher.desktop",
        "fcitx-wayland-launcher",
        "fcitx-wayland-launcher.desktop",
    ];
    let mut recognized = false;
    for word in known_words {
        if lowered == word {
            recognized = true;
            break;
        }
    }
    let joined_parts = lowered.split(['-', ':', '.']);
    let mut parts_valid = true;
    for part in joined_parts {
        let is_known_part = matches!(
            part,
            "fcitx"
                | "fcitx5"
                | "launcher"
                | "wayland"
                | "pinyin"
                | "shuangpin"
                | "org"
                | "desktop"
        );
        if !is_known_part {
            parts_valid = false;
            break;
        }
    }
    if !recognized && !parts_valid {
        return Err(choices_message(value));
    }
    let launch = if lowered.contains("launcher") {
        InputMethodLaunch::Launcher
    } else {
        InputMethodLaunch::Fcitx5
    };
    let profile = if lowered.contains("shuangpin") {
        InputMethodProfile::Shuangpin
    } else if lowered.contains("pinyin") {
        InputMethodProfile::Pinyin
    } else {
        InputMethodProfile::None
    };
    return Ok(InputMethodChoice {
        launch,
        profile,
    });
}

/// Build the one error line for an unknown input method name.
///
/// What:
///      `fn choices_message(value: &str) -> String`.
/// Why:
///       Every refusal names the value and the ready answers so a caller can correct it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const choicesMessage = (value: string) => `unknown input method ${value}; use fcitx, launcher, pinyin, shuangpin or launcher-pinyin`;
/// ```
fn choices_message(value: &str) -> String {
    return format!(
        "unknown input method {value:?}; use fcitx (Fcitx 5), launcher (Fcitx 5 Wayland Launcher), \
         pinyin or fcitx-pinyin (Fcitx 5 with Pinyin), shuangpin, or launcher-pinyin and \
         launcher-shuangpin for the launcher"
    );
}

/// The input method name a profile adds to the private fcitx profile.
///
/// What:
///      `pub fn input_method_name(self) -> Option<&'static str>`.
///  `Some("pinyin")` or `Some("shuangpin")` for a profile,
///  `None` when the profile is fcitx's own default.
/// Why:
///       Both the profile file and its error message name the same entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inputMethodName = (p: InputMethodProfile) => p === "none" ? undefined : p;
/// ```
#[must_use]
pub fn input_method_name(profile: InputMethodProfile) -> Option<&'static str> {
    match profile {
        InputMethodProfile::None => return None,
        InputMethodProfile::Pinyin => return Some("pinyin"),
        InputMethodProfile::Shuangpin => return Some("shuangpin"),
    }
}

/// A short label for the launch method,
/// used in logs and errors.
///
/// What:
///      `pub fn launch_label(launch: InputMethodLaunch) -> &'static str`.
/// Why:
///       Startup messages say which of the two ways ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const launchLabel = (l: InputMethodLaunch) => l === "launcher" ? "fcitx5-wayland-launcher" : "org.fcitx.Fcitx5";
/// ```
#[must_use]
pub fn launch_label(launch: InputMethodLaunch) -> &'static str {
    match launch {
        InputMethodLaunch::Fcitx5 => return "org.fcitx.Fcitx5",
        InputMethodLaunch::Launcher => return "fcitx5-wayland-launcher",
    }
}

/// Unit tests for the value grammar.
#[cfg(test)]
#[path = "input_method_choice_tests.rs"]
mod tests;
