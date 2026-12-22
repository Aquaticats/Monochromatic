//! What:
//!  Text marks shared by the gate timeline and the gate summary.
//! Why:
//!  Both readers look for the script's own end mark,
//!  so one declared constant keeps the two readers from spelling it differently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { GATE_END_MARK } from './native-rented-gate-script.ts';
//! ```

/// What:
///  `GATE_END_MARK` is the prefix the gate's script stamps when its own program has answered.
/// Why:
///  The timeline ends the gate at this line and the summary reads its status from the text after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_END_MARK = 'GATE-END=';
/// ```
pub const GATE_END_MARK: &str = "GATE-END=";
