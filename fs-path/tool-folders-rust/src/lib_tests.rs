//! Tests of where one tool keeps its files,
//! for each system and for variables that name nothing usable.
//! The cases match those of the TypeScript twin `package/fs-path/tool-folders`.

use super::{
    Environment,
    PublisherPlacement,
    System,
    ToolFolders,
    tool_folders,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::PathBuf;

/// Tool name used by every fixture.
const TOOL: &str = "example";

/// Home folder of the cases on Linux and macOS.
const UNIX_HOME: &str = "/fixture/home";

/// Home folder of the cases on Windows.
const WINDOWS_HOME: &str = "C:\\Users\\example";

/// What Linux and macOS give when no variable names a folder.
fn unix_defaults() -> ToolFolders {
    return ToolFolders {
        config: Some(PathBuf::from(
            "/fixture/home/.config/monochromatic-dev/example",
        )),
        state: Some(PathBuf::from(
            "/fixture/home/.local/state/monochromatic-dev/example",
        )),
        data: Some(PathBuf::from(
            "/fixture/home/.local/share/monochromatic-dev/example",
        )),
        cache: Some(PathBuf::from(
            "/fixture/home/.cache/monochromatic-dev/example",
        )),
    };
}

/// What Windows gives when no variable names a folder.
fn windows_defaults() -> ToolFolders {
    return ToolFolders {
        config: Some(PathBuf::from(
            "C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\example",
        )),
        state: Some(PathBuf::from(
            "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\example",
        )),
        data: Some(PathBuf::from(
            "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\example",
        )),
        cache: Some(PathBuf::from(
            "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\example",
        )),
    };
}

/// Sets all four XDG variables to one value.
fn every_xdg(value: &str) -> Environment {
    return Environment {
        xdg_config_home: Some(OsString::from(value)),
        xdg_state_home: Some(OsString::from(value)),
        xdg_data_home: Some(OsString::from(value)),
        xdg_cache_home: Some(OsString::from(value)),
        ..Environment::default()
    };
}

/// Values of an XDG variable that name no folder on Windows:
/// nothing,
/// a relative path,
/// a path relative to the current folder of a drive,
/// and paths without a drive.
const NO_FOLDER_ON_WINDOWS: [&str; 5] = ["", "relative", "C:relative", "/c/caches", "\\caches"];

/// Linux and macOS give the folders below home and take only absolute XDG variables.
#[test]
fn unix_systems_keep_the_folders_below_home_and_take_only_absolute_xdg_variables() {
    for system in [System::XdgUnix, System::Macos] {
        for environment in [Environment::default(), every_xdg(""), every_xdg("relative")] {
            assert_eq!(
                tool_folders(
                    std::ffi::OsStr::new(TOOL),
                    PublisherPlacement::Everywhere,
                    system,
                    &environment,
                    Some(std::ffi::OsStr::new(UNIX_HOME)),
                ),
                unix_defaults(),
            );
        }
        let environment = Environment {
            xdg_config_home: Some(OsString::from("/xdg/config")),
            xdg_state_home: Some(OsString::from("/xdg/state/")),
            xdg_data_home: Some(OsString::from("/xdg/data")),
            xdg_cache_home: Some(OsString::from("/xdg/cache")),
            appdata: Some(OsString::from("/not/read")),
            local_appdata: Some(OsString::from("/not/read")),
        };
        assert_eq!(
            tool_folders(
                std::ffi::OsStr::new(TOOL),
                PublisherPlacement::Everywhere,
                system,
                &environment,
                Some(std::ffi::OsStr::new(UNIX_HOME)),
            ),
            ToolFolders {
                config: Some(PathBuf::from("/xdg/config/monochromatic-dev/example")),
                state: Some(PathBuf::from("/xdg/state/monochromatic-dev/example")),
                data: Some(PathBuf::from("/xdg/data/monochromatic-dev/example")),
                cache: Some(PathBuf::from("/xdg/cache/monochromatic-dev/example")),
            },
        );
    }
}

/// Windows takes the folders Windows names wherever they lie.
#[test]
fn windows_takes_the_folders_windows_names_wherever_they_lie() {
    let environment = Environment {
        appdata: Some(OsString::from("\\\\server\\profiles\\example\\Roaming")),
        local_appdata: Some(OsString::from("D:\\Local\\")),
        ..Environment::default()
    };
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::Everywhere,
            System::Windows,
            &environment,
            Some(std::ffi::OsStr::new(WINDOWS_HOME)),
        ),
        ToolFolders {
            config: Some(PathBuf::from(
                "\\\\server\\profiles\\example\\Roaming\\monochromatic-dev\\example",
            )),
            state: Some(PathBuf::from("D:\\Local\\monochromatic-dev\\example",)),
            data: Some(PathBuf::from("D:\\Local\\monochromatic-dev\\example",)),
            cache: Some(PathBuf::from("D:\\Local\\monochromatic-dev\\example",)),
        },
    );
}

