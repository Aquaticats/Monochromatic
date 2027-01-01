//! Controls for reading only plain files.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::io::{
    Read,
    Write,
};
use std::path::PathBuf;

/// A name can be replaced after the open.
/// Keep reading from the original folder and enforce the same bounds and link refusal there.
#[test]
fn a_read_at_an_open_directory_follows_neither_a_replacement_nor_a_final_link() {
    let parent = fixture("plain-file-at");
    let path = parent.join("current");
    let old = parent.join("original");
    let relative = Path::new("record");
    let bytes = b"original";
    let limit = u64::try_from(bytes.len()).expect("the length fits");
    std::fs::create_dir(&path).expect("original folder");
    std::fs::write(path.join(relative), bytes).expect("record");
    let directory = std::fs::File::open(&path).expect("hold folder");
    std::fs::rename(&path, &old).expect("the folder moves");
    std::fs::create_dir(&path).expect("replacement folder");
    std::fs::write(path.join(relative), b"other").expect("replacement record");
    assert_eq!(
        read_plain_file_at(&directory, relative, limit).expect("read the original"),
        bytes
    );
    let too_long = read_plain_file_at(&directory, relative, limit - 1).expect_err("bounded");
    assert_eq!(too_long.kind(), std::io::ErrorKind::InvalidData);
    let link = Path::new("alias");
    std::os::unix::fs::symlink(relative, old.join(link)).expect("link to a readable file");
    let linked = read_plain_file_at(&directory, link, limit).expect_err("refuse a link");
    assert_eq!(linked.raw_os_error(), Some(libc::ELOOP));
    let folder =
        read_plain_file_at(&directory, Path::new("."), limit).expect_err("refuse a folder");
    assert_eq!(folder.kind(), std::io::ErrorKind::InvalidInput);
    remove(parent.as_path());
}

/// A plain file is read whole,
/// and one larger than the caller's limit is refused instead of truncated.
#[test]
fn a_plain_file_is_read_whole_and_a_larger_one_is_refused() {
    let parent: PathBuf = fixture("plain-file-bytes");
    let path: PathBuf = parent.join("record");
    std::fs::write(path.as_path(), b"a record\n").expect("record");
    assert_eq!(
        read_plain_file(path.as_path(), 64).expect("read"),
        b"a record\n"
    );
    assert_eq!(read_plain_text(path.as_path()).expect("text"), "a record\n");
    std::fs::write(path.as_path(), vec![b'x'; 65]).expect("a longer record");
    let refused: String = read_plain_file(path.as_path(), 64)
        .expect_err("refused")
        .to_string();
    assert!(refused.contains("larger"), "{refused}");
    remove(parent.as_path());
}

/// What:
///  How many bytes of filler a first-line control writes after the line it reads,
///  so the file is several megabytes.
/// Why:
///  The control reads files of this length and of twice it,
///  and the bytes taken may not grow with the filler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILLER_BYTES = 4 * 1024 * 1024;
/// ```
const FILLER_BYTES: usize = 4 << 20;

/// What:
///  The first-line reader keeps only the bytes through the first line break,
///  and the bytes it takes do not grow with the rest of the file.
/// Why:
///  A reflog of several megabytes is read for its oldest line,
///  so a reader that read whole files would take megabytes for one line.
#[test]
fn the_first_line_reader_reads_no_more_as_the_file_grows() {
    let parent: PathBuf = fixture("plain-file-first-line");
    let path: PathBuf = parent.join("record");
    let first_line: &[u8] = b"the first line\n";
    let mut one: Vec<u8> = first_line.to_vec();
    one.extend(vec![b'x'; FILLER_BYTES]);
    let mut two: Vec<u8> = first_line.to_vec();
    two.extend(vec![b'y'; FILLER_BYTES * 2]);
    std::fs::write(path.as_path(), one.as_slice()).expect("a file of several megabytes");
    let _ignored: Vec<PathBuf> = take_reads();
    let _ignored_bytes: u64 = take_bytes_read();
    assert_eq!(
        read_plain_file_first_line(path.as_path(), SMALL_FILE_LIMIT).expect("first line"),
        first_line
    );
    let shorter_read: u64 = take_bytes_read();
    std::fs::write(path.as_path(), two.as_slice()).expect("a longer file");
    assert_eq!(
        read_plain_file_first_line(path.as_path(), SMALL_FILE_LIMIT).expect("first line"),
        first_line
    );
    let longer_read: u64 = take_bytes_read();
    assert_eq!(
        longer_read, shorter_read,
        "the bytes taken do not grow with the rest of the file"
    );
    assert!(
        longer_read < two.len() as u64,
        "one line of a file of several megabytes takes fewer bytes than the file"
    );
    std::fs::write(path.as_path(), vec![b'z'; FILLER_BYTES]).expect("a file with no line break");
    let whole_limit: u64 = u64::try_from(FILLER_BYTES).expect("the filler length fits");
    assert_eq!(
        read_plain_file_first_line(path.as_path(), whole_limit)
            .expect("a file with no line break is one line")
            .len(),
        FILLER_BYTES
    );
    let too_small: u64 = u64::try_from(first_line.len()).expect("the first line length fits");
    let refused: String = read_plain_file_first_line(path.as_path(), too_small)
        .expect_err("a first line past the limit is refused")
        .to_string();
    assert!(refused.contains("larger"), "{refused}");
    remove(parent.as_path());
}

