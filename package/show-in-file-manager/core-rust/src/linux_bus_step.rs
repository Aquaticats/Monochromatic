//! Bounded bus steps shared by the FileManager1 call and the portal call.
//!
//! What:
//!     `Bound` says what ends a step:
//!     the program's duration or a test gate,
//!     `StepError` tells a timeout from an error answer,
//!     and `bounded` and `connect` run each zbus future under that bound.
//! Why:
//!     both selection calls use the same bound and the same runtime,
//!     and only an error answer falls back to opening the folder alone.

/// Imports the future trait for the gated test future and the bounded work.
use std::future::Future;
/// Imports the pin type that keeps the boxed work future pinned.
#[cfg(test)]
use std::pin::Pin;
/// Imports the shared owner of a test gate.
#[cfg(test)]
use std::sync::Arc;
/// Imports the condition variable a blocking test wait sleeps on.
#[cfg(test)]
use std::sync::Condvar;
/// Imports the lock that protects the gate state.
#[cfg(test)]
use std::sync::Mutex;
/// Imports the context of a poll.
#[cfg(test)]
use std::task::Context;
/// Imports the poll result of a future.
#[cfg(test)]
use std::task::Poll;
/// Imports the waker that closing the gate wakes.
#[cfg(test)]
use std::task::Waker;
/// Imports the length of time each step may take.
use std::time::Duration;

/// Imports the bus connection the portal and FileManager1 calls build.
use zbus::Connection;

/// Imports the shared runtime whose timer bounds every step.
use zruntime::SharedRuntime;

/// Imports the failure the caller decides the fallback from.
use super::StepFailure;

/// What ends a bounded bus step.
pub(crate) enum Bound {
    /// The step runs out of time after this span (the program's value is `STEP_BOUND`).
    After(
        /// The span after which the step times out.
        Duration,
    ),
    /// A test closes the gate to end the step at a moment it chooses.
    #[cfg(test)]
    Gate(
        /// The gate the test closes to end the step.
        Arc<Gate>,
    ),
}

/// Tells the builder what method timeout a step gets.
impl Bound {
    /// What:
    ///     `method_timeout` answers the timeout the connection carries,
    ///     or `None` when a test gate alone ends the step.
    /// Why:
    ///     a connection timeout in a gated test would decide the answer by a clock.
    pub(super) fn method_timeout(&self) -> Option<Duration> {
        return match self {
            Self::After(duration) => Some(*duration),
            #[cfg(test)]
            Self::Gate(_) => None,
        };
    }

    /// What:
    ///     `waited_text` words the wait for the `NoAnswer` failure.
    /// Why:
    ///     the program reports its duration while a test gate names no clock.
    pub(super) fn waited_text(&self) -> String {
        return match self {
            Self::After(duration) => format!("within {duration:?}"),
            #[cfg(test)]
            Self::Gate(_) => "within its bound".to_string(),
        };
    }
}

/// A gate a test closes to end a bus step at a moment it chooses.
#[cfg(test)]
pub(crate) struct Gate {
    /// Whether the gate is closed and the wakers waiting for that.
    state: Mutex<GateState>,
    /// Wakes a blocking test wait when the gate closes.
    closed_signal: Condvar,
}

/// The closed flag and the wakers a gate wakes when it closes.
#[cfg(test)]
struct GateState {
    /// Whether the test closed the gate.
    closed: bool,
    /// The wakers that wait for the gate to close.
    wakers: Vec<Waker>,
}

/// Methods of a test gate.
#[cfg(test)]
impl Gate {
    /// What:
    ///     `new` builds an open gate shared by the test and the step it ends.
    /// Why:
    ///     the test closes it only after the played service has the call.
    pub(crate) fn new() -> Arc<Self> {
        return Arc::new(Self {
            state: Mutex::new(GateState {
                closed: false,
                wakers: Vec::new(),
            }),
            closed_signal: Condvar::new(),
        });
    }

    /// What:
    ///     `close` closes the gate and wakes every waiter.
    /// Why:
    ///     only the test decides when the bound ends.
    pub(crate) fn close(&self) {
        let mut state = self.state.lock().expect("the gate lock is not poisoned");
        state.closed = true;
        for waker in state.wakers.drain(..) {
            waker.wake();
        }
        self.closed_signal.notify_all();
    }

    /// What:
    ///     `wait_blocking` waits on this thread until the gate closes.
    /// Why:
    ///     the folder-opener test waits for its gate without a clock.
    pub(crate) fn wait_blocking(&self) {
        let mut state = self.state.lock().expect("the gate lock is not poisoned");
        while !state.closed {
            state = self
                .closed_signal
                .wait(state)
                .expect("the gate lock is not poisoned");
        }
    }

    /// What:
    ///     `wait` answers a future that finishes when the gate closes.
    /// Why:
    ///     the bounded step polls it beside its work.
    fn wait(self: &Arc<Self>) -> GateWait {
        return GateWait {
            gate: Arc::clone(self),
        };
    }
}

/// The future that waits for a gate to close.
#[cfg(test)]
struct GateWait {
    /// The shared gate whose closure finishes this wait.
    gate: Arc<Gate>,
}

