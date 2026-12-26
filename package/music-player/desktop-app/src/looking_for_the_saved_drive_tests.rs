//! The search for a saved folder on played drives:
//! a folder stands for a mount point,
//! and the test says which drive is mounted there.

use super::Search;
use crate::drive_of_the_folder::{
    Drives,
    MARK_FILE_NAME,
    Remembered,
};
use crate::music_folder_cache::CACHE_FOLDER_NAME;
use crate::waiting_for_a_folder::Looked;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::{
    Arc,
    Mutex,
};

/// A mark of a library of this test.
const MARK: &str = "0123456789abcdef0123456789abcdef";

/// How each system writes a lasting identity,
/// for one drive and for another.
const SYSTEMS: [(&str, &str, &str); 3] = [
    ("Linux", "fs-uuid_1111-aaaa", "fs-uuid_2222-bbbb"),
    ("macOS", "volume-uuid_1111-aaaa", "volume-uuid_2222-bbbb"),
    (
        "Windows",
        "volume-serial_1111aaaa",
        "volume-serial_2222bbbb",
    ),
];

/// What the test has plugged in,
/// and what was asked about it.
#[derive(Default)]
struct Plugged {
    mounts: Vec<(PathBuf, String, bool)>,
    identity_questions: usize,
    listings: usize,
    searches: usize,
    glances: usize,
}

/// Drives the test plugs in and out.
#[derive(Clone, Default)]
struct Played(Arc<Mutex<Plugged>>);

impl Played {
    fn plug(
        &self,
        point: &Path,
        identity: &str,
        lasts: bool,
    ) {
        self.0.lock().expect("the drives").mounts.push((
            point.to_path_buf(),
            identity.to_string(),
            lasts,
        ));
    }

    fn unplug(
        &self,
        point: &Path,
    ) {
        self.0
            .lock()
            .expect("the drives")
            .mounts
            .retain(|(mounted, _, _)| return mounted != point);
    }

    fn all_counts(&self) -> (usize, usize, usize, usize) {
        let drives = self.0.lock().expect("the drives");
        return (
            drives.identity_questions,
            drives.listings,
            drives.searches,
            drives.glances,
        );
    }

    fn counts(&self) -> (usize, usize, usize) {
        let drives = self.0.lock().expect("the drives");
        return (drives.identity_questions, drives.listings, drives.searches);
    }
}

impl Drives for Played {
    fn identity_of(
        &self,
        folder: &Path,
    ) -> Option<(String, bool)> {
        let mut drives = self.0.lock().expect("the drives");
        drives.identity_questions += 1;
        return drives
            .mounts
            .iter()
            .find(|(point, _, _)| return folder.starts_with(point))
            .map(|(_, identity, lasts)| return (identity.clone(), *lasts));
    }

    fn what_is_mounted(&self) -> Vec<u8> {
        let mut drives = self.0.lock().expect("the drives");
        drives.glances += 1;
        return format!("{:?}", drives.mounts).into_bytes();
    }

    fn mounts(&self) -> Vec<monochromatic_mounted_volumes::a_mounted_volume::MountedVolume> {
        let mut drives = self.0.lock().expect("the drives");
        drives.listings += 1;
        return drives
            .mounts
            .iter()
            .map(|(point, _, _)| return crate::drive_of_the_folder::mounted_at(point))
            .collect();
    }

    fn mounted_with(
        &self,
        identity: &str,
    ) -> Vec<PathBuf> {
        let mut drives = self.0.lock().expect("the drives");
        drives.searches += 1;
        return drives
            .mounts
            .iter()
            .filter(|(_, mounted, _)| return mounted == identity)
            .map(|(point, _, _)| return point.clone())
            .collect();
    }
}