/// A caller's own limit bounds the text it reads,
/// so a file the system's state sizes is refused rather than read whole.
/// Why:
///  The mount tables and child lists a command reads under `/proc` are as long as the mounts and children that exist,
///  and the limit is the caller's because no one bound fits both a mount table and a process name.
#[test]
fn the_text_reader_takes_the_callers_own_limit() {
    let parent: PathBuf = fixture("plain-file-text-limit");
    let path: PathBuf = parent.join("table");
    std::fs::write(path.as_path(), "a record\n").expect("record");
    assert_eq!(
        read_plain_text_at(path.as_path(), 64).expect("text"),
        "a record\n"
    );
    std::fs::write(path.as_path(), vec![b'x'; 65]).expect("a longer record");
    let refused: String = read_plain_text_at(path.as_path(), 64)
        .expect_err("refused")
        .to_string();
    assert!(refused.contains("larger"), "{refused}");
    assert_eq!(
        read_plain_text_at(path.as_path(), MOUNT_TABLE_LIMIT)
            .expect("under the mount table's own bound")
            .len(),
        65
    );
    remove(parent.as_path());
}

/// A named pipe and a directory are each refused at once,
/// and a symbolic link is not followed.
#[test]
fn anything_that_is_not_a_plain_file_is_refused_at_once() {
    let parent: PathBuf = fixture("plain-file-kinds");
    let pipe: PathBuf = parent.join("pipe");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        pipe.as_path(),
        0o600,
    )
    .expect("named pipe");
    let read = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
        return read_plain_file(pipe.as_path(), SMALL_FILE_LIMIT).map_err(|error| {
            return error.to_string();
        });
    });
    let Some(outcome) = read else {
        panic!("reading a named pipe did not finish within five seconds")
    };
    let refused: String = outcome.expect_err("refused");
    assert!(refused.contains("not a plain file"), "{refused}");
    let directory: PathBuf = parent.join("directory");
    std::fs::create_dir(directory.as_path()).expect("directory");
    assert!(
        read_plain_file(directory.as_path(), SMALL_FILE_LIMIT)
            .expect_err("refused")
            .to_string()
            .contains("not a plain file")
    );
    let record: PathBuf = parent.join("record");
    std::fs::write(record.as_path(), b"a record\n").expect("record");
    let link: PathBuf = parent.join("link");
    std::os::unix::fs::symlink(record.as_path(), link.as_path()).expect("link");
    assert!(
        read_plain_file(link.as_path(), SMALL_FILE_LIMIT).is_err(),
        "a link is not followed"
    );
    assert_eq!(
        read_plain_file(record.as_path(), SMALL_FILE_LIMIT).expect("the file itself"),
        b"a record\n"
    );
    remove(parent.as_path());
}

