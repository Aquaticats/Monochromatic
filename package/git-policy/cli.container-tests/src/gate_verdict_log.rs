//! Reading a gate's log file,
//! where an absent file is empty text and an unreadable one is a refusal.

/// Import the refusal type this reader returns.
///
/// What:
///     `NativeGateError` is the gate command's refusal error.
/// Why:
///     a log that is there and cannot be read is a refusal naming the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// Read one gate log,
/// answering with empty text while the unit has not written it yet.
///
/// What:
///     reads the file's bytes,
///     decodes invalid UTF-8 the way Node's `readFile` does with replacement characters,
///     returns empty text when the file does not exist,
///     and refuses every other read failure naming the path.
/// Why:
///     a gate that has not started writing yet has no log,
///     which is not a failure;
///     anything else would otherwise wait out a verdict it could not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readGateLog(logPath) {
///   try { return await readFile(logPath, 'utf8'); }
///   catch (error) {
///     if (error.code === 'ENOENT') return '';
///     throw new NativeGateError(`the gate log ${logPath} is there and could not be read, so no verdict can be told from it: ${String(error)}`);
///   }
/// }
/// ```
pub fn read_gate_log(log_path: &str) -> Result<String, NativeGateError> {
    match std::fs::read(log_path) {
        Ok(bytes) => {
            return Ok(String::from_utf8_lossy(&bytes).into_owned());
        }
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(String::new());
            }
            return Err(NativeGateError::new(format!(
                "the gate log {} is there and could not be read, so no verdict can be told from it: {}",
                log_path, error
            )));
        }
    }
}