/// A fresh folder that holds the mount points of one test.
fn scratch(name: &str) -> PathBuf {
    let root = crate::test_scratch::scratch_root().join(format!(
        "saved-drive-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("after the epoch")
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).expect("the scratch folder");
    return root;
}

/// Make the music folder of a drive mounted at `point`,
/// with a mark when one is given.
fn music_on(
    point: &Path,
    mark: Option<&str>,
) -> PathBuf {
    let music = point.join("Music");
    std::fs::create_dir_all(&music).expect("the music folder");
    std::fs::write(music.join("tone.flac"), "not read").expect("a track");
    if let Some(text) = mark {
        std::fs::create_dir_all(music.join(CACHE_FOLDER_NAME)).expect("the hidden folder");
        std::fs::write(
            music.join(CACHE_FOLDER_NAME).join(MARK_FILE_NAME),
            format!("{text}\n"),
        )
        .expect("the mark");
    }
    return music;
}

fn remembered(
    folder: &Path,
    identity: &str,
    lasts: bool,
    mark: Option<&str>,
) -> Remembered {
    return Remembered {
        folder: folder.to_path_buf(),
        identity: Some(identity.to_string()),
        identity_lasts: lasts,
        below_mount: Some(PathBuf::from("Music")),
        mark: mark.map(str::to_string),
    };
}

fn found(root: &Path) -> Looked {
    return Looked::Found {
        root: root.to_path_buf(),
        select: None,
    };
}

/// Everything below a folder,
/// to show that nothing was written there.
fn listing(folder: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = Vec::new();
    let mut open: Vec<PathBuf> = vec![folder.to_path_buf()];
    while let Some(next) = open.pop() {
        for entry in std::fs::read_dir(next).expect("listed") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                open.push(path.clone());
            }
            all.push(path);
        }
    }
    all.sort();
    return all;
}

#[test]
fn the_same_drive_at_the_same_path_opens_without_a_question_about_drives() {
    let root = scratch("same");
    let music = music_on(&root.join("a"), Some(MARK));
    let drives = Played::default();
    let mut search = Search::new(
        remembered(&music, "fs-uuid_1111-aaaa", true, Some(MARK)),
        drives.clone(),
    );
    assert_eq!(search.look(), found(&music));
    assert_eq!(
        drives.counts(),
        (0, 0, 0),
        "identity questions, mount listings and searches"
    );
}

#[test]
fn another_drive_under_the_path_is_left_alone_and_the_saved_one_is_found_elsewhere() {
    for (system, identity, other) in SYSTEMS {
        for mark_of_the_other in [None, Some("ffffffffffffffffffffffffffffffff")] {
            let root = scratch("another");
            let first = root.join("Volumes-Music");
            let second = root.join("Volumes-Music-1");
            let at_the_path = music_on(&first, mark_of_the_other);
            let before = listing(&first);
            let drives = Played::default();
            drives.plug(&first, other, true);
            let mut search = Search::new(
                remembered(&at_the_path, identity, true, Some(MARK)),
                drives.clone(),
            );
            assert_eq!(
                search.look(),
                Looked::Away,
                "{system}: another drive is not opened"
            );
            assert_eq!(search.look(), Looked::Away, "{system}");
            assert_eq!(
                drives.counts().2,
                1,
                "{system}: searched once while nothing was plugged in"
            );
            let moved = music_on(&second, Some(MARK));
            drives.plug(&second, identity, true);
            assert_eq!(
                search.look(),
                found(&moved),
                "{system}: the saved drive under another path"
            );
            assert_eq!(
                listing(&first),
                before,
                "{system}: nothing was written on the other drive"
            );
        }
    }
}

/// A drive letter changed:
/// the old folder is gone and the same volume with its mark is under another path.
#[test]
fn a_drive_under_another_path_while_the_old_one_is_gone_is_found_there() {
    for (system, identity, _other) in SYSTEMS {
        let root = scratch("moved-letter");
        let old = root.join("Volumes-Music");
        let new = root.join("Volumes-Music-1");
        let before = music_on(&old, Some(MARK));
        let drives = Played::default();
        drives.plug(&old, identity, true);
        let mut search = Search::new(
            remembered(&before, identity, true, Some(MARK)),
            drives.clone(),
        );
        assert_eq!(
            search.look(),
            found(&before),
            "{system}: at the old path first"
        );
        std::fs::remove_dir_all(&old).expect("the old mount point is gone");
        drives.unplug(&old);
        assert_eq!(
            search.look(),
            Looked::Away,
            "{system}: the old path is gone"
        );
        let moved = music_on(&new, Some(MARK));
        drives.plug(&new, identity, true);
        assert_eq!(
            search.look(),
            found(&moved),
            "{system}: the same drive under the new letter"
        );
    }
}

