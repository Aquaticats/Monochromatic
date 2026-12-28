//! Tests of a folder that is left while its look still walks it.
//!
//! What:
//! folder A is held in the middle of its look,
//! another source is opened,
//! and the look is let go.
//! Why:
//! nobody waits for the rest of a folder that was left,
//! and what its walk says must not reach the levels of the next one.

/// The parent's helpers and the controller they drive.
use super::*;
/// A drive that holds the listing of one folder back.
use crate::folder_question::hung_drive::SlowDrive;
/// What a private cache was told of a listing.
use crate::peakcache::ListingCall;

/// The folder itself and its first subfolder.
const LISTINGS_UNTIL_HELD: usize = 2;

/// Folder A held in its look at its first subfolder,
/// with a folder B beside it.
struct HeldLook {
    /// The controller both folders are opened in.
    controller: Controller,
    /// Folder B with one song.
    root_b: PathBuf,
    /// Holds the listing of A's first subfolder until it is thrown away.
    drive: Option<SlowDrive>,
    /// Told the number of each look whose thread ended.
    finished: mpsc::Receiver<u64>,
    /// The looks that ended so far.
    ended: Vec<u64>,
    /// The number of A's look.
    look_of_a: u64,
    /// Keeps the folders until the test ends.
    _tree: TempTree,
}

/// Steps of the tests.
impl HeldLook {
    /// Open A and wait until its look stands in the first subfolder.
    /// Folders that take no writes keep the private cache awake.
    fn new(
        name: &str,
        take_no_writes: bool,
    ) -> HeldLook {
        let tree = TempTree::new(name);
        let root_a = tree.path("a");
        let root_b = tree.path("b");
        let app = tree.path("app");
        let home = tree.path("home");
        std::fs::create_dir_all(&app).expect("app");
        std::fs::create_dir_all(&home).expect("home");
        let songs_of_a = [
            ("first/track.flac", Some(0.5)),
            ("second/track.flac", Some(0.5)),
            ("third/track.flac", Some(0.5)),
            ("fourth/track.flac", Some(0.5)),
        ];
        for (song, _) in songs_of_a {
            put_fixture(&root_a.join(song), "tone.flac");
        }
        seed_cache(&root_a, &app, &home, &songs_of_a);
        put_fixture(&root_b.join("b.flac"), "tone.flac");
        seed_cache(&root_b, &app, &home, &[("b.flac", Some(0.5))]);
        if take_no_writes {
            crate::refusing_folders::remember(&root_a, true);
            crate::refusing_folders::remember(&root_b, true);
        }
        let (mut controller, _updates) = test_controller(&app, &home);
        let (finished_in, finished) = mpsc::channel::<u64>();
        controller.music_folder_start.look_finished = Some(finished_in);
        let drive = SlowDrive::new(&root_a, Duration::ZERO, &root_a.join("first"));
        crate::folder_listing::reset_listing_counts();
        controller.handle_command(Command::OpenRoot {
            root: root_a,
            select: None,
            play: false,
        });
        wait_until(
            &mut controller,
            |state| return state.music_folder_start.look.is_some(),
            "the look of A started",
        );
        let look_of_a: u64 = controller.music_folder_start.look_id;
        assert_eq!(
            controller.peaks.is_asleep(),
            !take_no_writes,
            "the private cache is awake for a folder that takes no writes"
        );
        wait_until(
            &mut controller,
            |_| return crate::folder_listing::listed_folders() >= LISTINGS_UNTIL_HELD,
            "the look of A stands in its first subfolder",
        );
        return HeldLook {
            controller,
            root_b,
            drive: Some(drive),
            finished,
            ended: Vec::new(),
            look_of_a,
            _tree: tree,
        };
    }

    /// Open B and wait until its own look is taken in and its thread ended.
    fn open_b(&mut self) {
        self.controller.handle_command(Command::OpenRoot {
            root: self.root_b.clone(),
            select: None,
            play: false,
        });
        wait_until(
            &mut self.controller,
            |state| return state.music_folder_start.integrated_looks > 0,
            "the look of B finished",
        );
        let look_of_b: u64 = self.controller.music_folder_start.look_id;
        self.wait_for_the_end_of(look_of_b);
    }

    /// Let the look of A go on and wait until its thread ended.
    fn let_a_go(&mut self) {
        self.drive = None;
        self.wait_for_the_end_of(self.look_of_a);
    }

    /// Wait until the thread of one look ended;
    /// the looks end in either order.
    fn wait_for_the_end_of(
        &mut self,
        look: u64,
    ) {
        while !self.ended.contains(&look) {
            let id: u64 = self
                .finished
                .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
                .expect("the look ended");
            self.ended.push(id);
        }
    }
}

#[test]
fn a_look_that_is_left_asks_no_more_folders_of_its_folder() {
    let mut held = HeldLook::new("mf-look-left-folders", false);
    held.open_b();
    crate::folder_listing::reset_listing_counts();
    held.let_a_go();
    assert_eq!(
        crate::folder_listing::listed_folders(),
        0,
        "no further folder of A was asked for"
    );
}

#[test]
fn a_look_that_is_left_sends_nothing_more_to_the_private_cache() {
    let mut held = HeldLook::new("mf-look-left-cache", true);
    held.open_b();
    let calls_of_b: Vec<ListingCall> = held.controller.peaks.listing_calls();
    let song_of_b: PathBuf = held.root_b.join("b.flac");
    assert!(
        calls_of_b.iter().any(
            |call| return matches!(call, ListingCall::Page(songs) if songs.contains(&song_of_b))
        ),
        "the songs of B reached the private cache"
    );
    assert!(
        calls_of_b.contains(&ListingCall::Finish),
        "the listing of B ended"
    );
    held.controller.peaks.clear_listing_calls();
    held.let_a_go();
    assert_eq!(
        held.controller.peaks.listing_calls(),
        Vec::new(),
        "nothing of A reached the private cache after B was opened"
    );
}

// A list of opened songs begins no listing of its own,
// and the private cache stays closed until the one under way has ended.
#[test]
fn a_look_left_for_a_list_of_songs_still_ends_its_listing() {
    let mut held = HeldLook::new("mf-look-left-list", true);
    let song_of_b: PathBuf = held.root_b.join("b.flac");
    held.controller
        .visit_the_opened_songs(vec![song_of_b], None, false, false);
    held.let_a_go();
    assert!(
        held.controller
            .peaks
            .listing_calls()
            .contains(&ListingCall::Finish),
        "the listing of A ended"
    );
}
