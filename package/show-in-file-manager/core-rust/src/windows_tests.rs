//! Tests of Windows selection and folder fallback.
//!
//! The tests ask the real shell which item Explorer has selected,
//! and close every window they opened.

use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

use monochromatic_waiting_in_tests::wait_for;

use windows::Win32::System::Com::{
    CLSCTX_ALL,
    CoCreateInstance,
    IDispatch,
};
use windows::Win32::System::Variant::{
    VARIANT,
    VARIANT_0_0,
    VT_I4,
};
use windows::Win32::UI::Shell::{
    Folder,
    Folder2,
    FolderItem,
    FolderItems,
    IShellFolderViewDual,
    IShellWindows,
    IWebBrowser2,
    ShellWindows,
};
use windows::core::{
    BSTR,
    IUnknown,
    Interface,
};

use super::ComApartment;
use crate::{
    Answer,
    ShowError,
    Shown,
    show_in_file_manager,
};

/// How many files each naming pattern contributes to the fixture folder.
const FILES_PER_NAME_KIND: usize = 40;
/// How many naming patterns the fixture folder holds.
const NAME_KINDS: usize = 5;
/// The invented files in the fixture folder,
/// derived from the two counts above.
const INVENTED_FILE_COUNT: usize = FILES_PER_NAME_KIND * NAME_KINDS;

/// One Explorer window and what the shell says it shows.
struct ExplorerWindow {
    /// The window's handle,
    /// used to tell it from windows open before a call.
    handle: isize,
    /// The folder the window shows,
    /// when the window is a folder window.
    folder: Option<String>,
    /// The paths the window has selected.
    selected: Vec<String>,
}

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

/// Closes every Explorer window opened after the baseline when the test ends.
struct WindowGuard {
    /// The shell window collection.
    shell: IShellWindows,
    /// The window handles that were open before the test.
    baseline: Vec<isize>,
}

/// Closes windows the test opened when it ends,
/// also after a failed assertion.
impl Drop for WindowGuard {
    /// What:
    ///     `drop` closes every Explorer window not in the baseline.
    /// Why:
    ///     no window the test opened stays behind on the runner.
    fn drop(&mut self) {
        close_windows_outside(&self.shell, &self.baseline);
    }
}

/// What:
///     `invented_file_names` builds the fixture folder's names with spaces,
///     commas,
///     equals signs and Japanese letters.
/// Why:
///     Explorer's old command line breaks on each of these,
///     and the fixture holds a fixed count of invented files.
fn invented_file_names() -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for index in 0..FILES_PER_NAME_KIND {
        names.push(format!("song {index:03} space.mp3"));
        names.push(format!("song,{index:03},comma.mp3"));
        names.push(format!("song={index:03}=equals.mp3"));
        names.push(format!("日本語の歌 {index:03}.mp3"));
        names.push(format!("歌 {index:03}, equals=space 日本語.mp3"));
    }
    assert_eq!(names.len(), INVENTED_FILE_COUNT);
    return names;
}

/// What:
///     `fixture_folder` creates a fresh folder beside the test executable.
/// Why:
///     the repository keeps scratch under its build directory and never under the system temporary directory.
fn fixture_folder() -> PathBuf {
    let mut path: PathBuf = std::env::current_exe().expect("the test executable has a path");
    path.pop();
    path.push(format!(
        "show-in-file-manager-windows-{}",
        std::process::id()
    ));
    if path.exists() {
        std::fs::remove_dir_all(&path).expect("the stale fixture folder is removed");
    }
    std::fs::create_dir_all(&path).expect("the fixture folder is created");
    return path;
}

/// What:
///     `variant_i32` wraps an index as the COM integer variant that shell collections take.
/// Why:
///     `FolderItems::Item` and `IShellWindows::Item` take a VARIANT index.
fn variant_i32(value: i32) -> VARIANT {
    let mut variant: VARIANT = VARIANT::default();
    let header: &mut VARIANT_0_0 = unsafe { &mut variant.Anonymous.Anonymous };
    header.vt = VT_I4;
    header.Anonymous.lVal = value;
    return variant;
}

/// What:
///     `open_shell_windows` creates the shell's window collection through COM.
/// Why:
///     tests ask the shell itself which item each Explorer window has selected.
fn open_shell_windows() -> IShellWindows {
    let shell: IShellWindows =
        unsafe { CoCreateInstance(&ShellWindows, None::<&IUnknown>, CLSCTX_ALL) }
            .expect("ShellWindows opens");
    return shell;
}