#[test]
fn a_drive_with_the_saved_identity_and_another_mark_is_not_taken() {
    let root = scratch("mark");
    let saved = root.join("a").join("Music");
    let elsewhere = root.join("b");
    music_on(&elsewhere, Some("ffffffffffffffffffffffffffffffff"));
    let drives = Played::default();
    drives.plug(&elsewhere, "fs-uuid_1111-aaaa", true);
    let mut search = Search::new(
        remembered(&saved, "fs-uuid_1111-aaaa", true, Some(MARK)),
        drives,
    );
    assert_eq!(search.look(), Looked::Away);
}

#[test]
fn two_drives_that_fit_equally_are_not_guessed_between() {
    for (system, identity, _other) in SYSTEMS {
        let root = scratch("two");
        let saved = root.join("gone").join("Music");
        let one = root.join("one");
        let two = root.join("two");
        let first = music_on(&one, Some(MARK));
        music_on(&two, Some(MARK));
        let drives = Played::default();
        drives.plug(&one, identity, true);
        drives.plug(&two, identity, true);
        let mut search = Search::new(
            remembered(&saved, identity, true, Some(MARK)),
            drives.clone(),
        );
        assert_eq!(search.look(), Looked::TwoFit, "{system}");
        drives.unplug(&two);
        assert_eq!(search.look(), found(&first), "{system}: one is left");
    }
}

#[cfg(unix)]
#[test]
fn one_volume_mounted_twice_is_one_folder() {
    let root = scratch("twice");
    let saved = root.join("gone").join("Music");
    let one = root.join("one");
    let music = music_on(&one, Some(MARK));
    let again = root.join("again");
    std::os::unix::fs::symlink(&one, &again).expect("a second way in");
    let drives = Played::default();
    drives.plug(&one, "fs-uuid_1111-aaaa", true);
    drives.plug(&again, "fs-uuid_1111-aaaa", true);
    let mut search = Search::new(
        remembered(&saved, "fs-uuid_1111-aaaa", true, Some(MARK)),
        drives,
    );
    assert_eq!(search.look(), found(&music));
}

#[test]
fn without_a_mark_the_lasting_identity_decides_and_is_asked_once() {
    for (system, identity, other) in SYSTEMS {
        let root = scratch("read-only");
        let point = root.join("a");
        let music = music_on(&point, None);
        let drives = Played::default();
        drives.plug(&point, identity, true);
        let mut search = Search::new(remembered(&music, identity, true, None), drives.clone());
        assert_eq!(search.look(), found(&music), "{system}");
        drives.unplug(&point);
        drives.plug(&point, other, true);
        let mut with_another =
            Search::new(remembered(&music, identity, true, None), drives.clone());
        assert_eq!(
            with_another.look(),
            Looked::Away,
            "{system}: another drive at the path"
        );
        let asked = drives.counts().0;
        assert_eq!(with_another.look(), Looked::Away, "{system}");
        assert_eq!(
            drives.counts().0,
            asked,
            "{system}: not asked again while nothing was plugged in"
        );
    }
}

/// A share,
/// sshfs,
/// rclone or a folder that cannot be written.
#[test]
fn nothing_to_compare_at_the_saved_path_opens_without_a_word() {
    let root = scratch("nothing-to-compare");
    let point = root.join("share");
    let music = music_on(&point, None);
    let drives = Played::default();
    drives.plug(&point, "device-number_42", false);
    let mut search = Search::new(
        remembered(&music, "device-number_42", false, None),
        drives.clone(),
    );
    assert_eq!(search.look(), found(&music));
    assert_eq!(
        drives.counts().0,
        0,
        "a number that does not last is never compared"
    );
}

/// The person deleted the hidden folder,
/// or restored the drive from a backup.
#[test]
fn a_mark_that_is_gone_says_nothing() {
    for (system, identity, _other) in SYSTEMS {
        let root = scratch("mark-gone");
        let point = root.join("a");
        let music = music_on(&point, None);
        for (case, now, lasts) in [
            ("the same identity", identity, true),
            ("no lasting identity", "device-number_7", false),
        ] {
            let drives = Played::default();
            drives.plug(&point, now, lasts);
            let mut search = Search::new(remembered(&music, identity, true, Some(MARK)), drives);
            assert_eq!(search.look(), found(&music), "{system}: {case}");
        }
        // No answer about the drive at all.
        let mut silent = Search::new(
            remembered(&music, identity, true, Some(MARK)),
            Played::default(),
        );
        assert_eq!(
            silent.look(),
            found(&music),
            "{system}: an identity that cannot be had"
        );
    }
}