/// The wait for a gate closes when the gate does.
#[cfg(test)]
impl Future for GateWait {
    /// This wait has no value.
    type Output = ();
    /// Polls whether the gate has closed.
    fn poll(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<()> {
        let mut state = self
            .gate
            .state
            .lock()
            .expect("the gate lock is not poisoned");
        if state.closed {
            return Poll::Ready(());
        }
        if !state
            .wakers
            .iter()
            .any(|waker| return waker.will_wake(cx.waker()))
        {
            state.wakers.push(cx.waker().clone());
        }
        return Poll::Pending;
    }
}

/// What:
///     `Gated` runs a bus step's work until it finishes or its gate closes.
/// Why:
///     the test ends the wait itself instead of a clock deciding it.
#[cfg(test)]
struct Gated<W> {
    /// The boxed work future of the bus step.
    work: Pin<Box<W>>,
    /// The wait that finishes when the test closes the gate.
    closed: GateWait,
}

/// The gated future answers the work's outcome or its gate ended first.
#[cfg(test)]
impl<W: Future> Future for Gated<W> {
    /// This future answers the work's outcome or `Err` when the gate closed first.
    type Output = Result<W::Output, ()>;
    /// Polls the gate first and then the work.
    fn poll(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Poll::Ready(()) = Pin::new(&mut this.closed).poll(cx) {
            return Poll::Ready(Err(()));
        }
        return match this.work.as_mut().poll(cx) {
            Poll::Ready(outcome) => Poll::Ready(Ok(outcome)),
            Poll::Pending => Poll::Pending,
        };
    }
}

/// Why one bounded bus step failed.
pub(super) enum StepError {
    /// The bound ran out before the step or the file manager answered.
    TimedOut,
    /// The bus or the service answered with an error.
    Bus(
        /// The bus error that ended the step.
        zbus::Error,
    ),
}

/// Words a step failure for the caller that decides on the fallback.
impl StepError {
    /// What:
    ///     `into_failure` words the step's failure for the caller that decides on the fallback.
    /// Why:
    ///     a timeout opens nothing more while an error answer falls back to the folder alone.
    pub(super) fn into_failure(
        self,
        bound: &Bound,
    ) -> StepFailure {
        return match self {
            Self::TimedOut => StepFailure::NoAnswer(bound.waited_text()),
            Self::Bus(error) => StepFailure::Refused(error.to_string()),
        };
    }
}

/// What:
///     `classify_bus_error` tells a timeout the bus reported itself from an error answer.
/// Why:
///     zbus reports its own method timeout as an `InputOutput` error of kind `TimedOut`,
///     and that answer must not open a second window either.
fn classify_bus_error(error: zbus::Error) -> StepError {
    let timed_out: bool = match &error {
        zbus::Error::InputOutput(inner) => inner.kind() == std::io::ErrorKind::TimedOut,
        _ => false,
    };
    if timed_out {
        return StepError::TimedOut;
    }
    return StepError::Bus(error);
}

/// What:
///     `step_error_of_io` wraps the runtime's own start failure as a bus step failure.
/// Why:
///     `SharedRuntime::current` answers an `io::Error`,
///     and every error of the step belongs in `StepError::Bus`.
fn step_error_of_io(error: std::io::Error) -> StepError {
    return StepError::Bus(zbus::Error::from(error));
}

/// What:
///     `bounded` runs `work` to its end or drops it when `bound` ends.
/// Why:
///     zbus 6 has no blocking API;
///     `zbus::block_on` runs the runtime whose timer bounds every step on this worker thread.
pub(super) fn bounded<T>(
    bound: &Bound,
    work: impl Future<Output = zbus::Result<T>>,
) -> Result<T, StepError> {
    return zbus::block_on(async {
        let runtime = SharedRuntime::current().map_err(step_error_of_io)?;
        return match bound {
            Bound::After(duration) => match runtime.timeout(*duration, work).await {
                Ok(Ok(value)) => Ok(value),
                Ok(Err(error)) => Err(classify_bus_error(error)),
                Err(timed_out) => {
                    tracing::debug!(?duration, ?timed_out, "a D-Bus step ran out of time");
                    Err(StepError::TimedOut)
                }
            },
            #[cfg(test)]
            Bound::Gate(gate) => {
                let gated = Gated {
                    work: Box::pin(work),
                    closed: gate.wait(),
                };
                match gated.await {
                    Ok(Ok(value)) => Ok(value),
                    Ok(Err(error)) => Err(classify_bus_error(error)),
                    Err(()) => Err(StepError::TimedOut),
                }
            }
        };
    });
}

/// Connects to the bus address or to the program's session bus with a bounded build.
pub(super) async fn connect(
    bus: Option<&str>,
    method_timeout: Option<Duration>,
) -> zbus::Result<Connection> {
    let builder = match bus {
        Some(address) => zbus::connection::Builder::address(address),
        None => zbus::connection::Builder::session(),
    };
    let timed_builder = match method_timeout {
        Some(duration) => builder.method_timeout(duration),
        None => builder,
    };
    return timed_builder.build().await;
}