/// What:
///  A plain file is written whole,
/// and a link,
/// a named pipe or a directory at the name is refused.
/// Why:
///   A write that follows a link replaces the file it points at,
/// and one that opens a named pipe waits for a reader;
///  both are entries another process may leave at a name the wrapper writes.
#[test]
fn a_plain_file_is_written_and_anything_else_is_refused() {
    let parent: PathBuf = fixture("plain-file-write");
    let record: PathBuf = parent.join("record");
    write_plain_file(record.as_path(), b"a manifest\n").expect("an ordinary name is written");
    assert_eq!(
        read_plain_file(record.as_path(), SMALL_FILE_LIMIT).expect("read"),
        b"a manifest\n"
    );
    write_plain_file(record.as_path(), b"shorter")
        .expect("a name that is already a plain file is written over");
    assert_eq!(
        read_plain_file(record.as_path(), SMALL_FILE_LIMIT).expect("read"),
        b"shorter"
    );
    let link: PathBuf = parent.join("link");
    std::os::unix::fs::symlink(record.as_path(), link.as_path()).expect("link");
    assert!(
        write_plain_file(link.as_path(), b"through").is_err(),
        "a link is not written through"
    );
    assert_eq!(
        read_plain_file(record.as_path(), SMALL_FILE_LIMIT).expect("read"),
        b"shorter",
        "the file it points at keeps its bytes"
    );
    let pipe: PathBuf = parent.join("pipe");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        pipe.as_path(),
        0o600,
    )
    .expect("named pipe");
    let written =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            return write_plain_file(pipe.as_path(), b"into a pipe")
                .map_err(|error| return error.to_string());
        });
    let Some(finished) = written else {
        panic!("writing a named pipe did not finish within five seconds")
    };
    let refused: String = finished.expect_err("refused");
    assert!(refused.contains("not a plain file"), "{refused}");
    let directory: PathBuf = parent.join("directory");
    std::fs::create_dir(directory.as_path()).expect("directory");
    assert!(
        write_plain_file(directory.as_path(), b"into a directory").is_err(),
        "a directory is refused"
    );
    remove(parent.as_path());
}

/// Text that is not UTF-8 is refused as not text,
/// and the same bytes are still read as bytes.
#[test]
fn bytes_that_are_not_text_are_refused_as_text() {
    let parent: PathBuf = fixture("plain-file-text");
    let path: PathBuf = parent.join("record");
    std::fs::write(path.as_path(), [0xff_u8, 0xfe]).expect("bytes");
    let refused: String = read_plain_text(path.as_path())
        .expect_err("not text")
        .to_string();
    assert!(refused.contains("not text"), "{refused}");
    assert_eq!(
        read_plain_file(path.as_path(), SMALL_FILE_LIMIT).expect("bytes"),
        [0xff_u8, 0xfe]
    );
    remove(parent.as_path());
}

/// A named pipe and a directory both open at once through the non-blocking open,
/// which asks nothing about the type,
/// so a caller that sets a time on a name cannot be made to wait (issue 6415).
#[test]
fn the_non_blocking_open_answers_a_pipe_and_a_directory_at_once() {
    let parent: PathBuf = fixture("plain-file-open-without-blocking");
    let pipe: PathBuf = parent.join("pipe");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        pipe.as_path(),
        0o600,
    )
    .expect("named pipe");
    let directory: PathBuf = parent.join("directory");
    std::fs::create_dir(directory.as_path()).expect("directory");
    let opened =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within(move || {
            let on_a_pipe: bool = open_without_blocking(pipe.as_path()).is_ok();
            let on_a_directory: bool = open_without_blocking(directory.as_path()).is_ok();
            return (on_a_pipe, on_a_directory);
        });
    let Some((on_a_pipe, on_a_directory)) = opened else {
        panic!("the non-blocking open waited on a name it should answer at once")
    };
    assert!(on_a_pipe, "a pipe opens without a writer");
    assert!(
        on_a_directory,
        "a directory opens, because a caller may set its time"
    );
    remove(parent.as_path());
}