#[test]
fn another_mark_or_another_lasting_identity_refuses_the_path() {
    for (system, identity, other) in SYSTEMS {
        for (case, now, lasts, mark) in [
            (
                "another mark on another drive",
                other,
                true,
                Some("ffffffffffffffffffffffffffffffff"),
            ),
            (
                "another mark on a drive without a lasting identity",
                "device-number_7",
                false,
                Some("ffffffffffffffffffffffffffffffff"),
            ),
            ("another identity and no mark", other, true, None),
        ] {
            let root = scratch("refused");
            let point = root.join("a");
            let music = music_on(&point, mark);
            let drives = Played::default();
            drives.plug(&point, now, lasts);
            let mut search = Search::new(remembered(&music, identity, true, Some(MARK)), drives);
            assert_eq!(search.look(), Looked::Away, "{system}: {case}");
        }
    }
}

/// Two computers that synchronize a folder can each write a mark,
/// and one of the two stays;
/// the folder of the other one is then still its folder.
#[test]
fn the_same_drive_at_the_saved_path_opens_whatever_its_mark_says() {
    for (system, identity, _other) in SYSTEMS {
        let root = scratch("same-drive-other-mark");
        let point = root.join("a");
        let music = music_on(&point, Some("ffffffffffffffffffffffffffffffff"));
        let drives = Played::default();
        drives.plug(&point, identity, true);
        let mut search = Search::new(
            remembered(&music, identity, true, Some(MARK)),
            drives.clone(),
        );
        assert_eq!(search.look(), found(&music), "{system}");
        assert_eq!(
            drives.counts(),
            (1, 0, 0),
            "{system}: the drive at the path is asked once, and nothing is searched"
        );
    }
}

/// A hundred looks at a drive that is not the saved one ask it once,
/// and once more for each thing plugged in.
#[test]
fn a_wait_asks_the_volumes_only_when_what_is_mounted_changed() {
    for (lasts, identity) in [(true, "volume-serial_1111aaaa"), (false, "device-number_7")] {
        let root = scratch("hundred");
        let point = root.join("a");
        let music = music_on(&point, None);
        let drives = Played::default();
        drives.plug(&point, "volume-serial_2222bbbb", true);
        let other_mark = music.join(CACHE_FOLDER_NAME);
        std::fs::create_dir_all(&other_mark).expect("the hidden folder");
        let saved = root.join("gone").join("Music");
        let mut search = Search::new(
            remembered(&saved, identity, lasts, Some(MARK)),
            drives.clone(),
        );
        // The other case: a drive under the saved path whose identity has to be asked.
        let mut at_the_path = Search::new(
            remembered(&music, identity, lasts, Some(MARK)),
            drives.clone(),
        );
        for _ in 0..100 {
            assert_eq!(search.look(), Looked::Away);
            let _ = at_the_path.look();
        }
        let (identity_questions, listings, searches, glances) = drives.all_counts();
        assert_eq!(
            identity_questions,
            usize::from(lasts),
            "the drive under the path"
        );
        assert_eq!(
            listings,
            usize::from(!lasts),
            "every mount, for the mark alone"
        );
        assert_eq!(
            searches,
            2 * usize::from(lasts),
            "the volumes of the identity, once for each wait"
        );
        assert!(glances >= 100, "{glances} looks at what is mounted");
        drives.plug(&root.join("b"), "volume-serial_3333cccc", true);
        for _ in 0..100 {
            let _ = search.look();
        }
        let (_, listings_after, searches_after, _) = drives.all_counts();
        assert_eq!(
            (listings_after + searches_after) - (listings + searches),
            1,
            "asked once after a plug"
        );
    }
}

