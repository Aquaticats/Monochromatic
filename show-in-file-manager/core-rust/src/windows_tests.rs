//! Tests of the Windows command line text and the real Explorer selection.
//!
//! The selection is asked through a PowerShell process of its own,
//! so no COM thread of the test has to pump messages,
//! and every Explorer window the test opened is closed again.

use std::os::windows::process::CommandExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};
use std::sync::mpsc;

use monochromatic_waiting_in_tests::wait_for;

use crate::{
    Answer,
    ShowError,
    Shown,
    show_in_file_manager,
};

/// How many files each naming pattern contributes to the fixture folder.
const FILES_PER_NAME_KIND: usize = 20;
/// How many naming patterns the fixture folder holds.
const NAME_KINDS: usize = 10;
/// The invented files in the fixture folder,
/// derived from the two counts above.
const INVENTED_FILE_COUNT: usize = FILES_PER_NAME_KIND * NAME_KINDS;

/// The PowerShell script that prints the selected paths of one folder's windows.
const QUERY_SELECTION: &str = r#"
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$folder = [string]$env:SHOW_IN_FILE_MANAGER_FOLDER
$shell = New-Object -ComObject Shell.Application
foreach ($window in @($shell.Windows())) {
  try {
    $shown = [string]$window.Document.Folder.Self.Path
    if ($shown -and $shown.ToLower() -eq $folder.ToLower()) {
      foreach ($item in @($window.Document.SelectedItems())) {
        Write-Output ([string]$item.Path)
      }
    }
  } catch {}
}
"#;

/// The PowerShell script that prints the folders of all open Explorer windows.
const QUERY_FOLDERS: &str = r#"
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$shell = New-Object -ComObject Shell.Application
foreach ($window in @($shell.Windows())) {
  try {
    $shown = [string]$window.Document.Folder.Self.Path
    if ($shown) {
      Write-Output $shown
    }
  } catch {}
}
"#;

/// The PowerShell script that closes the Explorer windows showing the named folders.
const CLOSE_FIXTURE_WINDOWS: &str = r#"
$ErrorActionPreference = 'Stop'
$folders = ([string]$env:SHOW_IN_FILE_MANAGER_FOLDERS).Split('|')
$shell = New-Object -ComObject Shell.Application
foreach ($window in @($shell.Windows())) {
  try {
    $shown = [string]$window.Document.Folder.Self.Path
    if ($shown) {
      foreach ($folder in $folders) {
        if ($shown.ToLower() -eq $folder.ToLower()) {
          $window.Quit()
          break
        }
      }
    }
  } catch {}
}
"#;

/// The PowerShell script that tells whether this session has a desktop.
const QUERY_DESKTOP: &str = r#"
Write-Output ([Environment]::UserInteractive)
"#;

/// The fixture folder and its invented files.
struct FixtureFolder {
    /// The folder path under the test target directory.
    path: PathBuf,
}

/// Removes the fixture folder when the test ends.
impl Drop for FixtureFolder {
    /// What:
    ///     `drop` deletes the fixture folder and its invented files.
    /// Why:
    ///     tests leave no files in the build directory.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// Closes every Explorer window showing a fixture folder when the test ends.
struct WindowGuard {
    /// The fixture folders whose Explorer windows the test closes.
    folders: Vec<PathBuf>,
}

/// Closes fixture windows when the test ends,
/// also after a failed assertion.
impl Drop for WindowGuard {
    /// What:
    ///     `drop` runs the close script once for the fixture folders.
    /// Why:
    ///     no window the test opened stays behind on the runner.
    fn drop(&mut self) {
        let joined: String = join_folders(&self.folders);
        let _ = run_powershell(
            CLOSE_FIXTURE_WINDOWS,
            &[("SHOW_IN_FILE_MANAGER_FOLDERS", joined)],
        );
    }
}

/// What:
///     `invented_file_names` builds the fixture folder's names with spaces,
///     commas,
///     equals signs,
///     Japanese letters,
///     `&`,
///     `%`,
///     `#`,
///     apostrophes and `(1)`.
/// Why:
///     Explorer's old command line broke on several of these,
///     and the fixture holds a fixed count of invented files.
fn invented_file_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for index in 0..FILES_PER_NAME_KIND {
        names.push(format!("song {index:03} space.mp3"));
        names.push(format!("song,{index:03},comma.mp3"));
        names.push(format!("song={index:03}=equals.mp3"));
        names.push(format!("日本語の歌 {index:03}.mp3"));
        names.push(format!("歌 {index:03}, equals=space 日本語.mp3"));
        names.push(format!("song&{index:03}&amp.mp3"));
        names.push(format!("song%{index:03}%percent.mp3"));
        names.push(format!("song#{index:03}#hash.mp3"));
        names.push(format!("song'{index:03}'quote.mp3"));
        names.push(format!("song (1) {index:03}.mp3"));
    }
    assert_eq!(names.len(), INVENTED_FILE_COUNT);
    return names;
}