/// What:
///     `window_information` reads one shell window's handle,
///     folder path and selected item paths.
/// Why:
///     the test compares the reported selection with the file it asked to show.
fn window_information(window: &IDispatch) -> Option<ExplorerWindow> {
    let browser: IWebBrowser2 = match window.cast() {
        Ok(browser) => browser,
        Err(_) => return None,
    };
    // SAFETY: the shell window is a live browser window.
    let handle: isize = match unsafe { browser.HWND() } {
        Ok(handle) => handle.0,
        Err(_) => return None,
    };
    // SAFETY: the browser window belongs to this thread's COM apartment.
    let document_dispatch: IDispatch = match unsafe { browser.Document() } {
        Ok(document) => document,
        Err(_) => return None,
    };
    let document: IShellFolderViewDual = match document_dispatch.cast() {
        Ok(document) => document,
        Err(_) => return None,
    };
    let folder_path: Option<String> = folder_path(&document);
    let items: FolderItems = match unsafe { document.SelectedItems() } {
        Ok(items) => items,
        Err(_) => return None,
    };
    let count: i32 = match unsafe { items.Count() } {
        Ok(count) => count,
        Err(_) => return None,
    };
    let mut selected: Vec<String> = Vec::new();
    for index in 0..count {
        let variant: VARIANT = variant_i32(index);
        // SAFETY: the collection is live and `index` is within its count.
        let item: FolderItem = match unsafe { items.Item(&variant) } {
            Ok(item) => item,
            Err(_) => return None,
        };
        // SAFETY: the item is a live shell item.
        let path: BSTR = match unsafe { item.Path() } {
            Ok(path) => path,
            Err(_) => return None,
        };
        selected.push(path.display().to_string());
    }
    return Some(ExplorerWindow {
        handle,
        folder: folder_path,
        selected,
    });
}

/// What:
///     `folder_path` reads a folder window's path from its document when the shell offers it.
/// Why:
///     the selection check needs the selected items alone,
///     so a failing folder path does not hide a window.
fn folder_path(document: &IShellFolderViewDual) -> Option<String> {
    let shell_folder: Folder = match unsafe { document.Folder() } {
        Ok(found) => found,
        Err(_) => return None,
    };
    let folder2: Folder2 = match shell_folder.cast() {
        Ok(found) => found,
        Err(_) => return None,
    };
    let folder_item: FolderItem = match unsafe { folder2.Self_() } {
        Ok(item) => item,
        Err(_) => return None,
    };
    // SAFETY: the folder item is a live shell item.
    let path: BSTR = match unsafe { folder_item.Path() } {
        Ok(path) => path,
        Err(_) => return None,
    };
    return Some(path.display().to_string());
}

/// What:
///     `explorer_windows` reads every folder window the shell currently lists.
/// Why:
///     tests filter by window handle to see only the window one call opened.
fn explorer_windows(shell: &IShellWindows) -> Vec<ExplorerWindow> {
    let count: i32 = unsafe { shell.Count() }.unwrap_or_default();
    let mut windows: Vec<ExplorerWindow> = Vec::new();
    for index in 0..count {
        let variant: VARIANT = variant_i32(index);
        // SAFETY: the collection is live and `index` is within its count.
        let dispatch: IDispatch = match unsafe { shell.Item(&variant) } {
            Ok(dispatch) => dispatch,
            Err(_) => continue,
        };
        if let Some(window) = window_information(&dispatch) {
            windows.push(window);
        }
    }
    return windows;
}

/// What:
///     `handles_of` lists the window handles in a list of Explorer windows.
/// Why:
///     a call's baseline is the handles before the call.
fn handles_of(windows: &[ExplorerWindow]) -> Vec<isize> {
    let mut handles: Vec<isize> = Vec::new();
    for window in windows {
        handles.push(window.handle);
    }
    return handles;
}

/// What:
///     `path_matches` compares two Windows paths without regard to letter case.
/// Why:
///     Explorer may return a drive letter in a different case than the fixture path.
fn path_matches(
    selected: &str,
    expected: &str,
) -> bool {
    return selected.to_lowercase() == expected.to_lowercase();
}

/// What:
///     `close_windows_outside` closes every Explorer window whose handle is not in `keep`.
/// Why:
///     the test closes every window it opened and leaves windows open before it alone.
fn close_windows_outside(
    shell: &IShellWindows,
    keep: &[isize],
) {
    let count: i32 = unsafe { shell.Count() }.unwrap_or_default();
    let mut closing: Vec<IDispatch> = Vec::new();
    for index in 0..count {
        let variant: VARIANT = variant_i32(index);
        // SAFETY: the collection is live and `index` is within its count.
        let dispatch: IDispatch = match unsafe { shell.Item(&variant) } {
            Ok(dispatch) => dispatch,
            Err(_) => continue,
        };
        let browser: IWebBrowser2 = match dispatch.cast() {
            Ok(browser) => browser,
            Err(_) => continue,
        };
        // SAFETY: the browser window is a live shell window.
        let handle: isize = match unsafe { browser.HWND() } {
            Ok(handle) => handle.0,
            Err(_) => continue,
        };
        if !keep.contains(&handle) {
            closing.push(dispatch);
        }
    }
    for dispatch in closing {
        let browser: IWebBrowser2 = match dispatch.cast() {
            Ok(browser) => browser,
            Err(_) => continue,
        };
        // SAFETY: the browser window is a live shell window being closed.
        let _ = unsafe { browser.Quit() };
    }
}

