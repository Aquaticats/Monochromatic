//! Directory reads started on a worker thread,
//!  delivered back to the GTK main context.
//!
//! Reading a large or slow directory synchronously here would freeze the GTK main loop and
//! keystrokes for the whole read;
//!  so each pane starts a worker and waits on an async channel.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function startDirectoryRead(path: string, generation: number): Promise<Snapshot> {
//!   return new Promise(resolve => worker.postMessage({ path, generation }, result => resolve(result)));
//! }
//! ```

/// What:
///  imports the I/O result type.
/// Why:
///  the worker returns either a directory snapshot or the operating system's read error.
use std::io;
/// What:
///  imports the owned path type moved to the worker thread.
/// Why:
///  the worker owns the path while the main thread keeps rendering.
use std::path::PathBuf;

/// What:
///  imports the snapshot type returned by the shared filesystem read.
/// Why:
///  the main thread builds the listing widget from this value.
use file_manager::types::DirectorySnapshot;

/// What:
///  start a worker thread that reads `path` at `generation` and send its result back.
/// Why:
///  the GTK main thread gets control back immediately and drains the receiver with `glib::spawn_future_local`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receiver = startDirectoryRead(path, generation);
/// ```
pub(crate) fn start_directory_read(
    path: PathBuf,
    generation: u64,
) -> async_channel::Receiver<io::Result<DirectorySnapshot>> {
    return start_directory_read_with(
        path,
        move |owned_path| return file_manager::fs::read_directory(&owned_path, generation),
    );
}

/// What:
///  the injectable core of [`start_directory_read`]:
///  run `read` on a new thread and send its result through an async channel.
/// Why:
///  tests can replace the filesystem read with a stand-in that records its thread id and
///  proves the read never runs on the caller's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startDirectoryReadWith(path, read): Channel<Result> {
///   const channel = makeChannel();
///   spawnThread(() => channel.send(read(path)));
///   return channel;
/// }
/// ```
fn start_directory_read_with<R>(
    path: PathBuf,
    read: R,
) -> async_channel::Receiver<io::Result<DirectorySnapshot>>
where
    R: FnOnce(PathBuf) -> io::Result<DirectorySnapshot> + Send + 'static,
{
    let (sender, receiver) = async_channel::bounded(1);
    std::thread::Builder::new()
        .name("directory-reader".to_owned())
        .spawn(move || {
            let result = read(path);
            let _ = sender.send_blocking(result);
        })
        .expect("spawn directory reader thread");
    return receiver;
}

/// Unit tests for the worker-thread directory read.
#[cfg(test)]
#[path = "directory_read_tests.rs"]
mod tests;