/// What:
///     `fixture_folder` creates a fresh folder beside the test executable.
/// Why:
///     the repository keeps scratch under its build directory and never under the system temporary directory.
fn fixture_folder(label: &str) -> PathBuf {
    let mut path: PathBuf = std::env::current_exe().expect("the test executable has a path");
    path.pop();
    path.push(format!(
        "show-in-file-manager-windows-{label}-{}",
        std::process::id()
    ));
    if path.exists() {
        std::fs::remove_dir_all(&path).expect("the stale fixture folder is removed");
    }
    std::fs::create_dir_all(&path).expect("the fixture folder is created");
    return path;
}

/// What:
///     `join_folders` encodes folder paths into one `|`-separated environment value.
/// Why:
///     a Windows path cannot contain `|`,
///     so one environment value carries every fixture folder.
fn join_folders(folders: &[PathBuf]) -> String {
    let mut texts: Vec<String> = Vec::new();
    for folder in folders {
        texts.push(folder.display().to_string());
    }
    return texts.join("|");
}

/// What:
///     `run_powershell` runs one PowerShell script with the given environment values.
/// Why:
///     the shell's selection is asked in a process of its own,
///     and paths travel in environment variables so no name is parsed as code.
fn run_powershell(
    script: &str,
    environment: &[(&str, String)],
) -> Output {
    let mut command: Command = Command::new("powershell");
    command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    for (key, value) in environment {
        command.env(key, value);
    }
    return command.output().expect("powershell starts");
}

/// What:
///     `output_lines` splits PowerShell's standard output into non-empty lines.
/// Why:
///     each output line is one folder path or one selected file path.
fn output_lines(output: &Output) -> Vec<String> {
    let decoded: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&output.stdout);
    let text: String = decoded.trim_start_matches('\u{feff}').to_string();
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_string());
        }
    }
    return lines;
}

/// What:
///     `desktop_is_there` asks Windows whether this session is interactive.
/// Why:
///     the real selection check needs Explorer on a desktop,
///     and a machine without one still runs the command line text test.
fn desktop_is_there() -> bool {
    let output: Output = run_powershell(QUERY_DESKTOP, &[]);
    if !output.status.success() {
        return false;
    }
    let lines: Vec<String> = output_lines(&output);
    if lines.len() != 1 {
        return false;
    }
    return lines[0].to_lowercase() == "true";
}

/// What:
///     `selected_in_folder` asks the shell which paths the folder's window has selected.
/// Why:
///     the test checks Explorer's own answer rather than trusting the call's return.
fn selected_in_folder(folder: &Path) -> Vec<String> {
    let output: Output = run_powershell(
        QUERY_SELECTION,
        &[("SHOW_IN_FILE_MANAGER_FOLDER", folder.display().to_string())],
    );
    assert!(output.status.success(), "query selection succeeds");
    return output_lines(&output);
}

/// What:
///     `open_folders` asks the shell which folder paths its Explorer windows show.
/// Why:
///     the missing-file fallback must open the folder,
///     and the close wait must see the fixture windows gone.
fn open_folders() -> Vec<String> {
    let output: Output = run_powershell(QUERY_FOLDERS, &[]);
    assert!(output.status.success(), "query folders succeeds");
    return output_lines(&output);
}

/// What:
///     `path_matches` compares two Windows paths without regard to letter case.
/// Why:
///     Explorer may return a drive letter or folder name in a different case.
fn path_matches(
    left: &str,
    right: &str,
) -> bool {
    return left.to_lowercase() == right.to_lowercase();
}

/// What:
///     `close_fixture_windows` closes the fixture windows and waits until they are gone.
/// Why:
///     each case starts with no fixture window open,
///     and tab reuse makes the folder path decide which window to close.
fn close_fixture_windows(folders: &[PathBuf]) {
    let joined: String = join_folders(folders);
    let output: Output = run_powershell(
        CLOSE_FIXTURE_WINDOWS,
        &[("SHOW_IN_FILE_MANAGER_FOLDERS", joined)],
    );
    assert!(output.status.success(), "closing fixture windows succeeds");
    let what: String = "Explorer to close the fixture windows".to_string();
    let _closed: () = wait_for(&what, || {
        let shown: Vec<String> = open_folders();
        for folder in folders {
            let folder_text: String = folder.display().to_string();
            for window_folder in &shown {
                if path_matches(window_folder, &folder_text) {
                    return None;
                }
            }
        }
        return Some(());
    });
    return;
}

/// What:
///     `wait_for_selected` waits until the shell says the folder selects `file`.
/// Why:
///     Explorer applies the selection after the call returns.
fn wait_for_selected(
    folder: &Path,
    file: &Path,
) {
    let file_text: String = file.display().to_string();
    let what: String = format!("Explorer to select {file_text}");
    let _selected: () = wait_for(&what, || {
        let selected: Vec<String> = selected_in_folder(folder);
        if selected.len() == 1 && path_matches(&selected[0], &file_text) {
            return Some(());
        }
        return None;
    });
    return;
}

