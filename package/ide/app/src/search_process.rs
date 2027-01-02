//! Read-only ripgrep commands stream concurrently and are explicitly reaped on limits,
//!  cancellation,
//!  and failures.

/// Independent stream outcomes retain useful filename matches when content search fails.
use crate::{
    search::{
        SearchHit,
        SearchResults,
    },
    search_cancel::SearchCancellation,
    search_collect::{
        self,
        Stream,
    },
    search_io,
};
/// Diagnostics identify both the query and the failed subprocess operation.
use anyhow::{
    Context,
    Result,
    bail,
};
/// Native project paths and stdio configuration never pass through shell interpolation.
use std::{
    path::Path,
    process::{
        ExitStatus,
        Stdio,
    },
};
/// Child pipes and process lifetime use Tokio's cancellable I/O rather than blocking the native event loop.
use tokio::{
    io::BufReader,
    process::{
        Child,
        Command,
    },
};

/// What:
///  The ripgrep settings every listing of the project shares:
///  no configuration file,
///  no preprocessor,
///       no decompression,
///  line-buffered output.
///  `[&str; 4]` is a fixed-length array of four texts.
/// Why:
///  The search and the language servers' folder watching list the project with the same ignore rules
///      (`.gitignore`,
///  `.ignore`,
///  `.rgignore`),
///  so both agree on what belongs to it;
///  the search adds hidden files separately while folder watching keeps skipping them.
///  Ripgrep chooses its own thread count,
///  and deterministic post-collection ordering removes any dependence on that choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIPGREP_SETTINGS = ['--no-config', '--no-pre', '--no-search-zip', '--line-buffered'] as const;
/// ```
pub(crate) const RIPGREP_SETTINGS: [&str; 4] = [
    "--no-config",
    "--no-pre",
    "--no-search-zip",
    "--line-buffered",
];

/// What:
///  The three ripgrep arguments that let search follow hidden files the tree shows
///  while excluding the version-control metadata folder `.git`.
///  `--hidden` includes names whose first byte is a dot;
///  `--glob !.git` removes the `.git` folder and everything below it.
/// Why:
///  The tree shows hidden files that git tracks,
///  such as `.github/workflows/ide-release.yml`,
///  while `.git` holds version-control data that is never source to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEARCH_HIDDEN_ARGS = ['--hidden', '--glob', '!.git'] as const;
/// ```
const SEARCH_HIDDEN_ARGS: [&str; 3] = ["--hidden", "--glob", "!.git"];

/// Construct only the required search operation,
///  excluding inherited preprocessing or decompression commands.
fn command(
    root: &Path,
    query: &str,
    stream: Stream,
) -> Command {
    let mut command = Command::new("rg");
    command.current_dir(root);
    command.env_remove("RIPGREP_CONFIG_PATH");
    command.args(RIPGREP_SETTINGS);
    command.args(SEARCH_HIDDEN_ARGS);
    match stream {
        Stream::Paths => {
            command.args(["--files", "--null", "--"]);
        }
        Stream::Contents => {
            command.args(["--json", "--smart-case", "--max-count", "1", "--", query]);
        }
    }
    command.arg(root);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    // kill_on_drop is a final safeguard; normal completion always explicitly waits for the child.
    command.kill_on_drop(true);
    return command;
}

/// Stop an owned process and reap it before returning a capped or cancelled result.
async fn stop(child: &mut Child) -> Result<ExitStatus> {
    if let Some(status) = child
        .try_wait()
        .context("Cannot inspect ripgrep completion")?
    {
        return Ok(status);
    }
    child.kill().await.context("Cannot stop and reap ripgrep")?;
    // Tokio caches a completed child's status, so this returns the status reaped by kill.
    return child
        .wait()
        .await
        .context("Cannot obtain stopped ripgrep status");
}

