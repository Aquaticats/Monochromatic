//! Where a program can be after an update.

/// What:
///     `super::*` brings the function under test and what it uses.
/// Why:
///     The tests ask it about paths with and without a version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placesOfAProgram } from './places_of_a_program.ts';
/// ```
use super::*;

/// Lists the places as plain texts,
/// with a PC that has only the folders in `known`:
/// the folder and the names in it.
fn places(
    stored: &str,
    signer: Option<&str>,
    known: &[(&str, &[&str])],
) -> Vec<String> {
    let found: Vec<WindowsPath> =
        places_of_a_program(&WindowsPath::new(stored), signer, |folder| {
            for (path, names) in known {
                if *folder == WindowsPath::new(path) {
                    return Ok(names
                        .iter()
                        .map(|name| return (*name).to_string())
                        .collect());
                }
            }
            return Ok(Vec::new());
        })
        .expect("every folder can be listed");
    return found
        .iter()
        .map(|path| return path.as_str().to_string())
        .collect();
}

/// Without a version in its path a program can only be where it was,
/// and no folder is listed for that.
#[test]
fn a_path_without_a_version_is_the_only_place() {
    let found: Result<Vec<WindowsPath>, String> = places_of_a_program(
        &WindowsPath::new(r"C:\Windows\explorer.exe"),
        Some("Microsoft"),
        |_folder| {
            return Err("no folder has to be listed".to_string());
        },
    );
    assert_eq!(
        found,
        Ok(vec![WindowsPath::new(r"C:\Windows\explorer.exe")])
    );
}

/// The folders of other versions are places,
/// and other folders beside them are not.
#[test]
fn other_versions_beside_it_are_places() {
    assert_eq!(
        places(
            r"C:\App\app-1.0\app.exe",
            Some("Contoso"),
            &[(r"C:\App", &["app-1.0", "app-1.1", "packages", "1.2"])],
        ),
        [r"C:\App\app-1.0\app.exe", r"C:\App\app-1.1\app.exe"]
    );
}

/// A program from the Store is looked for in the packages of its own family.
#[test]
fn a_store_app_is_looked_for_in_its_own_packages() {
    let apps: &str = r"C:\Program Files\WindowsApps";
    let old: &str = "Contoso.App_1.0.0.0_x64__abc";
    let new: &str = "Contoso.App_1.1.0.0_x64__abc";
    assert_eq!(
        places(
            format!(r"{apps}\{old}\app\app.exe").as_str(),
            Some("Contoso"),
            &[(apps, &[old, new, "Fabrikam.App_1.1.0.0_x64__xyz"])],
        ),
        [
            format!(r"{apps}\{old}\app\app.exe"),
            format!(r"{apps}\{new}\app\app.exe"),
        ]
    );
}

/// Two versions in one path are followed one after the other.
#[test]
fn two_versions_in_one_path_are_both_followed() {
    assert_eq!(
        places(
            r"C:\App\1.0\bin\2.0\app.exe",
            Some("Contoso"),
            &[
                (r"C:\App", &["1.0", "1.1"]),
                (r"C:\App\1.0\bin", &["2.0"]),
                (r"C:\App\1.1\bin", &["2.1"]),
            ],
        ),
        [r"C:\App\1.0\bin\2.0\app.exe", r"C:\App\1.1\bin\2.1\app.exe",]
    );
}

/// Nobody knows who made the program,
/// so another version beside it is another program.
#[test]
fn an_unsigned_program_has_one_place() {
    assert_eq!(
        places(r"C:\App\1.0\app.exe", None, &[(r"C:\App", &["1.0", "1.1"])]),
        [r"C:\App\1.0\app.exe"]
    );
}

/// A folder that cannot be listed is reported,
/// so that nobody takes the program for gone.
#[test]
fn a_folder_that_cannot_be_listed_is_an_error() {
    let found: Result<Vec<WindowsPath>, String> = places_of_a_program(
        &WindowsPath::new(r"C:\App\1.0\app.exe"),
        Some("Contoso"),
        |_folder| {
            return Err("access denied".to_string());
        },
    );
    assert_eq!(found, Err("access denied".to_string()));
}