#[test]
fn a_refused_drive_is_asked_nothing_at_the_second_look() {
    for (system, identity, other) in SYSTEMS {
        let root = scratch("refused-second");
        let point = root.join("a");
        let music = music_on(&point, Some("ffffffffffffffffffffffffffffffff"));
        let drives = Played::default();
        drives.plug(&point, other, true);
        let mut search = Search::new(
            remembered(&music, identity, true, Some(MARK)),
            drives.clone(),
        );
        assert_eq!(
            search.look(),
            Looked::Away,
            "{system}: another drive under the path"
        );
        let asked = drives.counts();
        assert_eq!(search.look(), Looked::Away, "{system}");
        assert_eq!(
            drives.counts(),
            asked,
            "{system}: the refused drive is asked nothing at the second look"
        );
    }
}

#[test]
fn the_mark_alone_finds_a_folder_whose_drive_has_no_lasting_identity() {
    let root = scratch("mark-alone");
    let saved = root.join("gone").join("Music");
    let point = root.join("share");
    let music = music_on(&point, Some(MARK));
    let drives = Played::default();
    let mut search = Search::new(
        remembered(&saved, "device-number_42", false, Some(MARK)),
        drives.clone(),
    );
    assert_eq!(search.look(), Looked::Away);
    drives.plug(&point, "device-number_43", false);
    assert_eq!(search.look(), found(&music));
}

#[test]
fn what_an_unplugged_drive_left_at_its_mount_point_is_not_opened() {
    let root = scratch("left-over");
    let music = root.join("a").join("Music");
    std::fs::create_dir_all(&music).expect("the leftover folder");
    let mut search = Search::new(
        remembered(&music, "fs-uuid_1111-aaaa", true, Some(MARK)),
        Played::default(),
    );
    assert_eq!(search.look(), Looked::Away);
    assert_eq!(
        listing(&music),
        Vec::<PathBuf>::new(),
        "nothing was written there"
    );
}

/// Run one program of the guest and demand that it succeeds.
// Only the Linux test with a real drive runs commands.
#[cfg(target_os = "linux")]
fn guest_command(
    program: &str,
    arguments: &[&str],
) {
    let done = std::process::Command::new(program)
        .args(arguments)
        .status()
        .expect("the program starts");
    assert!(done.success(), "{program} {arguments:?}: {done}");
}

/// The trial with real mounts,
/// for a throwaway virtual machine only:
/// it formats two loop devices with one label and moves them between mount points,
/// as root.
/// It refuses to run unless `MUSIC_PLAYER_MOUNT_TRIAL` names a folder of the guest to work in.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "mounts drives: run as root in a throwaway virtual machine"]
fn trial_on_real_mounts() {
    let Ok(work) = std::env::var("MUSIC_PLAYER_MOUNT_TRIAL") else {
        return;
    };
    let base = PathBuf::from(work);
    let image = |name: &str| return base.join(name).display().to_string();
    let at = |name: &str| return base.join("mnt").join(name);
    let mount = |image_path: &str, point: &Path| {
        std::fs::create_dir_all(point).expect("the mount point");
        guest_command(
            "mount",
            &["-o", "loop", image_path, &point.display().to_string()],
        );
    };
    let unmount = |point: &Path| guest_command("umount", &[&point.display().to_string()]);
    for name in ["first.img", "second.img"] {
        guest_command("truncate", &["--size=64M", &image(name)]);
        guest_command("mkfs.ext4", &["-q", "-L", "MUSIC", &image(name)]);
    }
    mount(&image("first.img"), &at("MUSIC"));
    mount(&image("second.img"), &at("MUSIC1"));
    let music = music_on(&at("MUSIC"), None);
    music_on(&at("MUSIC1"), None);
    let app = base.join("app");
    let mark = crate::drive_of_the_folder::ensure_mark(&music.join(CACHE_FOLDER_NAME));
    crate::drive_of_the_folder::remember_beside_the_opening(
        crate::drive_of_the_folder::number_this_opening(),
        app.clone(),
        music.clone(),
        mark,
        crate::drive_of_the_folder::ThisComputer,
    )
    .join()
    .expect("learnt");
    let record = crate::drive_of_the_folder::remembered_for(&app, &music).expect("a record");
    println!("TRIAL record: {record:?}");
    let look = || {
        let mut search = Search::new(record.clone(), crate::drive_of_the_folder::ThisComputer);
        return search.look();
    };
    println!("TRIAL both as before: {:?}", look());
    assert_eq!(look(), found(&music));

    unmount(&at("MUSIC"));
    unmount(&at("MUSIC1"));
    println!("TRIAL both gone: {:?}", look());
    assert_eq!(look(), Looked::Away);

    mount(&image("second.img"), &at("MUSIC"));
    let before = listing(&at("MUSIC"));
    println!("TRIAL the other drive under the path: {:?}", look());
    assert_eq!(look(), Looked::Away);
    assert_eq!(
        listing(&at("MUSIC")),
        before,
        "nothing was written on the other drive"
    );

    mount(&image("first.img"), &at("elsewhere"));
    println!("TRIAL the saved drive under another path: {:?}", look());
    assert_eq!(look(), found(&at("elsewhere").join("Music")));

    unmount(&at("elsewhere"));
    guest_command("cp", &[&image("first.img"), &image("copy.img")]);
    mount(&image("first.img"), &at("elsewhere"));
    // A copy of an ext4 image has the same UUID and the same mark.
    mount(&image("copy.img"), &at("copy"));
    println!(
        "TRIAL the drive and its copy, neither at the path: {:?}",
        look()
    );
    assert_eq!(look(), Looked::TwoFit);

    for point in ["MUSIC", "elsewhere", "copy"] {
        unmount(&at(point));
    }
}

