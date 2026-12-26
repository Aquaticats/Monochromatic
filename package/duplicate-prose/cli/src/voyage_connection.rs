//! What:
//!     Reads the Voyage key and endpoint override for one command.
//! Why:
//!     Both embed and score share the same key variable,
//!     the same start instructions and the same endpoint-override rules,
//!     so one module owns those messages and checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // voyageConnection.ts
//! export function readApiKey(command: string): string
//! export function readEndpoint(command: string, envName: string, defaultUrl: string): string
//! ```

/// Import the environment lookup for the key and the endpoint override.
/// What:
///     `std::env::var` reads one named environment variable into an owned `String`;
///     its sibling `var_os` keeps non-UTF-8 values.
/// Why:
///     The key arrives as `DUPLICATE_PROSE_VOYAGE_API_KEY` and tests override the endpoint through another variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.NAME.
/// ```
use std::env;

/// Import the key variable name and the error type of the environment lookup.
/// What:
///     `VOYAGE_API_KEY_ENV` names the variable both commands read;
///     `env::VarError::NotPresent` means an optional override is unset.
/// Why:
///     Both commands name the same key variable in their missing-key message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VOYAGE_API_KEY_ENV } from './voyage_api.ts';
/// ```
use crate::voyage_api::VOYAGE_API_KEY_ENV;

/// What:
///     Reads the Voyage API key or reports both ways to start the tool.
/// Why:
///     The key is the one credential both commands need,
///     and new and older terminals provide it differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readApiKey(command: string): string {
///   const key = process.env[VOYAGE_API_KEY_ENV];
///   if (key === undefined) throw new Error(`start the tool with duplicate-prose ${command} ...`);
///   return key;
/// }
/// ```
pub(crate) fn read_api_key(command: &'static str) -> Result<String, String> {
    // `env::var` reads the stand-in key the owner's `secret run` provides; its form is never checked.
    return env::var(VOYAGE_API_KEY_ENV).map_err(|error| {
        return format!(
            "{VOYAGE_API_KEY_ENV}: cannot read the Voyage API key: {error}; start the tool with `duplicate-prose {command}` in a new terminal or `secret run -- duplicate-prose {command}` in an older terminal or from an agent, then run it again"
        );
    });
}

/// What:
///     Reads one command's endpoint,
///     using the override when it is set and the shipped default otherwise.
/// Why:
///     Tests point each command at a loopback server through its override,
///     while real runs reach the public Voyage address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEndpoint(command: string, envName: string, defaultUrl: string): string {
///   const value = process.env[envName];
///   if (value === undefined) return defaultUrl;
///   return value;
/// }
/// ```
pub(crate) fn read_endpoint(
    command: &'static str,
    env_name: &'static str,
    default_url: &'static str,
) -> Result<String, String> {
    // `env::var` reads the optional override into an owned URL.
    return match env::var(env_name) {
        Ok(value) => Ok(value),
        // `VarError::NotPresent` means the override is unset, so the real Voyage address is used.
        Err(env::VarError::NotPresent) => Ok(default_url.to_string()),
        Err(env::VarError::NotUnicode(_)) => {
            Err(format!(
                "{env_name}: the endpoint is not UTF-8 text; remove it or set it to a UTF-8 URL, then run duplicate-prose {command} again"
            ))
        }
    };
}
