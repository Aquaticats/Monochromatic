//! What:
//!     Builds today's sentence for a missing,
//!     retired or unknown backend word,
//!     which clap cannot know.
//! Why:
//!     Today's `package/mvm/cli/src/backend/registry.ts` names every backend in that refusal,
//!     and a wrong call with no backend is refused before Node starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { resolveBackendKind } from './backend/registry.ts';
//! ```

/// Every backend name today's registry accepts,
/// in the order the refusals list them.
/// What:
///     The list matches `BACKEND_KIND_LIST` in `package/mvm/cli/src/backend/registry.ts:203`,
///     which sorts the keys of `BACKENDS`.
///     Its sibling is the map of backends the work runs on.
/// Why:
///     A missing or unknown backend refusal names every backend in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKEND_KINDS = ['auto', 'aws', ...];
/// ```
const BACKEND_KINDS: &[&str] = &[
    "auto",
    "aws",
    "beam",
    "beam-container",
    "gcloud",
    "gcloud-run",
    "hetzner",
    "hyper-v",
    "libvirt",
    "ovh",
    "podman",
    "utm",
    "windows-sandbox",
];

/// The backend list as one comma-separated sentence fragment,
/// copied from `BACKEND_KIND_LIST` in `package/mvm/cli/src/backend/registry.ts:203`.
/// What:
///     This text is joined with `, ` in the same alphabetical order as the registry's list.
///     Its sibling is the array above,
/// which the unknown-backend check searches.
/// Why:
///     The refusal sentence prints this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BACKEND_KIND_LIST = BACKEND_KINDS.join(', ');
/// ```
const BACKEND_KIND_LIST: &str = "auto, aws, beam, beam-container, gcloud, gcloud-run, hetzner, hyper-v, libvirt, ovh, podman, utm, windows-sandbox";

/// The retired backend word today's registry refuses with its own sentence.
/// What:
///     `local-beam-gcloud` was renamed to `auto` (`package/mvm/cli/src/backend/registry.ts:66`).
///     Its sibling is every current backend name.
/// Why:
///     Today's refusal for this word differs from the unknown-backend refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETIRED_BACKEND = 'local-beam-gcloud';
/// ```
const RETIRED_BACKEND: &str = "local-beam-gcloud";

/// Build today's backend refusal for the backend word this call resolved.
/// What:
///     `fn backend_refusal(backend_value: &str) -> Option<String>` answers the missing,
///     retired or unknown backend sentence,
///     or nothing when a backend is named and known.
///     Its sibling is `resolveBackendKind` in the TypeScript program,
/// which also picks the backend.
/// Why:
///     A call with no backend named or an unknown one is refused from its words alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function backendRefusal(backendValue: string): string | undefined { ... }
/// ```
pub(crate) fn backend_refusal(backend_value: &str) -> Option<String> {
    // What: the candidate comes from the flag when it is non-empty, otherwise from MVM_BACKEND.
    // Why:  today's resolver treats an empty flag value as absent and reads the variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidate = backendValue === '' ? process.env.MVM_BACKEND : backendValue;
    // ```
    let candidate: String = if backend_value.is_empty() {
        match std::env::var_os("MVM_BACKEND") {
            // What: `value.to_str()?` borrows the variable as text,
            // or returns `None` for the whole function when it is not UTF-8.
            // Why:  a non-UTF-8 backend word names no known backend, so the call is handed over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = value.toString('utf8'); if (!text) return undefined;
            // ```
            Some(value) => value.to_str()?.to_owned(),
            None => String::new(),
        }
    } else {
        backend_value.to_owned()
    };
    if candidate.is_empty() {
        // What: `Some(format!(...))` is the missing-backend refusal naming every backend.
        // Why:  the caller prints it as `mvm: ...` and exits one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `no backend named: mvm drives ${BACKEND_KIND_LIST}, and MVM_BACKEND or --backend must name one of those`;
        // ```
        return Some(format!(
            "no backend named: mvm drives {BACKEND_KIND_LIST}, and MVM_BACKEND or --backend must name one of those"
        ));
    }
    if candidate == RETIRED_BACKEND {
        // What: the retired-backend refusal names its new name `auto` and every way to use it.
        // Why:  today's resolver sends a retired word to its replacement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the backend "${RETIRED_BACKEND}" is now named "auto": use --backend auto, MVM_BACKEND=auto, or "auto" as the MCP backend argument`;
        // ```
        return Some(format!(
            "the backend \"{RETIRED_BACKEND}\" is now named \"auto\": use --backend auto, MVM_BACKEND=auto, or \"auto\" as the MCP backend argument"
        ));
    }
    if !BACKEND_KINDS.contains(&candidate.as_str()) {
        // What: the unknown-backend refusal names the candidate and every available backend.
        // Why:  a typo is reported from the words alone before any backend is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `unknown backend "${candidate}". Available backends: ${BACKEND_KIND_LIST}`;
        // ```
        return Some(format!(
            "unknown backend \"{candidate}\". Available backends: {BACKEND_KIND_LIST}"
        ));
    }
    // What: `None` says a known backend was named, so the call may be handed over.
    // Why:  the caller starts Node only when this check has nothing to refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