/// Windows gives the usual folders below home when Windows names none.
#[test]
fn windows_gives_the_usual_folders_below_home_when_windows_names_none() {
    for value in NO_FOLDER_ON_WINDOWS {
        let mut environment = every_xdg(value);
        environment.appdata = Some(OsString::from(""));
        assert_eq!(
            tool_folders(
                std::ffi::OsStr::new(TOOL),
                PublisherPlacement::Everywhere,
                System::Windows,
                &environment,
                Some(std::ffi::OsStr::new(WINDOWS_HOME)),
            ),
            windows_defaults(),
            "XDG value was {value:?}",
        );
    }
}

/// An absolute XDG variable wins on Windows too.
#[test]
fn windows_lets_an_absolute_xdg_variable_win() {
    let environment = Environment {
        xdg_config_home: Some(OsString::from("E:\\config")),
        xdg_cache_home: Some(OsString::from("E:/cache")),
        appdata: Some(OsString::from("C:\\Users\\example\\AppData\\Roaming")),
        local_appdata: Some(OsString::from("C:\\Users\\example\\AppData\\Local")),
        ..Environment::default()
    };
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::Everywhere,
            System::Windows,
            &environment,
            Some(std::ffi::OsStr::new(WINDOWS_HOME)),
        ),
        ToolFolders {
            config: Some(PathBuf::from("E:\\config\\monochromatic-dev\\example",)),
            state: Some(PathBuf::from(
                "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\example",
            )),
            data: Some(PathBuf::from(
                "C:\\Users\\example\\AppData\\Local\\monochromatic-dev\\example",
            )),
            cache: Some(PathBuf::from("E:\\cache\\monochromatic-dev\\example",)),
        },
    );
}

/// Without an absolute variable or a home folder there is no folder.
#[test]
fn folders_are_none_without_an_absolute_root_or_home() {
    let none = ToolFolders::default();
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::Everywhere,
            System::Windows,
            &Environment::default(),
            None,
        ),
        none,
    );
    let relative = Environment {
        xdg_cache_home: Some(OsString::from("relative")),
        ..Environment::default()
    };
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::Everywhere,
            System::Windows,
            &relative,
            None,
        ),
        none,
    );
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::Everywhere,
            System::XdgUnix,
            &Environment::default(),
            None,
        ),
        none,
    );
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::Everywhere,
            System::Macos,
            &relative,
            None,
        ),
        none,
    );
}

/// With the publisher on Windows alone,
/// Linux and macOS keep the folder directly below the cache root.
#[test]
fn windows_only_placement_keeps_the_unix_cache_folder_without_the_publisher() {
    let windows_environment = Environment {
        local_appdata: Some(OsString::from("D:\\Local")),
        ..Environment::default()
    };
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::WindowsOnly,
            System::Windows,
            &windows_environment,
            Some(std::ffi::OsStr::new(WINDOWS_HOME)),
        )
        .cache,
        Some(PathBuf::from("D:\\Local\\monochromatic-dev\\example",)),
    );
    let unix_environment = Environment {
        xdg_cache_home: Some(OsString::from("/xdg/cache")),
        ..Environment::default()
    };
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::WindowsOnly,
            System::XdgUnix,
            &unix_environment,
            Some(std::ffi::OsStr::new(UNIX_HOME)),
        )
        .cache,
        Some(PathBuf::from("/xdg/cache/example")),
    );
    assert_eq!(
        tool_folders(
            std::ffi::OsStr::new(TOOL),
            PublisherPlacement::WindowsOnly,
            System::Macos,
            &Environment::default(),
            Some(std::ffi::OsStr::new(UNIX_HOME)),
        )
        .cache,
        Some(PathBuf::from("/fixture/home/.cache/example")),
    );
}

/// A home folder whose name is not UTF-8 keeps its bytes on Linux.
#[cfg(unix)]
#[test]
fn a_home_folder_that_is_not_utf_8_keeps_its_bytes() {
    use std::os::unix::ffi::OsStrExt;
    let home: &OsStr = OsStr::from_bytes(b"/home/\xff");
    let folders = tool_folders(
        OsStr::new("example"),
        PublisherPlacement::Everywhere,
        System::XdgUnix,
        &Environment::default(),
        Some(home),
    );
    assert_eq!(
        folders.cache,
        Some(std::path::Path::new(home).join(".cache/monochromatic-dev/example")),
    );
}
