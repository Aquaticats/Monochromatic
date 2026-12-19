//! Controls for the parsers,
//! ported from `parsers.unit.test.ts` of the TypeScript package.

/// Everything in the file under test.
use super::*;

/// The device is found under a translated heading and beside a mount point with spaces.
#[test]
fn the_device_is_the_first_word_of_the_data_row() {
    let output: &str = "Syst\u{e8}me 1024-blocs Utilis\u{e9} Disponible Capacit\u{e9} Mont\u{e9} sur\n\
                        /dev/disk3s1 10 5 5 50% /Volumes/Name With Spaces\n";
    assert_eq!(mounted_device(output), Ok("/dev/disk3s1"));
}

/// A space and a tab both end the device,
/// whichever comes first.
#[test]
fn a_space_or_a_tab_ends_the_device() {
    assert_eq!(
        mounted_device("/dev/disk5s1 10\t5\t5\t50%\t/\n"),
        Ok("/dev/disk5s1")
    );
    assert_eq!(
        mounted_device("/dev/disk5s2\t10 5 5 50% /\n"),
        Ok("/dev/disk5s2")
    );
}

/// The last usable row wins,
/// and a row without a safe device is passed over.
#[test]
fn rows_without_a_safe_device_are_passed_over() {
    assert_eq!(
        mounted_device("/dev/first 1\n\n/dev/good 1\n/dev/b@d 1\n"),
        Ok("/dev/good")
    );
    for output in [
        "",
        "Filesystem Mounted on\noverlay /\n",
        "Header\n/dev/disk;bad 1 1 0 /\n",
    ] {
        assert!(mounted_device(output).is_err(), "{output:?}");
    }
}

/// The UUID is the text right after its key,
/// with or without line breaks between them.
#[test]
fn the_volume_uuid_follows_its_key() {
    let output: &str = "<plist><dict><key>Localized Display Name</key><string>Volumen</string>\
                        <key>VolumeUUID</key>\n\t<string>ABCD-1234</string>\n</dict></plist>";
    assert_eq!(volume_uuid(output), Ok("ABCD-1234"));
}

/// A value of another kind is refused,
/// even when a later key has text.
#[test]
fn a_later_text_is_not_taken_for_the_uuid() {
    for output in [
        "<plist><dict></dict></plist>",
        "<key>VolumeUUID</key><integer>1</integer>",
        "<key>VolumeUUID</key><integer>1</integer><key>VolumeName</key><string>ABCD-1234</string>",
        "<key>VolumeUUID</key><dict><key>Name</key><string>ABCD-1234</string></dict>",
        "<key>VolumeUUID</key><string>abcd",
    ] {
        assert!(volume_uuid(output).is_err(), "{output:?}");
    }
}

/// Either slash may follow the drive,
/// and the letter comes back in uppercase.
#[test]
fn a_drive_is_one_letter_and_a_colon() {
    assert_eq!(windows_drive("c:/repo"), Ok(String::from("C:")));
    assert_eq!(windows_drive(r"D:\repo"), Ok(String::from("D:")));
    for path in [
        "",
        "c:",
        "repo",
        "c:repo",
        "1:\\repo",
        "\u{e9}:\\repo",
        r"\\server\share",
        "C:&calc",
    ] {
        assert!(windows_drive(path).is_err(), "{path:?}");
    }
}

/// The prefix goes from drives and shares,
/// and every other path stays as it was.
#[test]
fn the_verbatim_prefix_is_removed() {
    assert_eq!(without_verbatim_prefix(r"\\?\C:\repo"), r"C:\repo");
    assert_eq!(
        without_verbatim_prefix(r"\\?\UNC\server\share\repo"),
        r"\\server\share\repo"
    );
    assert_eq!(without_verbatim_prefix(r"C:\repo"), r"C:\repo");
}