/// The prepared command seam lets tests exercise pipe/cancellation behavior without a shell script.
async fn execute(
    mut command: Command,
    root: &Path,
    query: &str,
    stream: Stream,
    cancellation: &SearchCancellation,
) -> Result<Option<Vec<SearchHit>>> {
    let signal = cancellation.subscribe();
    if cancellation.is_cancelled() {
        return Ok(None);
    }
    tracing::debug!(?stream, query, root = %root.display(), "starting ripgrep search stream");
    let child = match command.spawn() {
        Ok(started) => started,
        Err(error) => {
            return Err(anyhow::Error::new(error).context(format!(
                "Cannot start ripgrep for query {query:?} in {}. Install ripgrep and ensure rg is available on PATH",
                root.display()
            )));
        }
    };
    return consume(child, root, query, stream, cancellation, signal).await;
}

/// Own and reap an already spawned child;
///  tests can observe its PID without introducing a production debug callback.
async fn consume(
    mut child: Child,
    root: &Path,
    query: &str,
    stream: Stream,
    cancellation: &SearchCancellation,
    mut signal: tokio::sync::watch::Receiver<bool>,
) -> Result<Option<Vec<SearchHit>>> {
    let stdout = child
        .stdout
        .take()
        .context("Ripgrep stdout pipe was not created")?;
    let stderr_pipe = child
        .stderr
        .take()
        .context("Ripgrep stderr pipe was not created")?;
    // What: spawn drains stderr concurrently while select waits for stdout or cancellation.
    // Why: A full stderr pipe must not deadlock a child whose stdout is being parsed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const diagnostics = drainBounded(child.stderr);
    // const output = await race(collect(child.stdout), signal.aborted);
    // ```
    let diagnostics = tokio::spawn(search_io::diagnostic(stderr_pipe));
    let output = tokio::select! {
        result = search_collect::collect(BufReader::new(stdout), root, query, stream) => result.map(Some),
        closed = signal.changed() => {
            if let Err(error) = closed { tracing::debug!(%error, "search cancellation channel closed"); }
            Ok(None)
        }
    };
    let early = match &output {
        Ok(Some(collected)) => collected.capped,
        Ok(None) | Err(_) => true,
    };
    let waited_status = if early {
        stop(&mut child).await
    } else {
        // Drop the waiting borrow before issuing a kill after cancellation.
        let waited = tokio::select! {
            status = child.wait() => Some(status),
            closed = signal.changed() => {
                if let Err(error) = closed { tracing::debug!(%error, "search cancellation channel closed during wait"); }
                None
            }
        };
        if let Some(status) = waited {
            status.context("Cannot wait for ripgrep completion")
        } else {
            stop(&mut child).await
        }
    };
    let status = match waited_status {
        Ok(status) => status,
        Err(error) => {
            diagnostics.abort();
            if let Err(join_error) = diagnostics.await {
                tracing::debug!(%join_error, "stopped diagnostic drain after process cleanup failure");
            }
            return Err(error);
        }
    };
    let stderr = diagnostics
        .await
        .context("Ripgrep diagnostic reader stopped unexpectedly")??;
    if cancellation.is_cancelled() {
        tracing::debug!(
            ?stream,
            "discarding cancelled search stream after process cleanup"
        );
        return Ok(None);
    }
    let read = match output {
        Ok(found) => found,
        Err(error) => {
            return Err(error.context(format!(
                "Cannot read {stream:?} search results for query {query:?}"
            )));
        }
    };
    let Some(collected) = read else {
        return Ok(None);
    };
    if !collected.capped && !status.success() && status.code() != Some(1) {
        bail!(
            "Ripgrep {stream:?} search for query {query:?} in {} exited with {status}: {}",
            root.display(),
            stderr.trim()
        );
    }
    if !stderr.is_empty() {
        tracing::debug!(?stream, diagnostic = stderr, "ripgrep diagnostic output");
    }
    tracing::debug!(
        ?stream,
        results = collected.hits.len(),
        capped = collected.capped,
        "completed ripgrep search stream"
    );
    return Ok(Some(collected.hits));
}

