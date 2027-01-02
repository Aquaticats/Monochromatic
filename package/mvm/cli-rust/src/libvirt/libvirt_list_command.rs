//! What:
//!     Runs one libvirt listing with today's question,
//!     words and deadline.
//! Why:
//!     Today's libvirt listing asks one daemon question first,
//!     then asks `virsh list --all` once,
//!     and starts the daemon itself when nothing answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/session-daemon-question.ts and virsh.ts
//! ```

/// Import the resolver of the virsh command.
/// What:
///     `tool_command` resolves the command from the environment or the host,
///     or nothing when a configured variable is malformed.
///     Its sibling is today's `libvirtTools`.
/// Why:
///     A malformed variable hands the call over before any program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libvirtTools } from './libvirt-tools.ts';
/// ```
use crate::libvirt::libvirt_tool::tool_command;

/// Import the daemon question,
/// the virsh call and what each comes to.
/// What:
///     `probe_daemon` asks whether the session daemon answers,
///     `run_virsh` runs one call,
///     and `failed_call_message` words a call virsh refused.
///     Their sibling is the destroy answer,
/// which uses the same three.
/// Why:
///     One place knows virsh's connection,
///     environment and deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { virsh } from './virsh.ts';
/// ```
use crate::libvirt::running_virsh_for_libvirt::{
    CallOutcome,
    ProbeOutcome,
    failed_call_message,
    probe_daemon,
    run_virsh,
};

/// What running the libvirt listing came to.
/// What:
///     `Answered` carries the table virsh printed,
///     `Failed` carries today's failure message,
///     and `HandOver` asks main to start today's program unchanged.
///     Its sibling is today's `list` result or thrown error.
/// Why:
///     Every case the listing does not answer itself hands over before anything is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListingAnswer = { kind: 'answered'; table: string } | { kind: 'failed'; message: string } | { kind: 'handOver' };
/// ```
pub(crate) enum ListingAnswer {
    /// virsh printed a successful listing.
    Answered {
        /// The printed table.
        table: String,
    },
    /// The listing failed with a message today's program prints.
    Failed {
        /// The failure message without the `mvm: ` prefix.
        message: String,
    },
    /// This program does not answer this call itself.
    HandOver,
}

/// Run the daemon question and the libvirt listing,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn run_listing` chooses virsh,
///     hands over when the command variable is malformed or the command cannot start,
///     hands over when no daemon answers because today's program then starts it,
///     prints a failed command's message,
///     and answers virsh's table.
///     Its sibling is today's `virsh({ args: ['list', '--all'] })`.
/// Why:
///     The dispatcher needs either one complete answer or a hand-over before printing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function list() { const output = await virsh({ args: ['list', '--all'] }); return output; }
/// ```
pub(crate) fn run_listing(who: &monochromatic_who_asked_for_a_command::WhoAsked) -> ListingAnswer {
    let Some(tool) = tool_command(who) else {
        return ListingAnswer::HandOver;
    };
    // When no daemon answers, today's program starts it in its own user unit, which this program does not take over.
    match probe_daemon(who, &tool) {
        ProbeOutcome::Answered => {}
        ProbeOutcome::Absent | ProbeOutcome::CannotStart => return ListingAnswer::HandOver,
        ProbeOutcome::Failed {
            message,
        } => {
            return ListingAnswer::Failed {
                message,
            };
        }
    }
    let args: [&str; 2] = ["list", "--all"];
    return match run_virsh(who, &tool, args.as_slice()) {
        CallOutcome::Success {
            output,
        } => ListingAnswer::Answered {
            table: output,
        },
        CallOutcome::Failed {
            failure,
            ..
        } => ListingAnswer::Failed {
            message: failed_call_message(&tool, args.as_slice(), &failure),
        },
        CallOutcome::Unresponsive {
            message,
        } => ListingAnswer::Failed {
            message,
        },
        // A daemon that left between the question and the listing is started again by today's program.
        CallOutcome::SessionUnavailable {
            ..
        }
        | CallOutcome::CannotStart => ListingAnswer::HandOver,
    };
}
