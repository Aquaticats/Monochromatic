//! What:
//!  The one error the rented gate option reader throws for a refused command line.
//! Why:
//!  Every refusal names the offending word and what to type instead,
//!  and the error keeps its stable JavaScript class name in fixtures and logs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class RentedMachineError extends Error { override name = 'RentedMachineError'; }
//! ```

crate::message_only_error!(
    /// What:
    ///  The one error the rented gate option reader throws for a refused command line,
    ///  under the stable class name `RentedMachineError`.
    /// Why:
    ///  Every refusal names the offending word and what to type instead,
    ///  and the error keeps its stable JavaScript class name in fixtures and logs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// export class RentedMachineError extends Error { override name = 'RentedMachineError'; }
    /// ```
    RentedMachineError,
    "RentedMachineError"
);
