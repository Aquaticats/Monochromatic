//! The fcitx input method a hidden KWin session starts:
//! the test's choices,
//! KWin's `kwinrc` input-method line and the checks of its desktop and input-method files,
//! and the session's fcitx profile and config files that make its input method active.

/// A borrowed path.
/// What:
///     `Path` is a path someone else owns,
///     the sibling of `PathBuf`.
/// Why:
///     The session's settings folder is only named and joined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;

/// What:
///     Which desktop file KWin starts as its input method.
/// Why:
///     Plasma recommends `Fcitx 5`,
///     and the newest way is the experimental Wayland launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FcitxStart = 'fcitx5' | 'waylandLauncher';
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FcitxStart {
    /// Start `fcitx5` itself,
    /// the `org.fcitx.Fcitx5.desktop` entry.
    #[default]
    Fcitx5,
    /// Start `fcitx5-wayland-launcher.desktop`,
    /// which hands a second Wayland connection to the running fcitx.
    WaylandLauncher,
}

/// What:
///     What a test asks a hidden KWin with fcitx to be.
///     The fields default to an empty `kwinrc`,
///     `Fcitx 5`,
///     `pinyin` and scale 1.
/// Why:
///     A test names only what differs from the desktop's usual choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FcitxOptions = { kwinConfiguration?: string; start?: FcitxStart; inputMethod?: string; scale?: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct FcitxOptions<'a> {
    /// Extra KWin settings written to `kwinrc`.
    pub kwin_configuration: &'a str,
    /// Which fcitx desktop file KWin runs.
    pub start: FcitxStart,
    /// The input method named as the default in the session's fcitx profile,
    /// `pinyin` or `shuangpin`.
    pub input_method: &'a str,
    /// The output scale,
    /// 1,
    /// 1.5 or 2.
    pub scale: f64,
}

/// What:
///     The usual fcitx session:
///     `Fcitx 5`,
///     Pinyin and scale 1.
/// Why:
///     A test that names no choices gets the desktop's recommended input method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaults: FcitxOptions = { kwinConfiguration: '', start: FcitxStart.Fcitx5, inputMethod: 'pinyin', scale: 1 };
/// ```
impl Default for FcitxOptions<'_> {
    /// The defaults above.
    fn default() -> Self {
        return Self {
            kwin_configuration: "",
            start: FcitxStart::Fcitx5,
            input_method: "pinyin",
            scale: 1.0,
        };
    }
}

/// What:
///     `fcitx_kwin_rc` checks that fcitx5's chosen desktop file and input method file exist
///     and returns `kwinrc` with KWin's `InputMethod` line appended.
/// Why:
///     KWin starts the chosen fcitx launcher only when `kwinrc` names its desktop file
///     and the session's profile names an installed input method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fcitxKwinRc(options: FcitxOptions): string;
/// ```
pub(crate) fn fcitx_kwin_rc(options: FcitxOptions<'_>) -> String {
    let desktop_file = match options.start {
        FcitxStart::Fcitx5 => "/usr/share/applications/org.fcitx.Fcitx5.desktop",
        FcitxStart::WaylandLauncher => "/usr/share/applications/fcitx5-wayland-launcher.desktop",
    };
    assert!(
        Path::new(desktop_file).is_file(),
        "a fcitx hidden-KWin session names the desktop file {desktop_file}, which is not there; install \
             fcitx5 and fcitx5-chinese-addons"
    );
    let input_method_file = format!(
        "/usr/share/fcitx5/inputmethod/{}.conf",
        options.input_method
    );
    assert!(
        Path::new(&input_method_file).is_file(),
        "the session's fcitx profile names {} but {input_method_file} is not there; install \
             fcitx5-chinese-addons",
        options.input_method
    );
    let mut kwin_rc = String::from(options.kwin_configuration);
    if !kwin_rc.is_empty() && !kwin_rc.ends_with('\n') {
        kwin_rc.push('\n');
    }
    kwin_rc.push_str(&format!("[Wayland]\nInputMethod={desktop_file}\n"));
    return kwin_rc;
}

/// What:
///     `write_fcitx_settings` writes the session's fcitx profile and config into `settings/fcitx5`,
///     naming `input_method` as the default and making it active by default.
/// Why:
///     Fcitx reads its default input method and active state from those two files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFcitxSettings(settings: Path, inputMethod: string): void;
/// ```
pub(crate) fn write_fcitx_settings(
    settings: &Path,
    input_method: &str,
) {
    let fcitx_settings = settings.join("fcitx5");
    std::fs::create_dir_all(&fcitx_settings).expect("make the session's fcitx settings folder");
    // What:     The profile names `keyboard-us` and the chosen Chinese input method, with it first.
    // Why:      Fcitx reads its default input method from this profile by the value `DefaultIM`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(fcitxSettings, 'profile'), `[Groups/0]...DefaultIM=${inputMethod}...`);
    // ```
    let profile = format!(
        "[Groups/0]\nName=Default\nDefault Layout=us\nDefaultIM={input_method}\n\n\
                 [Groups/0/Items/0]\nName=keyboard-us\nLayout=\n\n\
                 [Groups/0/Items/1]\nName={input_method}\nLayout=\n\n\
                 [GroupOrder]\n0=Default\n"
    );
    std::fs::write(fcitx_settings.join("profile"), profile)
        .expect("write the session's fcitx profile");
    // What:     The session's fcitx starts with its named input method active.
    // Why:      Without `ActiveByDefault` fcitx passes the first keys to the layout's
    //           keyboard-us until a trigger key switches to Pinyin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(fcitxSettings, 'config'), '[Behavior]\nActiveByDefault=True\n');
    // ```
    std::fs::write(
        fcitx_settings.join("config"),
        "[Behavior]\nActiveByDefault=True\n",
    )
    .expect("write the session's fcitx config");
}
