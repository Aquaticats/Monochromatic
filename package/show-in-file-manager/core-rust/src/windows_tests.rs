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
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW,
    MSG,
    PM_REMOVE,
    PeekMessageW,
    TranslateMessage,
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
/// The invented file selected for a screenshot,
/// halfway through the folder.
const MIDDLE_FILE_INDEX: usize = INVENTED_FILE_COUNT / 2;

/// One Explorer window and what the shell says it shows.
struct ExplorerWindow {
    /// The window's handle,
    /// used to close the windows a test opened.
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
///     Explorer's old command line broke on each of these,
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
    let folder_path: Option<String> = match folder_path(&document) {
        Some(found) => Some(found),
        None => location_folder_path(&browser),
    };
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
///     the selection check needs the folder path as well as the selected items.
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
///     `location_folder_path` reads a folder window's path from its browser location URL.
/// Why:
///     the folder object may not offer its path,
///     and the location URL still names the displayed folder.
fn location_folder_path(browser: &IWebBrowser2) -> Option<String> {
    // SAFETY: the browser window belongs to this thread's COM apartment.
    let url: BSTR = match unsafe { browser.LocationURL() } {
        Ok(url) => url,
        Err(_) => return None,
    };
    let text: String = url.display().to_string();
    let rest: &str = text.strip_prefix("file:///")?;
    return Some(rest.replace('/', "\\"));
}

/// What:
///     `explorer_windows` reads every folder window the shell currently lists.
/// Why:
///     tests filter by folder path and selected item to tolerate tab reuse of one handle.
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
///     the guard closes any window that is not in the baseline.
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
///     the guard closes every window the test opened and leaves earlier windows alone.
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

/// What:
///     `close_fixture_windows` closes every Explorer window that shows one of the fixture folders.
/// Why:
///     Windows puts folders into tabs of one window,
///     so a handle may stand for several folders and the folder path decides.
fn close_fixture_windows(
    shell: &IShellWindows,
    folders: &[PathBuf],
) {
    let mut expected: Vec<String> = Vec::new();
    for folder in folders {
        expected.push(folder.display().to_string());
    }
    let fixture_windows: Vec<ExplorerWindow> = explorer_windows(shell);
    let mut handles: Vec<isize> = Vec::new();
    for window in &fixture_windows {
        let Some(window_folder): Option<&str> = window.folder.as_deref() else {
            continue;
        };
        for folder_text in &expected {
            if path_matches(window_folder, folder_text) && !handles.contains(&window.handle) {
                handles.push(window.handle);
            }
        }
    }
    let count: i32 = unsafe { shell.Count() }.unwrap_or_default();
    let mut closing: Vec<IDispatch> = Vec::new();
    let mut quitting_handles: Vec<isize> = Vec::new();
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
        if handles.contains(&handle) && !quitting_handles.contains(&handle) {
            quitting_handles.push(handle);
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
    let what: String = "Explorer to close the fixture windows".to_string();
    let _closed: () = wait_for(&what, || {
        let listed_windows: Vec<ExplorerWindow> = explorer_windows(shell);
        for window in &listed_windows {
            let Some(window_folder): Option<&str> = window.folder.as_deref() else {
                continue;
            };
            for folder_text in &expected {
                if path_matches(window_folder, folder_text) {
                    return None;
                }
            }
        }
        return Some(());
    });
    return;
}

/// What:
///     `wait_for_selected_window` waits until an Explorer window of `folder` selects `file`.
/// Why:
///     Explorer finishes opening and selecting after the call returns,
///     and tab reuse means the folder path and selection decide,
///     not the handle.
fn wait_for_selected_window(
    shell: &IShellWindows,
    folder: &Path,
    file: &Path,
) {
    let folder_text: String = folder.display().to_string();
    let file_text: String = file.display().to_string();
    let what: String = format!("Explorer to select {file_text}");
    let selected: Vec<String> = wait_for(&what, || {
        let listed_windows: Vec<ExplorerWindow> = explorer_windows(shell);
        for window in &listed_windows {
            let Some(window_folder): Option<&str> = window.folder.as_deref() else {
                continue;
            };
            if !path_matches(window_folder, &folder_text) {
                continue;
            }
            if window.selected.len() == 1 && path_matches(&window.selected[0], &file_text) {
                return Some(window.selected.clone());
            }
        }
        return None;
    });
    assert_eq!(selected.len(), 1);
    return;
}

/// What:
///     `wait_for_folder_window` waits until an Explorer window shows `folder`.
/// Why:
///     the fallback opens the folder alone,
///     and its window appears after the answer.
fn wait_for_folder_window(
    shell: &IShellWindows,
    folder: &Path,
) {
    let folder_text: String = folder.display().to_string();
    let what: String = format!("Explorer to show {folder_text}");
    let _shown: () = wait_for(&what, || {
        let listed_windows: Vec<ExplorerWindow> = explorer_windows(shell);
        for window in &listed_windows {
            let Some(window_folder): Option<&str> = window.folder.as_deref() else {
                continue;
            };
            if path_matches(window_folder, &folder_text) {
                return Some(());
            }
        }
        return None;
    });
    return;
}

/// What:
///     `show_and_wait_selected` calls the public function and waits until the shell agrees.
/// Why:
///     every successful call must both answer `Selected` and leave the file selected in Explorer.
fn show_and_wait_selected(
    shell: &IShellWindows,
    file: &Path,
) {
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(file, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    assert_eq!(answer, Ok(Shown::Selected), "answer for {}", file.display());
    let parent: &Path = file.parent().expect("a fixture file has a parent folder");
    wait_for_selected_window(shell, parent, file);
    return;
}

/// What:
///     `take_screenshot` captures the runner's screen when the screenshot folder is set.
/// Why:
///     the proof records whether the selected row is visible and the window is in front.
fn take_screenshot(name: &str) {
    let Some(folder): Option<std::ffi::OsString> =
        std::env::var_os("SHOW_IN_FILE_MANAGER_SCREENSHOT_DIR")
    else {
        return;
    };
    let folder_path: PathBuf = PathBuf::from(folder);
    std::fs::create_dir_all(&folder_path).expect("the screenshot folder is created");
    let target: PathBuf = folder_path.join(name);
    std::thread::sleep(Duration::from_millis(1200));
    let script: String = format!(
        "Add-Type -AssemblyName System.Windows.Forms; Add-Type -AssemblyName System.Drawing; $b=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $bmp=New-Object System.Drawing.Bitmap $b.Width,$b.Height; $g=[System.Drawing.Graphics]::FromImage($bmp); $g.CopyFromScreen($b.Location,[System.Drawing.Point]::Empty,$b.Size); $bmp.Save('{}',[System.Drawing.Imaging.ImageFormat]::Png); $g.Dispose(); $bmp.Dispose()",
        target.display()
    );
    let status: std::process::ExitStatus = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .expect("powershell starts for the screenshot");
    assert!(status.success(), "screenshot {name} is written");
    return;
}

/// What:
///     `selects_the_chosen_files_and_opens_the_folder_where_the_shell_refuses` builds the two hundred file folder,
///     calls the public function for some names with no other Explorer window and with another folder open,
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
        path: fixture_folder("target"),
    };
    let other_fixture: FixtureFolder = FixtureFolder {
        path: fixture_folder("other"),
    };
    let _windows_guard: WindowGuard = WindowGuard {
        shell: shell.clone(),
        baseline: initial,
    };
    let folder: &Path = &fixture.path;
    let other_folder: &Path = &other_fixture.path;
    let folders: [PathBuf; 2] = [folder.to_path_buf(), other_folder.to_path_buf()];
    let names: Vec<String> = invented_file_names();
    for name in &names {
        std::fs::write(folder.join(name), b"").expect("a fixture file is written");
    }
    let other_file: PathBuf = other_folder.join("other song, equals=日本語.mp3");
    std::fs::write(&other_file, b"").expect("the other fixture file is written");
    let mut chosen: Vec<&String> = Vec::new();
    for kind in 0..NAME_KINDS {
        let first: usize = kind * FILES_PER_NAME_KIND;
        chosen.push(&names[first]);
        let last: usize = first + FILES_PER_NAME_KIND - 1;
        chosen.push(&names[last]);
    }
    let debug_file: PathBuf = folder.join(&names[0]);
    let debug_file_two: PathBuf = folder.join(&names[1]);
    if !debug_file.as_os_str().is_empty() {
        let debug_baseline: Vec<isize> = handles_of(&explorer_windows(&shell));
        let debug_direct: Result<(), String> = super::select_item(&debug_file);
        std::thread::sleep(Duration::from_secs(2));
        let debug_windows_one: Vec<ExplorerWindow> = explorer_windows(&shell);
        let mut selected_one: Vec<String> = Vec::new();
        for window in &debug_windows_one {
            for path in &window.selected {
                selected_one.push(path.clone());
            }
        }
        close_windows_outside(&shell, &debug_baseline);
        let debug_direct_two: Result<(), String> = super::select_item(&debug_file_two);
        let until: Instant = Instant::now() + Duration::from_secs(3);
        let mut message: MSG = MSG::default();
        while Instant::now() < until {
            while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.0 != 0 {
                unsafe {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let debug_windows_two: Vec<ExplorerWindow> = explorer_windows(&shell);
        let mut selected_two: Vec<String> = Vec::new();
        for window in &debug_windows_two {
            for path in &window.selected {
                selected_two.push(path.clone());
            }
        }
        close_windows_outside(&shell, &debug_baseline);
        panic!(
            "direct: first {debug_direct:?} selected_one={selected_one:?}; second {debug_direct_two:?} selected_two={selected_two:?}"
        );
    }
    for name in &chosen {
        let file: PathBuf = folder.join(name);
        show_and_wait_selected(&shell, &file);
        close_fixture_windows(&shell, &folders);
    }
    let middle_file: PathBuf = folder.join(&names[MIDDLE_FILE_INDEX]);
    show_and_wait_selected(&shell, &middle_file);
    take_screenshot("without-another-folder.png");
    close_fixture_windows(&shell, &folders);
    let missing: PathBuf = folder.join("missing file, = 日本語.mp3");
    let (sender, receiver) = mpsc::channel::<Answer>();
    show_in_file_manager(&missing, None, move |answer: Answer| {
        let _ = sender.send(answer);
    })
    .expect("the worker thread starts");
    let answer: Answer = receiver.recv().expect("the answer arrives");
    wait_for_folder_window(&shell, folder);
    close_fixture_windows(&shell, &folders);
    assert_eq!(
        answer,
        Ok(Shown::FolderOpened),
        "fallback answer for a missing file"
    );
    for name in &chosen {
        show_and_wait_selected(&shell, &other_file);
        let file: PathBuf = folder.join(name);
        show_and_wait_selected(&shell, &file);
        close_fixture_windows(&shell, &folders);
    }
    show_and_wait_selected(&shell, &other_file);
    show_and_wait_selected(&shell, &middle_file);
    take_screenshot("with-another-folder.png");
    close_fixture_windows(&shell, &folders);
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
