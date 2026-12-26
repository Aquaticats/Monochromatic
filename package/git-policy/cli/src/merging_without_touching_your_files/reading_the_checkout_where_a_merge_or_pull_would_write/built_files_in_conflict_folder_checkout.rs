//! What:
//!  Checks a merge tree out into the build folder with several Git processes at once.
//! Why:
//!  One `git checkout-index --all` writes every tracked path on one thread;
//!  measured on 2026-12-17 under this host's load of 37 to 47,
//!  one process took 14.3 seconds and four processes took 7.1 seconds for the same tree,
//!  so the checkout is split into contiguous path chunks run on the host's four processors.
//!  Each worker reads a private copy of the tree's index and writes only its own chunk,
//!  so no worker writes another's index or a path another checks out;
//!  every parent directory is made once before the workers start,
//!  because two `checkout-index` processes that create the same leading directory at once made one refuse
//!  with `unable to unlink ...: Is a directory` in a real merge on 2026-12-17.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await checkoutTree(runner, tree, root, index, state); // read-tree, split ls-tree, four checkout-index workers
//! ```

/// The questions an isolated merge asks Git,
/// awaited from the merge's runtime task.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_git_runner::{
    GitReply,
    GitRunner,
};
/// Paths of the folder,
/// the private index and the scratch state folder.
use std::path::{
    Path,
    PathBuf,
};
/// The set of parent directories to make once before the workers start.
use std::collections::BTreeSet;
/// Reading an OS path from the NUL-separated tree listing.
use std::os::unix::ffi::OsStrExt;
/// Running the directory preparation off the runtime's worker thread.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget;

/// The number of checkout-index processes a tree checkout runs at once.
/// Measured on 2026-12-17 on this host's four processors at a load average of 37 to 47:
/// one `checkout-index` took 14.3 seconds and four took 7.1 seconds for 40,309 paths,
/// a ratio of 0.50;
/// four is the number of processors this host reports.
const CHECKOUT_INDEX_WORKERS: usize = 4;

/// The NUL-terminated path chunks one tree checkout gives its workers.
fn split_tree_paths(
    paths: &[u8],
    workers: usize,
) -> Vec<Vec<u8>> {
    let mut chunks: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(workers);
    for _ in 0..workers {
        chunks.push(Vec::new());
    }
    if paths.is_empty() || workers == 0 {
        return chunks;
    }
    let mut parts: Vec<&[u8]> = Vec::<&[u8]>::new();
    let mut start: usize = 0;
    for (index, byte) in paths.iter().enumerate() {
        if *byte == 0 {
            parts.push(&paths[start..=index]);
            start = index + 1;
        }
    }
    if start < paths.len() {
        parts.push(&paths[start..]);
    }
    let count: usize = parts.len();
    for (index, part) in parts.into_iter().enumerate() {
        let worker: usize = index.saturating_mul(workers) / count;
        let chosen: usize = worker.min(workers - 1);
        chunks[chosen].extend_from_slice(part);
    }
    return chunks;
}

/// Make every parent directory named by the NUL-separated tree paths below `root`.
/// Why:
///  Git's `checkout-index` workers each create leading directories as they go,
///  and two workers creating one directory at the same instant made one fail in a real merge on 2026-12-17;
///  making each directory once before any worker starts removes that race.
fn create_parent_directories(
    root: &Path,
    paths: &[u8],
) -> Result<(), String> {
    let mut parents: BTreeSet<PathBuf> = BTreeSet::<PathBuf>::new();
    let mut start: usize = 0;
    for (index, byte) in paths.iter().enumerate() {
        if *byte != 0 {
            continue;
        }
        let bytes: &[u8] = &paths[start..index];
        start = index + 1;
        if bytes.is_empty() {
            continue;
        }
        let relative: &Path = Path::new(std::ffi::OsStr::from_bytes(bytes));
        if let Some(parent) = relative.parent()
            && !parent.as_os_str().is_empty()
        {
            parents.insert(parent.to_path_buf());
        }
    }
    if start < paths.len() {
        let relative: &Path = Path::new(std::ffi::OsStr::from_bytes(&paths[start..]));
        if let Some(parent) = relative.parent()
            && !parent.as_os_str().is_empty()
        {
            parents.insert(parent.to_path_buf());
        }
    }
    for parent in parents {
        let full: PathBuf = root.join(parent.as_path());
        if let Err(error) = std::fs::create_dir_all(full.as_path()) {
            return Err(format!(
                "the build folder's directory {} could not be made: {error}",
                full.display()
            ));
        }
    }
    return Ok(());
}

/// Run one worker's `checkout-index` over its private index and path chunk.
async fn run_worker(
    runner: &dyn GitRunner,
    root: &str,
    worker_index: &Path,
    chunk: &[u8],
) -> Result<(), String> {
    if chunk.is_empty() {
        return Ok(());
    }
    let prefix: String = format!("{root}/");
    let reply: GitReply = match runner
        .run(
            &[
                "checkout-index",
                "--force",
                "--prefix",
                prefix.as_str(),
                "-z",
                "--stdin",
            ],
            Some(chunk),
            Some(worker_index),
        )
        .await
    {
        Ok(found) => found,
        Err(error) => return Err(format!("git checkout-index failed: {error}")),
    };
    if reply.code != Some(0) {
        return Err(format!(
            "git checkout-index failed: {}",
            String::from_utf8_lossy(reply.stderr.as_slice()).trim()
        ));
    }
    return Ok(());
}