/// Real child pipes exercise cancellation,
///  reaping,
///  diagnostics,
///  and inherited-config exclusion.
#[cfg(test)]
#[path = "search_process_tests.rs"]
mod tests;

/// Execute both bounded streams concurrently;
///  each finished stream is published at once while the other still runs,
///  and a cancelled query never becomes an empty successful reply.
pub(crate) async fn search(
    root: &Path,
    query: &str,
    cancellation: &SearchCancellation,
    on_progress: impl FnMut(SearchResults),
) -> Option<SearchResults> {
    return search_commands(
        command(root, query, Stream::Paths),
        command(root, query, Stream::Contents),
        root,
        query,
        cancellation,
        on_progress,
    )
    .await;
}

/// What:
///  Copy one completed stream snapshot for an intermediate reply,
///  formatting an error again because `anyhow::Error` cannot be cloned.
/// Why:
///  The final result keeps the original error chain while progress replies need independent values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshot(stream: Result<SearchHit[]> | undefined): Result<SearchHit[]> {
///   return stream === undefined ? [] : stream;
/// }
/// ```
fn snapshot(stream: &Option<Result<Vec<SearchHit>>>) -> Result<Vec<SearchHit>> {
    // What: match separates a completed stream from the still-pending placeholder.
    // Why: A pending stream contributes no rows and publishes no error yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stream === undefined) return [];
    // ```
    return match stream {
        Some(Ok(hits)) => Ok(hits.clone()),
        Some(Err(error)) => Err(anyhow::anyhow!("{error:#}")),
        None => Ok(Vec::new()),
    };
}

/// The prepared two-command seam lets tests hold one stream open while observing the other.
async fn search_commands(
    path_command: Command,
    content_command: Command,
    root: &Path,
    query: &str,
    cancellation: &SearchCancellation,
    mut on_progress: impl FnMut(SearchResults),
) -> Option<SearchResults> {
    let path_future = execute(path_command, root, query, Stream::Paths, cancellation);
    let content_future = execute(
        content_command,
        root,
        query,
        Stream::Contents,
        cancellation,
    );
    tokio::pin!(path_future);
    tokio::pin!(content_future);
    let mut paths_state: Option<Result<Vec<SearchHit>>> = None;
    let mut contents_state: Option<Result<Vec<SearchHit>>> = None;
    let mut paths_done = false;
    let mut contents_done = false;
    let mut cancelled = false;
    while !paths_done || !contents_done {
        tokio::select! {
            result = &mut path_future, if !paths_done => {
                paths_done = true;
                // What: match turns one stream outcome into its completed result or a cancellation flag.
                // Why: Cancellation must still await the other child so both are reaped before returning.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const result = await pathPromise;
                // if (result === 'cancelled') cancelled = true; else pathsState = result;
                // ```
                match result {
                    Ok(Some(hits)) => paths_state = Some(Ok(hits)),
                    Ok(None) => cancelled = true,
                    Err(error) => paths_state = Some(Err(error)),
                };
            }
            result = &mut content_future, if !contents_done => {
                contents_done = true;
                // Short form of the stream-outcome match above.
                match result {
                    Ok(Some(hits)) => contents_state = Some(Ok(hits)),
                    Ok(None) => cancelled = true,
                    Err(error) => contents_state = Some(Err(error)),
                };
            }
        }
        let finished = u8::from(paths_done) + u8::from(contents_done);
        if !cancelled && !cancellation.is_cancelled() && finished == 1 {
            on_progress(SearchResults {
                paths: snapshot(&paths_state),
                contents: snapshot(&contents_state),
                paths_pending: !paths_done,
                contents_pending: !contents_done,
            });
        }
    }
    if cancelled || cancellation.is_cancelled() {
        return None;
    }
    let Some(paths) = paths_state else {
        return None;
    };
    let Some(contents) = contents_state else {
        return None;
    };
    return Some(SearchResults {
        paths,
        contents,
        paths_pending: false,
        contents_pending: false,
    });
}