/// Diagnostic dump of one shell window for the temporary debugging run.
fn diagnose_window(window: &IDispatch) -> String {
    let browser: IWebBrowser2 = match window.cast() {
        Ok(browser) => browser,
        Err(error) => return format!("cast browser: {error}"),
    };
    let handle: isize = match unsafe { browser.HWND() } {
        Ok(handle) => handle.0,
        Err(error) => return format!("hwnd: {error}"),
    };
    let mut out: String = format!("handle={handle} ");
    let document_dispatch: IDispatch = match unsafe { browser.Document() } {
        Ok(document) => document,
        Err(error) => return out + &format!("document: {error}"),
    };
    let document: IShellFolderViewDual = match document_dispatch.cast() {
        Ok(document) => document,
        Err(error) => return out + &format!("cast document: {error}"),
    };
    let items: FolderItems = match unsafe { document.SelectedItems() } {
        Ok(items) => items,
        Err(error) => return out + &format!("selecteditems: {error}"),
    };
    let count: i32 = match unsafe { items.Count() } {
        Ok(count) => count,
        Err(error) => return out + &format!("count: {error}"),
    };
    out.push_str(&format!("count={count} "));
    for index in 0..count {
        let variant: VARIANT = variant_i32(index);
        match unsafe { items.Item(&variant) } {
            Ok(item) => match unsafe { item.Path() } {
                Ok(path) => out.push_str(&format!("item{index}={} ", path.display())),
                Err(error) => out.push_str(&format!("item{index} path: {error} ")),
            },
            Err(error) => out.push_str(&format!("item{index}: {error} ")),
        }
    }
    return out;
}