/// What:
///  Copy the index once for each worker that has paths to write,
///  and take every copy away again when one of them fails.
/// Why:
///  Two `git checkout-index` processes must not share one index file.
///  The copies are made in a job that may wait for the disk,
///  never on a worker of the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyTheIndexForEachWorker(index: string, copies: string[]): void;
/// ```
fn copy_the_index_for_each_worker(
    index: &Path,
    copies: &[PathBuf],
) -> Result<(), String> {
    for copy in copies {
        if let Err(error) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::copy_file_bytes_by_reading_and_writing(
            index,
            copy.as_path(),
        ) {
            remove_the_worker_indexes(copies);
            return Err(format!(
                "the checkout index copy could not be made: {error}"
            ));
        }
    }
    return Ok(());
}

/// What:
///  Take the workers' index copies away.
/// Why:
///  A copy that is not there or cannot go is no fault of the checkout:
///  the state folder that holds them goes with the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheWorkerIndexes(copies: string[]): void;
/// ```
fn remove_the_worker_indexes(copies: &[PathBuf]) {
    for copy in copies {
        let _ = std::fs::remove_file(copy.as_path());
    }
}

/// What:
///  Read `tree` into `index` and write every path of it below `root`
///  with up to four `git checkout-index` processes over disjoint path chunks.
/// Why:
///  The checkout is the longest step of one built-file merge;
///  splitting it by paths keeps every worker's index private and cuts its wall time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkoutTree(runner, tree, root, index, state): Promise<void>;
/// ```
pub(crate) async fn checkout_tree(
    runner: &dyn GitRunner,
    tree: &str,
    root: &Path,
    index: &Path,
    state: &Path,
) -> Result<(), String> {
    let read: GitReply = match runner.run(&["read-tree", tree], None, Some(index)).await {
        Ok(found) => found,
        Err(error) => return Err(format!("git read-tree failed: {error}")),
    };
    if read.code != Some(0) {
        return Err(format!(
            "git read-tree failed: {}",
            String::from_utf8_lossy(read.stderr.as_slice()).trim()
        ));
    }
    let listed: GitReply = match runner
        .run(&["ls-tree", "-r", "-z", "--name-only", tree], None, None)
        .await
    {
        Ok(found) => found,
        Err(error) => return Err(format!("git ls-tree failed: {error}")),
    };
    if listed.code != Some(0) {
        return Err(format!(
            "git ls-tree failed: {}",
            String::from_utf8_lossy(listed.stderr.as_slice()).trim()
        ));
    }
    let Some(root_text) = root.to_str() else {
        return Err(String::from("the build folder's path is not UTF-8 text"));
    };
    let state_for_directories: PathBuf = state.to_path_buf();
    let root_for_directories: PathBuf = root.to_path_buf();
    let paths_for_directories: Vec<u8> = listed.stdout.clone();
    match run_blocking_job_within_the_budget(move || {
        if let Err(error) = std::fs::create_dir_all(state_for_directories.as_path()) {
            return Err(format!("the build state folder could not be made: {error}"));
        }
        return create_parent_directories(
            root_for_directories.as_path(),
            paths_for_directories.as_slice(),
        );
    })
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(reason)) => return Err(reason),
        Err(refusal) => {
            return Err(format!(
                "the build folder's directories could not be made: {refusal}"
            ));
        }
    }
    let chunks: Vec<Vec<u8>> = split_tree_paths(listed.stdout.as_slice(), CHECKOUT_INDEX_WORKERS);
    let mut worker_indexes: Vec<PathBuf> = Vec::<PathBuf>::with_capacity(chunks.len());
    let mut used_indexes: Vec<PathBuf> = Vec::<PathBuf>::with_capacity(chunks.len());
    for (worker, chunk) in chunks.iter().enumerate() {
        let worker_index: PathBuf = state.join(format!("checkout-index-{worker}"));
        if !chunk.is_empty() {
            used_indexes.push(worker_index.clone());
        }
        worker_indexes.push(worker_index);
    }
    let index_to_copy: PathBuf = index.to_path_buf();
    let copies_to_make: Vec<PathBuf> = used_indexes.clone();
    match run_blocking_job_within_the_budget(move || {
        return copy_the_index_for_each_worker(index_to_copy.as_path(), copies_to_make.as_slice());
    })
    .await
    {
        Ok(Ok(())) => {}
        Ok(Err(reason)) => return Err(reason),
        Err(refusal) => {
            return Err(format!(
                "the checkout index copies could not be made: {refusal}"
            ));
        }
    }
    let root_owned: String = root_text.to_owned();
    let result = match worker_indexes.as_slice() {
        [first, second, third, fourth] => {
            let (one, two, three, four) = tokio::join!(
                run_worker(runner, root_owned.as_str(), first, chunks[0].as_slice()),
                run_worker(runner, root_owned.as_str(), second, chunks[1].as_slice()),
                run_worker(runner, root_owned.as_str(), third, chunks[2].as_slice()),
                run_worker(runner, root_owned.as_str(), fourth, chunks[3].as_slice()),
            );
            one.and(two).and(three).and(four)
        }
        _ => Err(String::from(
            "the checkout workers did not match the measured four",
        )),
    };
    let _indexes_removed = run_blocking_job_within_the_budget(move || {
        remove_the_worker_indexes(used_indexes.as_slice());
    })
    .await;
    result?;
    return Ok(());
}

/// The checkout helpers' own controls stay out of the release executable.
#[cfg(test)]
#[path = "built_files_in_conflict_folder_checkout_tests.rs"]
mod tests;