/// What:
///     `wait_for_folder` waits until the shell shows an Explorer window for `folder`.
/// Why:
///     the missing-file fallback opens the folder and returns before its window is listed.
fn wait_for_folder(folder: &Path) {
    let folder_text: String = folder.display().to_string();
    let what: String = format!("Explorer to show {folder_text}");
    let _shown: () = wait_for(&what, || {
        let shown: Vec<String> = open_folders();
        for window_folder in &shown {
            if path_matches(window_folder, &folder_text) {
                return Some(());
            }
        }
        return None;
    });
    return;
}

/// What:
///     `show_and_wait_selected` calls the public function and waits for the shell's selection.
/// Why:
///     every successful call must answer `Selected` and leave the file selected in Explorer.
fn show_and_wait_selected(file: &Path) {
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(file, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    assert_eq!(answer, Ok(Shown::Selected), "answer for {}", file.display());
    let parent: &Path = file.parent().expect("a fixture file has a parent folder");
    wait_for_selected(parent, file);
    return;
}

/// What:
///     `open_folder_window` opens a folder in Explorer and waits for its window.
/// Why:
///     a fresh runner session has not shown the folder in an Explorer window yet,
///     and the first window there opens the folder without applying `/select`;
///     the probe run 52055951266 showed the quoted form works after one plain folder open.
fn open_folder_window(folder: &Path) {
    let argument: String = format!("\"{}\"", folder.display());
    Command::new("explorer.exe")
        .raw_arg(argument.as_str())
        .spawn()
        .expect("explorer.exe starts for the folder window")
        .wait()
        .expect("explorer.exe ends for the folder window");
    wait_for_folder(folder);
    return;
}

/// What:
///     `warm_shell` opens the fixture folder once and waits for its window.
/// Why:
///     the probe run 52055951266 needed one folder window before `/select` selected a file.
fn warm_shell(folder: &Path) {
    open_folder_window(folder);
    return;
}

/// What:
///     `selection_argument_quotes_only_the_path_for_every_invented_name` checks the raw command line text.
/// Why:
///     Explorer needs `/select,"path"` with the quotes around the path alone for every name.
#[test]
fn selection_argument_quotes_only_the_path_for_every_invented_name() {
    let names: Vec<String> = invented_file_names();
    for name in &names {
        let path: PathBuf = PathBuf::from("C:\\music folder, equals=日本語").join(name);
        let argument: std::ffi::OsString = super::selection_argument(&path);
        let expected: String = format!("/select,\"{}\"", path.display());
        assert_eq!(
            argument.to_str(),
            Some(expected.as_str()),
            "command line for {}",
            path.display()
        );
    }
    let quote_path: PathBuf = PathBuf::from("C:\\music\\song'000'quote.mp3");
    let quote_argument: std::ffi::OsString = super::selection_argument(&quote_path);
    assert_eq!(
        quote_argument.to_str(),
        Some("/select,\"C:\\music\\song'000'quote.mp3\"")
    );
    return;
}

/// What:
///     `selects_the_chosen_files_with_and_without_another_window_and_falls_back_for_a_missing_file` runs the real selection.
/// Why:
///     this proves on a Windows desktop that every naming kind is selected,
///     that an open window on another folder does not stop it,
///     and that a missing file opens its folder and answers `FolderOpened`.
#[test]
fn selects_the_chosen_files_with_and_without_another_window_and_falls_back_for_a_missing_file() {
    if !desktop_is_there() {
        println!("no interactive desktop; only the command line text test ran");
        return;
    }
    let fixture: FixtureFolder = FixtureFolder {
        path: fixture_folder("target"),
    };
    let other_fixture: FixtureFolder = FixtureFolder {
        path: fixture_folder("other"),
    };
    let folder: &Path = &fixture.path;
    let other_folder: &Path = &other_fixture.path;
    let folders: Vec<PathBuf> = vec![folder.to_path_buf(), other_folder.to_path_buf()];
    let _guard: WindowGuard = WindowGuard {
        folders: folders.clone(),
    };
    let names: Vec<String> = invented_file_names();
    for name in &names {
        std::fs::write(folder.join(name), b"").expect("a fixture file is written");
    }
    let mut chosen: Vec<&String> = Vec::new();
    for kind in 0..NAME_KINDS {
        chosen.push(&names[kind * FILES_PER_NAME_KIND]);
    }
    warm_shell(folder);
    close_fixture_windows(&folders);
    for with_other in [false, true] {
        for name in &chosen {
            close_fixture_windows(&folders);
            if with_other {
                open_folder_window(other_folder);
            }
            let file: PathBuf = folder.join(name);
            show_and_wait_selected(&file);
            close_fixture_windows(&folders);
        }
    }
    let missing: PathBuf = folder.join("gone, equals=space 日本語.mp3");
    close_fixture_windows(&folders);
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(&missing, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    assert_eq!(answer, Ok(Shown::FolderOpened), "answer for missing file");
    wait_for_folder(folder);
    close_fixture_windows(&folders);
    return;
}

/// What:
///     `reports_a_path_with_no_folder` checks a drive root has no parent folder to open.
/// Why:
///     `NoFolder` is the answer for a path that names no folder.
#[test]
fn reports_a_path_with_no_folder() {
    let root: PathBuf = PathBuf::from("C:\\");
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(&root, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    assert_eq!(answer, Err(ShowError::NoFolder(root)));
    return;
}
