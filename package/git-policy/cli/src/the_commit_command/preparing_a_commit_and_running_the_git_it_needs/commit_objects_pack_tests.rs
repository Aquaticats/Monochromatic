//! What:
//!  Controls for the pack writer's workers:
//!  a thread the system refuses leaves its part to the thread that asked,
//!  and the pack and its index are the same bytes either way.
//! Why:
//!  A refused thread used to panic inside `Scope::spawn`,
//!  so a commit at its process limit ended in an internal error
//!  although a slower commit would have done (issue 6995).
//!  The control refuses the thread on purpose in a child of its own
//!  (`no_threads_child_test_support`) and through the start seam,
//!  so it never depends on how close a memory limit happens to come to a thread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(packAndIndexWithThreads).toEqual(packAndIndexWhenThreadStartsAreRefused);
//! ```

/// The pack writer and the object format its names take.
use super::{
    ObjectFormat,
    Pack,
};
/// The fixture folder and its removal.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// The child whose process limit refuses every thread,
/// and the lift of that limit for the arm that starts threads.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::{
    let_threads_start_again,
    refuse_threads_again,
    run_the_body_where_no_thread_can_start,
};
/// The seam that refuses every scoped start on this thread,
/// as the system does when it has no thread to give.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::RefusedStarts;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// How many blobs one arm packs.
/// It is more than one worker,
/// so the threaded arm starts more than one thread.
const BLOBS: usize = 16;

/// What:
///  The bytes the two arms pack,
///  each blob distinct so an entry written into the wrong slot changes the pack.
/// Why:
///  A pack of equal blobs could pass while two workers swapped their slots,
///  so the bytes must tell the slots apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const contents = Array.from({ length: BLOBS }, (_, n) => Buffer.from(`blob ${n}\n`.repeat(n + 1)));
/// ```
fn blob_contents() -> Vec<Vec<u8>> {
    let mut contents: Vec<Vec<u8>> = Vec::with_capacity(BLOBS);
    for number in 0..BLOBS {
        contents.push(format!("blob {number}\n").repeat(number + 1).into_bytes());
    }
    return contents;
}

/// What:
///  Every file in `objects`'s pack folder,
///  by name in ascending order,
///  with the bytes each holds.
/// Why:
///  The pack and its index have names that carry the pack's checksum,
///  so comparing the whole folder compares both names and both byte lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packFilesIn(objects) { return readdir(join(objects, 'pack')).sort().map((name) => [name, readFile(join(objects, 'pack', name))]); }
/// ```
fn pack_files_in(objects: &Path) -> Vec<(String, Vec<u8>)> {
    let folder: PathBuf = objects.join("pack");
    let mut names: Vec<String> = Vec::new();
    for found in std::fs::read_dir(folder.as_path()).expect("the pack folder") {
        let entry: std::fs::DirEntry = found.expect("an entry of the pack folder");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let mut files: Vec<(String, Vec<u8>)> = Vec::with_capacity(names.len());
    for name in names {
        let bytes: Vec<u8> =
            std::fs::read(folder.join(name.as_str())).expect("the bytes of one pack file");
        files.push((name, bytes));
    }
    return files;
}

/// What:
///  Adds `contents` to a new pack under `objects`,
///  writes it,
///  and answers every pack file it left.
/// Why:
///  Both arms write through the same `Pack` face the commit uses,
///  so the difference between them is only whether a thread can start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenPack(objects, contents) { const pack = new Pack(objects, 'sha1'); if (!pack.add(contents) || !pack.write()) throw new Error('pack failed'); return packFilesIn(objects); }
/// ```
fn written_pack(
    objects: &Path,
    contents: &[Vec<u8>],
) -> Vec<(String, Vec<u8>)> {
    let mut pack: Pack = Pack::new(objects, ObjectFormat::Sha1);
    assert!(pack.add(contents), "the pack takes every blob");
    assert!(pack.write(), "the pack and its index are written");
    return pack_files_in(objects);
}

/// What:
///  A pack written with threads and one written with every thread start refused:
///  both hold the same pack and the same index,
///  byte for byte.
/// Why:
///  The issue's promise is that a refused thread is no end
///  and the commit is the same:
///  the arm with threads is the positive control,
///  and the refused arm runs in a child whose process limit is one
///  and with the scoped start seam active,
///  so the refusal is by design and not by chance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(writtenPack(inlineObjects, contents)).toEqual(writtenPack(threadedObjects, contents));
/// ```
#[test]
fn a_refused_thread_packs_the_same_pack_and_index_on_the_thread_that_asked() {
    run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_refused_thread_packs_the_same_pack_and_index_on_the_thread_that_asked",
        || {
            let_threads_start_again()
                .expect("the process limit rises so the fixture and the control arm can start their threads");
            let root: PathBuf = fixture("commit-objects-pack-refused-thread");
            let contents: Vec<Vec<u8>> = blob_contents();
            let threaded_objects: PathBuf = root.join("threaded/objects");
            let refused_objects: PathBuf = root.join("refused/objects");
            let threaded: Vec<(String, Vec<u8>)> =
                written_pack(threaded_objects.as_path(), contents.as_slice());
            let _refused = RefusedStarts::here();
            refuse_threads_again()
                .expect("the process limit falls so every thread start is refused");
            let refused: Vec<(String, Vec<u8>)> =
                written_pack(refused_objects.as_path(), contents.as_slice());
            assert!(
                !threaded.is_empty(),
                "the control arm wrote the pack and its index: {threaded:?}"
            );
            assert_eq!(
                refused, threaded,
                "a refused thread writes the same pack and index bytes as threads do"
            );
            remove(root.as_path());
        },
    );
}