/// What:
///     `wait_for_selection` waits until a new Explorer window selects one item matching `expected_file`.
/// Why:
///     Explorer finishes opening and selecting after the shell call returns,
///     so the test waits for the shell's state and never for a fixed time.
fn wait_for_selection(
    shell: &IShellWindows,
    baseline: &[isize],
    expected_file: &Path,
) -> Vec<String> {
    let expected: String = expected_file.display().to_string();
    let started: Instant = Instant::now();
    loop {
        let windows: Vec<ExplorerWindow> = explorer_windows(shell);
        let mut selected: Vec<String> = Vec::new();
        let mut found_window: bool = false;
        for window in &windows {
            if baseline.contains(&window.handle) {
                continue;
            }
            found_window = true;
            for path in &window.selected {
                selected.push(path.clone());
            }
        }
        if found_window && selected.len() == 1 && path_matches(&selected[0], &expected) {
            return selected;
        }
        if started.elapsed() > Duration::from_secs(3) {
            let count: i32 = unsafe { shell.Count() }.unwrap_or_default();
            let mut details: Vec<String> = Vec::new();
            for index in 0..count {
                let variant: VARIANT = variant_i32(index);
                if let Ok(dispatch) = unsafe { shell.Item(&variant) } {
                    details.push(diagnose_window(&dispatch));
                }
            }
            panic!("no selection after 3s; windows={details:?} baseline={baseline:?}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// What:
///     `wait_for_folder` waits until a new Explorer window shows `expected_folder`.
/// Why:
///     the fallback opens the folder alone,
///     and its window appears after the answer.
fn wait_for_folder(
    shell: &IShellWindows,
    baseline: &[isize],
    expected_folder: &Path,
) {
    let expected: String = expected_folder.display().to_string();
    let what: String = format!("Explorer to show {expected}");
    wait_for(&what, || {
        let windows: Vec<ExplorerWindow> = explorer_windows(shell);
        for window in &windows {
            if baseline.contains(&window.handle) {
                continue;
            }
            let Some(folder): Option<&str> = window.folder.as_deref() else {
                continue;
            };
            if path_matches(folder, &expected) {
                return Some(());
            }
        }
        return None;
    });
    return;
}

/// What:
///     `selects_the_chosen_files_and_opens_the_folder_where_the_shell_refuses` builds the two hundred file folder,
///     calls the public function for some of them,
///     asks the shell which item is selected,
///     and checks the folder fallback for a missing file.
/// Why:
///     this is the proof on a Windows runner that the selected item is the song whatever its name is.
#[test]
fn selects_the_chosen_files_and_opens_the_folder_where_the_shell_refuses() {
    let com: ComApartment = ComApartment::enter().expect("COM starts on the test thread");
    let shell: IShellWindows = open_shell_windows();
    let initial: Vec<isize> = handles_of(&explorer_windows(&shell));
    let fixture: FixtureFolder = FixtureFolder {
        path: fixture_folder(),
    };
    let _windows_guard: WindowGuard = WindowGuard {
        shell: shell.clone(),
        baseline: initial,
    };
    let folder: &Path = &fixture.path;
    let names: Vec<String> = invented_file_names();
    for name in &names {
        std::fs::write(folder.join(name), b"").expect("a fixture file is written");
    }
    let debug_file: PathBuf = folder.join(&names[0]);
    if !debug_file.as_os_str().is_empty() {
        let debug_baseline: Vec<isize> = handles_of(&explorer_windows(&shell));
        let debug_direct: Result<(), String> = super::select_item(&debug_file);
        std::thread::sleep(Duration::from_secs(1));
        let debug_windows: Vec<ExplorerWindow> = explorer_windows(&shell);
        let mut debug_selected: Vec<String> = Vec::new();
        let mut debug_folders: Vec<String> = Vec::new();
        for window in &debug_windows {
            if debug_baseline.contains(&window.handle) {
                continue;
            }
            debug_folders.push(match &window.folder {
                Some(found) => found.clone(),
                None => "none".to_string(),
            });
            for path in &window.selected {
                debug_selected.push(path.clone());
            }
        }
        let script: &str = "$shell = New-Object -ComObject Shell.Application; foreach ($w in $shell.Windows()) { try { Write-Output ('PSWINDOW folder=' + $w.Document.Folder.Self.Path + ' count=' + $w.Document.SelectedItems().Count) } catch { Write-Output ('PSERROR ' + $_.Exception.Message) } }";
        let output: std::process::Output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .expect("powershell runs");
        let ps_text: String = String::from_utf8_lossy(&output.stdout).to_string();
        close_windows_outside(&shell, &debug_baseline);
        panic!(
            "direct staying thread: {debug_direct:?} selected={debug_selected:?} folders={debug_folders:?} ps={ps_text:?}"
        );
    }
    let mut chosen: Vec<&String> = Vec::new();
    for kind in 0..NAME_KINDS {
        let first: usize = kind * FILES_PER_NAME_KIND;
        chosen.push(&names[first]);
        let last: usize = first + FILES_PER_NAME_KIND - 1;
        chosen.push(&names[last]);
    }
    for name in &chosen {
        let file: PathBuf = folder.join(name);
        let baseline: Vec<isize> = handles_of(&explorer_windows(&shell));
        let (sender, receiver) = mpsc::channel::<Answer>();
        show_in_file_manager(&file, None, move |answer: Answer| {
            let _ = sender.send(answer);
        })
        .expect("the worker thread starts");
        let answer: Answer = receiver.recv().expect("the answer arrives");
        if answer != Ok(Shown::Selected) {
            let direct_now: Result<(), String> = super::select_item(&file);
            close_windows_outside(&shell, &baseline);
            panic!(
                "answer {answer:?} direct {direct_now:?} for {}",
                file.display()
            );
        }
        let selected_paths: Vec<String> = wait_for_selection(&shell, &baseline, &file);
        close_windows_outside(&shell, &baseline);
        assert_eq!(
            selected_paths.len(),
            1,
            "selected count for {}",
            file.display()
        );
        let expected: String = file.display().to_string();
        assert!(
            path_matches(&selected_paths[0], &expected),
            "selected {} for {}",
            selected_paths[0],
            expected
        );
    }
    let missing: PathBuf = folder.join("missing file, = 日本語.mp3");
    let baseline: Vec<isize> = handles_of(&explorer_windows(&shell));
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(&missing, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    wait_for_folder(&shell, &baseline, folder);
    close_windows_outside(&shell, &baseline);
    assert_eq!(
        answer,
        Ok(Shown::FolderOpened),
        "fallback answer for a missing file"
    );
    drop(com);
}

/// What:
///     `reports_a_path_with_no_folder` calls the public function on a drive root.
/// Why:
///     a path with no parent folder comes back as `NoFolder` without opening a file manager.
#[test]
fn reports_a_path_with_no_folder() {
    let root: &Path = Path::new("C:\\");
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(root, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    assert_eq!(answer, Err(ShowError::NoFolder(root.to_path_buf())));
}
