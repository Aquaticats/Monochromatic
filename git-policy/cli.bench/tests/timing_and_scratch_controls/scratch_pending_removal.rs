//! What:
//!  A detached writer holds a scratch tree while the first removal future is started,
//!  kept pending,
//!  and later awaited after the writer ends.
//! Why:
//!  Dropping a timed-out first removal and starting a second one does not prove
//!  the original in-flight removal resolves once its holder leaves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removal = removeScratchRoot({ root, deadlineMilliseconds: DEFAULT_HOLDER_DEADLINE_MILLISECONDS });
//! expect(await answeredWithin({ promise: removal, milliseconds: 1000 })).toBe(false);
//! expect(await writer.end()).toBe(0);
//! await removal;
//! expect(await access(root)).rejects.toThrow();
//! ```

/// The scratch removal and holder scan under control.
use git_policy_cli_bench::measure_git_scratch::{
    DEFAULT_HOLDER_DEADLINE_MILLISECONDS,
    find_holders,
    remove_scratch_root,
};
/// Path types for the disposable tree and the native stand-in helper.
use std::path::{
    Path,
    PathBuf,
};
/// Process control for the detached writer this test starts and owns.
use std::process::{
    Child,
    ChildStdin,
    Command,
    ExitStatus,
    Stdio,
};
/// Bounded waits for writer readiness and exit.
use std::time::{
    Duration,
    Instant,
};

/// How long the writer keeps writing when the test fails to end it first.
const WRITER_HOLD_MILLISECONDS: &str = "30000";
/// How long the test observes the in-flight removal before ending the writer.
const UNANSWERED_WINDOW_MILLISECONDS: u64 = 1_000;
/// Bound on waiting for the writer to hold the tree and write in it.
const READINESS_DEADLINE_SECONDS: u64 = 10;
/// Pause between readiness polls.
const READINESS_POLL_MILLISECONDS: u64 = 10;
/// Bound on waiting for the ended writer to exit.
const WRITER_EXIT_DEADLINE_SECONDS: u64 = 10;

/// The detached writer process and the pipe that ends it.
struct DetachedWriter {
    /// The helper process writing into `pack`.
    child: Child,
    /// Open pipe whose close asks the helper to exit zero.
    input: Option<ChildStdin>,
}

/// What:
///  End the detached writer before any assertion can leave it running.
/// Why:
///  A panicking assertion must not leave the process holding the disposable tree.
impl Drop for DetachedWriter {
    fn drop(&mut self) {
        self.input.take();
        let _killed = self.child.kill();
        let _reaped = self.child.wait();
    }
}

/// What:
///  Start the native write-holder helper in the tree it holds.
/// Why:
///  The test owns a real detached writer rather than hoping an unrelated process holds the tree.
impl DetachedWriter {
    /// Start the helper with its working directory in the tree.
    fn start(root: &Path) -> DetachedWriter {
        let mut child: Child = Command::new(helper_binary())
            .arg("write-holder")
            .arg(WRITER_HOLD_MILLISECONDS)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("write-holder helper starts");
        let input: Option<ChildStdin> = child.stdin.take();
        return DetachedWriter {
            child,
            input,
        };
    }

    /// Close the writer's input pipe and wait for its exit status.
    async fn end(&mut self) -> ExitStatus {
        self.input.take();
        return wait_for_exit(
            &mut self.child,
            Duration::from_secs(WRITER_EXIT_DEADLINE_SECONDS),
        )
        .await;
    }
}

/// Return the compiled path of the native stand-in helper.
fn helper_binary() -> PathBuf {
    return PathBuf::from(env!("CARGO_BIN_EXE_measure_git_stand_in"));
}

/// Wait for the writer child to exit under a bounded poll.
async fn wait_for_exit(
    child: &mut Child,
    bound: Duration,
) -> ExitStatus {
    let deadline: Instant = Instant::now() + bound;
    loop {
        match child.try_wait().expect("child status is readable") {
            Some(status) => return status,
            None => {
                if Instant::now() >= deadline {
                    panic!("the detached writer did not exit within the test bound");
                }
                tokio::time::sleep(Duration::from_millis(READINESS_POLL_MILLISECONDS)).await;
            }
        }
    }
}

/// Wait until the helper is a visible holder and has written a file into `pack`.
async fn wait_until_writer_holds(
    root: &Path,
    canonical_root: &Path,
    writer_pid: u32,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(READINESS_DEADLINE_SECONDS);
    loop {
        let holders = find_holders(canonical_root).expect("holder scan succeeds");
        let held_by_writer: bool = holders.iter().any(|holder| {
            return holder.pid == writer_pid as i32;
        });
        let wrote: bool = std::fs::read_dir(root.join("pack"))
            .map(|mut entries| {
                return entries.next().is_some();
            })
            .unwrap_or(false);
        if held_by_writer && wrote {
            return;
        }
        if Instant::now() >= deadline {
            panic!(
                "writer {writer_pid} neither held {} nor wrote in it",
                root.display()
            );
        }
        tokio::time::sleep(Duration::from_millis(READINESS_POLL_MILLISECONDS)).await;
    }
}

/// A detached writer holds the tree until the test ends it,
/// then the original in-flight removal resolves and removes the tree whole.
#[tokio::test]
async fn waits_for_a_detached_writer_then_removes_the_tree_whole() {
    let build_tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(build_tmp.as_path()).expect("target tmp directory exists");
    let temp = tempfile::Builder::new()
        .prefix("timing-scratch-pending-removal-")
        .tempdir_in(build_tmp.as_path())
        .expect("disposable fixture directory exists");
    let root: PathBuf = temp.path().join("root");
    std::fs::create_dir_all(root.join("pack")).expect("pack directory exists");
    let canonical_root: PathBuf = std::fs::canonicalize(root.as_path()).expect("root resolves");
    let mut writer: DetachedWriter = DetachedWriter::start(canonical_root.as_path());
    let writer_pid: u32 = writer.child.id();
    wait_until_writer_holds(root.as_path(), canonical_root.as_path(), writer_pid).await;
    let removal = remove_scratch_root(root.as_path(), Some(DEFAULT_HOLDER_DEADLINE_MILLISECONDS));
    tokio::pin!(removal);
    let answered: bool = tokio::time::timeout(
        Duration::from_millis(UNANSWERED_WINDOW_MILLISECONDS),
        removal.as_mut(),
    )
    .await
    .is_ok();
    assert!(
        !answered,
        "a first removal with a live holder must stay pending"
    );
    let status: ExitStatus = writer.end().await;
    assert_eq!(status.code(), Some(0));
    let outcome = removal.await;
    outcome.expect("the pending first removal resolves after the writer ends");
    assert!(!root.exists(), "the first removal removed the tree whole");
}