/// Counts what one look asks of the system,
/// for `strace`:
/// each phase stands between two `stat` calls of a path that does not exist.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "a measurement, run under strace"]
fn measure_one_start() {
    let root = scratch("measure");
    let music = music_on(&root, None);
    let app = root.join("app");
    let mark =
        crate::drive_of_the_folder::ensure_mark(&music.join(CACHE_FOLDER_NAME)).expect("a mark");
    let phase = |name: &str| {
        let _ = std::fs::metadata(format!("/PHASE-{name}"));
    };
    phase("before-begin");
    let _ = crate::waiting_for_a_folder::look_at_saved_folder(&music, true);
    phase("before-end");
    crate::drive_of_the_folder::remember_beside_the_opening(
        crate::drive_of_the_folder::number_this_opening(),
        app.clone(),
        music.clone(),
        Some(mark.clone()),
        crate::drive_of_the_folder::ThisComputer,
    )
    .join()
    .expect("learnt");
    phase("after-begin");
    let record = crate::drive_of_the_folder::remembered_for(&app, &music).expect("a record");
    let mut search = Search::new(record, crate::drive_of_the_folder::ThisComputer);
    assert_eq!(search.look(), found(&music));
    phase("after-end");
    let _ = crate::drive_of_the_folder::ensure_mark(&music.join(CACHE_FOLDER_NAME));
    crate::drive_of_the_folder::remember_beside_the_opening(
        crate::drive_of_the_folder::number_this_opening(),
        app.clone(),
        music.clone(),
        Some(mark),
        crate::drive_of_the_folder::ThisComputer,
    )
    .join()
    .expect("learnt");
    phase("beside-end");
}

/// The mark under the saved path is changed behind the search's back:
/// only something plugged in or out makes it read that drive again.
#[test]
fn a_refused_drive_is_not_read_again_until_something_is_plugged_in_or_out() {
    let root = scratch("refused-unread");
    let point = root.join("a");
    let music = music_on(&point, Some("ffffffffffffffffffffffffffffffff"));
    let drives = Played::default();
    drives.plug(&point, "fs-uuid_2222-bbbb", true);
    let mut search = Search::new(
        remembered(&music, "fs-uuid_1111-aaaa", true, Some(MARK)),
        drives.clone(),
    );
    assert_eq!(search.look(), Looked::Away);
    music_on(&point, Some(MARK));
    assert_eq!(search.look(), Looked::Away, "nothing was plugged in or out");
    drives.plug(&root.join("b"), "fs-uuid_3333-cccc", true);
    assert_eq!(search.look(), found(&music));
}

/// A drive that answers 0 as a file's index keeps no file numbers,
/// so two folders must not look like one.
#[cfg(windows)]
#[test]
fn a_drive_that_keeps_no_file_number_names_no_folder() {
    assert_eq!(super::folder_identity(1509949440, 0), None);
    assert_eq!(
        super::folder_identity(1509949440, 2389298),
        Some((1509949440, 2389298))
    );
}
