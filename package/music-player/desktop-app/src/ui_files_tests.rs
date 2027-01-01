//! Tests for the pure parts of `ui_files`:
//! the error wording and what the player remembers of a trashed file.

use super::*;

#[test]
fn no_parent_error_names_the_path() {
    let message = FileActionError::NoParent(PathBuf::from("/")).to_string();
    assert!(message.contains('/'));
}

#[test]
fn spawn_error_names_the_program_detail() {
    let message = FileActionError::Spawn("xdg-open: not found".to_string()).to_string();
    assert!(message.contains("xdg-open: not found"));
}

#[test]
fn no_answer_error_says_the_file_manager_did_not_answer() {
    let message = FileActionError::NoAnswer("within 25s".to_string()).to_string();
    assert_eq!(message, "The file manager did not answer within 25s");
}

#[test]
fn restore_failures_are_plain_sentences_without_a_path() {
    let message = FileActionError::Restore(
        "01.wav is not in the trash any more, so it could not be put back.".to_string(),
    )
    .to_string();
    assert_eq!(
        message,
        "01.wav is not in the trash any more, so it could not be put back."
    );
    assert!(!message.contains('/'));
    assert!(!message.contains("The file could not be restored"));
}

#[test]
fn a_path_moved_to_the_trash_by_this_player_counts_as_just_trashed() {
    let path = PathBuf::from("/music-player-test/just-trashed-once.wav");
    assert!(!was_just_trashed(&path));
    remember_trashed(&path, None);
    assert!(was_just_trashed(&path));
    assert!(!was_just_trashed(Path::new(
        "/music-player-test/another.wav"
    )));
}

#[test]
fn trash_memory_survives_a_poisoned_lock() {
    let path = PathBuf::from("/music-player-test/poisoned-trash-memory.wav");
    let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = TRASHED
            .lock()
            .expect("the fresh trash lock is not poisoned");
        panic!("poison the trash memory lock");
    }));
    assert!(poisoned.is_err(), "the test poisoned the trash lock");
    remember_trashed(&path, None);
    assert!(
        was_just_trashed(&path),
        "the remembered path is stored and read through the recovered lock"
    );
}

#[test]
fn long_paths_and_system_details_are_cut_in_the_middle() {
    let long = format!("start{}end", "a".repeat(200));
    for (error, end) in [
        (
            FileActionError::NoParent(PathBuf::from(&long)),
            "end has no folder to open",
        ),
        (FileActionError::Spawn(long.clone()), "end"),
        (FileActionError::NoAnswer(long.clone()), "end"),
        (FileActionError::Clipboard(long.clone()), "end"),
    ] {
        let message = error.to_string();
        assert!(message.ends_with(end), "got {message:?}");
        assert!(
            message.contains('\u{2026}') && !message.contains(&long),
            "got {message:?}"
        );
    }
}

/// Every sentence with the system's word left open as `{}`.
const MOVE_SENTENCES: [(MoveFailure, &str); 5] = [
    (
        MoveFailure::TrashFull,
        "a.flac could not be moved to the {}: there is no room left for it.",
    ),
    (
        MoveFailure::NotAllowed,
        "a.flac could not be moved to the {}: its folder or drive may not be changed.",
    ),
    (
        MoveFailure::NoTrash,
        "a.flac was not deleted: its drive has no {} the player can use.",
    ),
    (
        MoveFailure::Gone,
        "a.flac is not there any more, so nothing was moved.",
    ),
    (
        MoveFailure::ChosenFolder,
        "a.flac could not be moved to the {}: this system does not tell the player where the folder you chose is. Move the song in the file manager, or keep your songs in the Music folder and open that.",
    ),
];

/// The three systems and the word each must use.
const WORDS: [(System, &str); 3] = [
    (System::Linux, "trash"),
    (System::Mac, "Trash"),
    (System::Windows, "Recycle Bin"),
];

#[test]
fn each_refusal_to_move_has_a_sentence_in_the_systems_words_and_none_of_its_raw_ones() {
    for (system, word) in WORDS {
        for (failure, sentence) in &MOVE_SENTENCES {
            assert_eq!(
                move_sentence(system, "a.flac", failure),
                sentence.replace("{}", word)
            );
        }
        let other = MoveFailure::Other("NSCocoaErrorDomain 1: raw".to_string());
        assert_eq!(
            move_sentence(system, "a.flac", &other),
            format!("a.flac could not be moved to the {word}.")
        );
    }
}

#[test]
fn each_failed_undo_has_a_sentence_in_the_systems_words_and_none_of_its_raw_ones() {
    let told = [
        (
            PutBackFailure::NameTaken,
            "a.flac stays in the {}: another file now has its name.",
        ),
        (
            PutBackFailure::NotInTrash,
            "a.flac is not in the {} any more, so it could not be put back.",
        ),
        (
            PutBackFailure::TrashUnreadable,
            "a.flac could not be put back: the {} could not be read.",
        ),
        (
            PutBackFailure::NotAllowed,
            "a.flac stays in the {}: its folder or drive may not be changed.",
        ),
        (
            PutBackFailure::Other("os error 5".to_string()),
            "a.flac could not be put back from the {}.",
        ),
    ];
    for (system, word) in WORDS {
        for (failure, sentence) in &told {
            assert_eq!(
                put_back_sentence(system, "a.flac", failure),
                sentence.replace("{}", word)
            );
        }
    }
}

#[test]
fn a_file_that_is_gone_meanwhile_says_so_and_offers_no_raw_error() {
    let gone = Path::new("/nonexistent-music-player-folder/gone.flac");
    let told = move_to_trash(gone).map_err(|error| return error.to_string());
    assert_eq!(
        told,
        Err("gone.flac is not there any more, so nothing was moved.".to_string())
    );
    assert!(!was_just_trashed(gone));
}

#[test]
fn undo_of_a_file_this_player_did_not_trash_says_it_is_not_there() {
    let never = Path::new("/nonexistent-music-player-folder/never.flac");
    let told = restore_from_trash(never).map_err(|error| return error.to_string());
    let word = trash_name(THIS_SYSTEM);
    assert_eq!(
        told,
        Err(format!(
            "never.flac is not in the {word} any more, so it could not be put back."
        ))
    );
}
