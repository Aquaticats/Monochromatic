//! What:
//!     Values for opening a port:
//!     the blocking rule,
//!     what waits on the port,
//!     the kind of network and the request values.
//! Why:
//!     Keeping these beside the other screen values lets the main values file stay under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { BlockingRule, OpenPortRequest, ThisNetwork, WaitingProgram } from './open_port_values.ts';
//! ```

/// What:
///     `crate::word_lookup_types::ProgramMatch` is the program match a named waiting program carries.
/// Why:
///     The waiting program value includes the same lookup result other values use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `BlockingRule` names one blocking rule and whether it came with Windows.
/// Why:
///     Opening a port and allowing a program name each rule they delete,
///     and say which came with Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockingRule = { name: string; came_with_windows: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockingRule {
    /// The rule's name as Windows shows it.
    pub name: String,
    /// Whether Windows made the rule,
    /// so the screen says Windows may bring it back in an update.
    pub came_with_windows: bool,
}

/// What:
///     `WaitingProgram` is what the lookup learned about the program waiting for visitors on a port:
///     nothing waits,
///     a program waits whose name Windows does not tell,
///     or a named program with the Windows services it runs.
///     Its sibling is `Option<ProgramMatch>`,
///     which would merge "nothing waits" with "something waits but Windows will not name it".
/// Why:
///     `wfwc open` must never call an unnamed waiting program nothing,
///     and it must know which Windows service a shared host runs when Windows tells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitingProgram =
///   | { kind: 'nothing' }
///   | { kind: 'unnamed' }
///   | { kind: 'named'; program: ProgramMatch; services: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WaitingProgram {
    /// Nothing on this PC waits on the port.
    Nothing,
    /// A program waits on the port,
    /// but Windows does not tell its name.
    Unnamed,
    /// One named program waits on the port,
    /// with the Windows services running inside its process when Windows tells them.
    Named {
        /// The waiting program file with its path,
        /// product name and signer.
        program: ProgramMatch,
        /// The Windows services running in the waiting program's process,
        /// as Windows reports them,
        /// empty when Windows does not say.
        services: Vec<String>,
    },
}

/// What:
///     `ThisNetwork` is what Windows takes the network for that this PC is on now.
///     `Copy` lets it be handed on like a number.
/// Why:
///     An opened port lets in people on a home network only.
///     Windows takes every new network for a public one until somebody changes that,
///     so "your home network" may be one that nobody gets in from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThisNetwork = 'home' | 'public' | 'work';
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ThisNetwork {
    /// A home network,
    /// or none at all,
    /// where there is nothing to warn about.
    #[default]
    Home,
    /// A network Windows treats as a public one.
    Public,
    /// The network of a company,
    /// which Windows calls a domain.
    Work,
}

/// What:
///     `OpenPortRequest` is everything the `wfwc open <port>` screen needs:
///     the port,
///     any waiting program and any rule that turns visitors away.
/// Why:
///     The open-port confirmation says whether something waits,
///     what is deleted and who the rule lets in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenPortRequest = {
///   port: number;
///   waiting_program: WaitingProgram;
///   blocking_rule?: BlockingRule;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenPortRequest {
    /// The incoming port to open;
    /// `u16` holds the Windows port range,
    /// where `u32` would allow impossible ports.
    pub port: u16,
    /// Whether something waits for visitors on that port,
    /// and what the lookup knows of it.
    pub waiting_program: WaitingProgram,
    /// The rule blocking visitors on that port,
    /// when one exists.
    pub blocking_rule: Option<BlockingRule>,
    /// The rule that blocks the waiting program itself,
    /// when one exists.
    pub blocked_program_rule: Option<BlockingRule>,
    /// Another rule that still lets visitors in on this port,
    /// when one exists.
    pub other_rule_letting_visitors_in: Option<String>,
    /// The kind of network this PC is on now.
    pub this_network: ThisNetwork,
}
