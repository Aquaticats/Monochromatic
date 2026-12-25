//! The dedicated thread that runs every Kotlin provider call away from the caller's thread.

/// Import the I/O result and error kinds.
use std::io;
/// Import the channel types for jobs sent to the provider thread.
use std::sync::mpsc;
/// Import the join handle of the dedicated provider thread.
use std::thread::JoinHandle;

/// What:
///     `pub(crate) trait ProviderJob` is one job the provider thread runs and answers.
/// Why:
///     A named job value carries the work and its reply channel,
///     so the channel needs no boxed closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ProviderJob { run(): void; }
/// ```
pub(crate) trait ProviderJob: Send {
    /// Run the job on the provider thread and send its answer back.
    fn run(self: Box<Self>);
}

/// What:
///     `struct JobWithReply<F, R>` pairs one job with the channel that carries its answer.
///     `<F>` is the job and `<R>` the value it answers.
/// Why:
///     The provider thread knows only `ProviderJob`,
///     so the job and its reply channel travel in one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class JobWithReply<F, R> { constructor(readonly job: F, readonly reply: SyncSender<Result<R>>) {} }
/// ```
struct JobWithReply<F, R> {
    /// The work to run on the provider thread.
    job: F,
    /// Sends the job's answer back to the caller.
    reply: mpsc::SyncSender<io::Result<R>>,
}

/// What:
///     `impl<F, R> ProviderJob for JobWithReply<F, R>` runs the job and sends its answer.
/// Why:
///     The caller waits on the reply channel while the provider thread does the work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// run() { this.reply.send(this.job()); }
/// ```
impl<F, R> ProviderJob for JobWithReply<F, R>
where
    F: FnOnce() -> io::Result<R> + Send + 'static,
    R: Send + 'static,
{
    /// Run the job and send its result on the reply channel;
    /// a closed receiver is ignored.
    fn run(self: Box<Self>) {
        let JobWithReply {
            job,
            reply,
        } = *self;
        let outcome: io::Result<R> = job();
        let _ = reply.send(outcome);
    }
}

/// What:
///     `fn provider_thread_stopped<T>(_: SendError<T>) -> io::Error` names the error of a closed provider thread.
/// Why:
///     `Sender::send` needs a function to map the failure,
///     and this one captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const providerThreadStopped = (): Error => new Error("the provider thread stopped");
/// ```
fn provider_thread_stopped<T>(_: mpsc::SendError<T>) -> io::Error {
    return io::Error::new(io::ErrorKind::BrokenPipe, "the provider thread stopped");
}

/// What:
///     `fn thread_start_failed(error: io::Error) -> io::Error` names the error of a provider thread that did not start.
/// Why:
///     `Builder::spawn` needs a function to map the failure,
///     and this one captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const threadStartFailed = (error: Error): Error => new Error(String(error));
/// ```
fn thread_start_failed(error: io::Error) -> io::Error {
    return io::Error::other(error.to_string());
}

/// One dedicated provider thread that runs every Kotlin provider call away from the caller's thread.
pub(crate) struct ProviderExecutor {
    /// Channel carrying jobs to the provider thread.
    pub(crate) sender: mpsc::Sender<Box<dyn ProviderJob>>,
    /// Provider thread joined when this executor drops.
    pub(crate) join: Option<JoinHandle<()>>,
}

/// Methods of the provider executor.
impl ProviderExecutor {
    /// Start one named provider thread.
    pub(crate) fn start() -> io::Result<ProviderExecutor> {
        let (sender, receiver) = mpsc::channel::<Box<dyn ProviderJob>>();
        let join: JoinHandle<()> = std::thread::Builder::new()
            .name("music-folder-provider".to_owned())
            .spawn(move || {
                while let Ok(job) = receiver.recv() {
                    job.run();
                }
            })
            .map_err(thread_start_failed)?;
        return Ok(ProviderExecutor {
            sender,
            join: Some(join),
        });
    }

    /// Run one job on the provider thread and wait for its answer.
    pub(crate) fn run<F, R>(&self, job: F) -> io::Result<R>
    where
        F: FnOnce() -> io::Result<R> + Send + 'static,
        R: Send + 'static,
    {
        let (reply_sender, reply_receiver) = mpsc::sync_channel::<io::Result<R>>(1);
        let boxed: Box<dyn ProviderJob> = Box::new(JobWithReply {
            job,
            reply: reply_sender,
        });
        self.sender.send(boxed).map_err(provider_thread_stopped)?;
        return match reply_receiver.recv() {
            Ok(outcome) => outcome,
            Err(_) => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "the provider thread stopped before answering",
            )),
        };
    }
}

/// Releasing the provider thread when the executor drops.
impl Drop for ProviderExecutor {
    /// Close the job channel and join the provider thread.
    fn drop(&mut self) {
        let (sender, _) = mpsc::channel::<Box<dyn ProviderJob>>();
        let old: mpsc::Sender<Box<dyn ProviderJob>> = std::mem::replace(&mut self.sender, sender);
        drop(old);
        // Detach rather than join: a provider call that hangs must not make closing the app wait.
        self.join.take();
    }
}