/// A copy reads every byte of its source across its chunks,
///  keeps the source's permission bits,
///  and gives a missing source's own error.
#[test]
fn a_plain_copy_keeps_the_bytes_and_mode_and_refuses_a_missing_source() {
    use std::os::unix::fs::PermissionsExt as _;
    let parent: PathBuf = fixture("plain-file-copy");
    let source: PathBuf = parent.join("index");
    let destination: PathBuf = parent.join("copy");
    let bytes: Vec<u8> = (0..(COPY_CHUNK_BYTES * 2 + 17))
        .map(|index| return (index % 251) as u8)
        .collect();
    std::fs::write(source.as_path(), bytes.as_slice()).expect("source");
    std::fs::set_permissions(source.as_path(), std::fs::Permissions::from_mode(0o751))
        .expect("source mode");
    assert_eq!(
        copy_file_bytes_by_reading_and_writing(source.as_path(), destination.as_path())
            .expect("copy"),
        bytes.len() as u64
    );
    assert_eq!(
        std::fs::read(destination.as_path()).expect("copy bytes"),
        bytes
    );
    let mode: u32 = std::fs::metadata(destination.as_path())
        .expect("copy metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o751, "the copy keeps the source's mode");
    let missing: PathBuf = parent.join("absent");
    let refused: PathBuf = parent.join("refused-copy");
    let error = copy_file_bytes_by_reading_and_writing(missing.as_path(), refused.as_path())
        .expect_err("missing source");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    assert!(!refused.exists(), "a missing source makes no destination");
    remove(parent.as_path());
}

/// What a copy that is cut off leaves is as private as its source,
///  because the destination has the source's permission bits while it is still empty:
///  a new one,
///  and one that was there with wider bits.
#[test]
fn a_plain_copy_has_the_mode_of_its_source_before_its_first_byte() {
    use std::os::unix::fs::PermissionsExt as _;
    let parent: PathBuf = fixture("plain-file-copy-private");
    let source: PathBuf = parent.join("private");
    std::fs::write(source.as_path(), b"for one account").expect("source");
    std::fs::set_permissions(source.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("source mode");
    let standing: PathBuf = parent.join("standing");
    std::fs::write(standing.as_path(), b"older bytes").expect("standing destination");
    std::fs::set_permissions(standing.as_path(), std::fs::Permissions::from_mode(0o644))
        .expect("standing mode");
    for destination in [parent.join("new"), standing] {
        let (_input, output) =
            opened_for_a_copy(source.as_path(), destination.as_path()).expect("the open copy");
        let found: std::fs::Metadata = output.metadata().expect("destination metadata");
        assert_eq!(found.len(), 0, "nothing was written yet");
        assert_eq!(
            found.permissions().mode() & 0o777,
            0o600,
            "{} is as private as its source",
            destination.display()
        );
    }
    remove(parent.as_path());
}

/// A link at the source is read through,
///  as a person may keep a setting of the repository elsewhere,
///  and a link at the destination is refused and its file left alone.
#[test]
fn a_plain_copy_reads_through_a_link_and_writes_through_none() {
    let parent: PathBuf = fixture("plain-file-copy-link");
    let kept: PathBuf = parent.join("kept-elsewhere");
    let linked: PathBuf = parent.join("linked");
    let copy: PathBuf = parent.join("copy");
    std::fs::write(kept.as_path(), b"a setting\n").expect("the linked file");
    std::os::unix::fs::symlink(kept.as_path(), linked.as_path()).expect("the link");
    let _copied: u64 = copy_file_bytes_by_reading_and_writing(linked.as_path(), copy.as_path())
        .expect("the copy through the link");
    assert_eq!(
        std::fs::read(copy.as_path()).expect("the copy"),
        b"a setting\n"
    );
    let other: PathBuf = parent.join("other");
    std::fs::write(other.as_path(), b"other bytes\n").expect("another file");
    assert!(
        copy_file_bytes_by_reading_and_writing(other.as_path(), linked.as_path()).is_err(),
        "a link at the destination is refused"
    );
    assert_eq!(
        std::fs::read(kept.as_path()).expect("the linked file"),
        b"a setting\n",
        "the file behind the link keeps its bytes"
    );
    remove(parent.as_path());
}

/// A copy keeps reading until the source ends,
///  so bytes appended after the first read are copied as well.
#[test]
fn a_source_that_grows_while_it_is_copied_has_its_new_bytes_copied() {
    struct GrowingSource {
        file: std::fs::File,
        path: PathBuf,
        grew: bool,
    }
    impl Read for GrowingSource {
        fn read(
            &mut self,
            buffer: &mut [u8],
        ) -> std::io::Result<usize> {
            let count: usize = self.file.read(buffer)?;
            if !self.grew {
                self.grew = true;
                let mut appended: std::fs::OpenOptions = std::fs::OpenOptions::new();
                let mut append: std::fs::File = appended.append(true).open(self.path.as_path())?;
                append.write_all(b"grew after the first read\n")?;
            }
            return Ok(count);
        }
    }
    let parent: PathBuf = fixture("plain-file-copy-grow");
    let source: PathBuf = parent.join("source");
    let destination: PathBuf = parent.join("destination");
    std::fs::write(source.as_path(), b"first part\n").expect("source");
    let mut reader = GrowingSource {
        file: std::fs::File::open(source.as_path()).expect("open source"),
        path: source.clone(),
        grew: false,
    };
    let mut output: std::fs::File = std::fs::File::create(destination.as_path()).expect("copy");
    let copied: u64 =
        copy_open_bytes_by_reading_and_writing(&mut reader, &mut output).expect("copy");
    assert_eq!(
        copied,
        (b"first part\n".len() + b"grew after the first read\n".len()) as u64
    );
    assert_eq!(
        std::fs::read(destination.as_path()).expect("copy bytes"),
        b"first part\ngrew after the first read\n"
    );
    remove(parent.as_path());
}
