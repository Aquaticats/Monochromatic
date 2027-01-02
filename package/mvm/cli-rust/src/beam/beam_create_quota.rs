//! What:
//!     Builds the words and processor counts a Beam create prints while it waits for room
//!     under the account processor quota.
//! Why:
//!     The waiting line,
//!     its repeated form,
//!     the accepted line and the quota refusal sentence match today's TypeScript program word for word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/quota-wait.ts, quota-wait-report.ts and create-failure.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims the retry interval variable with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number((process.env.MVM_BEAM_QUOTA_RETRY_MS ?? '').trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The quota retry delay comes from the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared create text helpers.
/// What:
///     `js_number` formats a count,
///     `listing_machines` reads a listing answer or its failure,
///     `machine_is_running`,
/// `machine_vcpus` and `unprefixed_name` read one row,
///     and `now_ms` reads the current moment.
///     Their sibling is the quota wording this module builds.
/// Why:
///     Both files share one listing reader and one number format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { callerPrefixOf } from './backend/beam/create-failure.ts';
/// ```
use crate::beam::beam_create_text::{
    js_number,
    now_ms,
};

/// Concurrent vCPUs Beam's account plan allows at once,
/// copied from `BEAM_ACCOUNT_VCPU_QUOTA` in `package/mvm/cli/src/backend/beam/quota-wait.ts:53`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_ACCOUNT_VCPU_QUOTA = 30;
/// ```
const BEAM_ACCOUNT_VCPU_QUOTA: f64 = 30.0;

/// Delay between two quota tries in milliseconds when no variable overrides it,
/// copied from `QUOTA_RETRY_INTERVAL_MS` in `package/mvm/cli/src/backend/beam/quota-wait.ts:75`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTA_RETRY_INTERVAL_MS = 20_000;
/// ```
const QUOTA_RETRY_INTERVAL_MS: u64 = 20_000;

/// Environment variable overriding the quota retry delay,
/// copied from `QUOTA_RETRY_INTERVAL_ENV` in `package/mvm/cli/src/backend/beam/quota-wait.ts:85`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTA_RETRY_INTERVAL_ENV = 'MVM_BEAM_QUOTA_RETRY_MS';
/// ```
const QUOTA_RETRY_INTERVAL_ENV: &str = "MVM_BEAM_QUOTA_RETRY_MS";

/// Milliseconds between two progress lines of a quota wait,
/// copied from `QUOTA_WAIT_REPORT_INTERVAL_MS` in `package/mvm/cli/src/backend/quota-wait-report.ts:37`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTA_WAIT_REPORT_INTERVAL_MS = 180_000;
/// ```
const QUOTA_WAIT_REPORT_INTERVAL_MS: i64 = 180_000;

/// Milliseconds in one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// What one quota wait has done so far.
/// What:
///     `QuotaWaitState` holds when the wait began,
///     when its deadline passes,
///     whether it printed its first line,
///     how many tries it made,
///     and the last line it printed.
///     Its sibling is today's `QuotaWaitReportState`.
/// Why:
///     The accepted line checks `told` and a repeated line prints only when it is due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuotaWaitReportState = { startedAt?: number; deadlineAt?: number; told: boolean; tries?: number; lastReportedAt?: number; lastKey?: string; lastReason?: string; lastQuota?: string };
/// ```
#[derive(Default)]
pub(crate) struct QuotaWaitState {
    /// When the wait began in milliseconds.
    pub(crate) started_at_ms: Option<i64>,
    /// When the caller's deadline passes in milliseconds.
    pub(crate) deadline_at_ms: Option<i64>,
    /// Whether the first waiting line printed.
    pub(crate) told: bool,
    /// How many refusals this wait handled,
    /// starting at one.
    pub(crate) tries: u64,
    /// When the last progress line printed.
    last_reported_at: Option<i64>,
    /// Key of the last line's place,
    /// quota and reason.
    last_key: Option<String>,
    /// Refusal words of the last line.
    last_reason: Option<String>,
    /// Quota words of the last line.
    last_quota: Option<String>,
}

/// The place,
/// quota and refusal words one wait line names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuotaWaitDescription = { lead: string; shortLead: string; quota: string; reason: string; requestVcpus: number };
/// ```
pub(crate) struct QuotaWaitDescription {
    /// Long place clause naming the full machine name and tier.
    pub(crate) lead: String,
    /// Short place clause naming the full machine name.
    pub(crate) short_lead: String,
    /// Clause naming the account processor quota and its size.
    pub(crate) quota: String,
    /// The provider's own refusal words,
    /// masked.
    pub(crate) reason: String,
    /// Virtual CPUs this create asks for.
    pub(crate) request_vcpus: f64,
}

/// One provider's known or unknown processor holding.
/// What:
///     `Known` carries the provider's name and both counts,
///     and `Unknown` the provider's name and why no count was read.
///     Their sibling is the clause builder that prints either.
/// Why:
///     One unread listing still prints a waiting line that names why it is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuotaWaitHolderPart = { known: true; provider: string; mvmVcpus: number; callerVcpus: number } | { known: false; provider: string; why: string };
/// ```
pub(crate) enum QuotaWaitHolderPart {
    /// Processor counts read from one provider's listing.
    Known {
        /// Provider name,
        /// `Beam`.
        provider: String,
        /// Processors all running mvm machines hold there.
        mvm_vcpus: f64,
        /// Processors running machines under the caller's prefix hold there.
        caller_vcpus: f64,
    },
    /// A listing that could not be read,
    /// with its reason.
    Unknown {
        /// Provider name the listing was for.
        provider: String,
        /// Why the listing could not be read.
        why: String,
    },
}

/// The processor holdings one waiting line names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type QuotaWaitHolders = { callerPrefix: string; parts: QuotaWaitHolderPart[] };
/// ```
pub(crate) struct QuotaWaitHolders {
    /// Caller's machine-name prefix.
    pub(crate) caller_prefix: String,
    /// One part per provider read.
    pub(crate) parts: Vec<QuotaWaitHolderPart>,
}

/// Build the message naming the account's processors and the running machines when quota refused.
/// What:
///     `pub(crate) fn account_quota_refusal_message` prints the refusal reason and both running counts.
///     Its sibling is today's `accountQuotaRefusalMessage`.
/// Why:
///     Both the immediate quota refusal and the deadline refusal use this sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function accountQuotaRefusalMessage({ count, name, prefix, reason, total }) { ... }
/// ```
pub(crate) fn account_quota_refusal_message(
    count: usize,
    name: &str,
    prefix: &str,
    reason: &str,
    total: usize,
) -> String {
    // What: how the caller-prefix machine count reads.
    // Why:  one machine reads singular and others plural.
    let caller_count: String = if count == 1 {
        String::from("1 machine stands")
    } else {
        format!("{count} machines stand")
    };
    // What: how the all-mvm machine count reads.
    // Why:  one machine reads singular and others plural.
    let total_count: String = if total == 1 {
        String::from("1 machine stands")
    } else {
        format!("{total} machines stand")
    };
    return format!(
        "creating {name} failed: the account's processors are all in use on Beam ({reason}). {caller_count} under the caller's prefix \"{prefix}\", and {total_count} under the mvm- prefix in all; the call works again when one of them ends."
    );
}

/// The caller's machine-name prefix:
/// up to and including the first hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callerPrefixOf(name) { const at = name.indexOf('-'); return at === -1 ? name : name.slice(0, at + 1); }
/// ```
pub(crate) fn caller_prefix_of(name: &str) -> String {
    return match name.find('-') {
        Some(at) => name[..at + 1].to_owned(),
        None => name.to_owned(),
    };
}

/// Build the line printed when Beam accepts a create after a wait for room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const accountQuotaAcceptedLine = ({ fullName, tier }) => `Beam accepted ${fullName} after waiting for room; it is made on the ${tier} tier now`;
/// ```
pub(crate) fn account_quota_accepted_line(
    full_name: &str,
    tier: &str,
) -> String {
    return format!(
        "Beam accepted {full_name} after waiting for room; it is made on the {tier} tier now"
    );
}

/// Format a wait duration as today's short text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaWaitElapsedText(ms) { const seconds = Math.max(0, Math.floor(ms / 1000)); if (seconds < 60) return `${seconds} s`; return `${Math.floor(seconds / 60)} min ${seconds % 60} s`; }
/// ```
fn quota_wait_elapsed_text(milliseconds: i64) -> String {
    let floored_seconds: i64 = milliseconds.div_euclid(MILLISECONDS_PER_SECOND);
    let seconds: i64 = floored_seconds.max(0);
    if seconds < 60 {
        return format!("{seconds} s");
    }
    let minutes: i64 = seconds / 60;
    let rest: i64 = seconds % 60;
    return format!("{minutes} min {rest} s");
}

/// Build the ways out of one quota wait that a person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaWaitWayOut({ requestVcpus }) { ... }
/// ```
fn quota_wait_way_out(request_vcpus: f64) -> String {
    let other_places: String = String::from("--backend gcloud or --backend aws");
    // What: the ways out, in the order today's sentence lists them.
    // Why:  every line names the same ways a person can type.
    let mut ways: Vec<String> = vec![
        String::from("--backend auto asks every place"),
        format!("{other_places} asks one other place"),
    ];
    if request_vcpus > 1.0 {
        ways.push(format!(
            "a smaller --vcpus than {} finds room sooner",
            js_number(request_vcpus)
        ));
    }
    ways.push(String::from(
        "--quota-wait-seconds ends the wait after that time",
    ));
    return ways.join(", ");
}

/// Say how a wait ends when a deadline was or was not given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quotaWaitEndingText = (deadlineSeconds) => deadlineSeconds === undefined ? 'the process receives SIGINT or SIGTERM' : `${deadlineSeconds} seconds pass`;
/// ```
fn quota_wait_ending_text(deadline_seconds: Option<u64>) -> String {
    return match deadline_seconds {
        Some(seconds) => format!("{seconds} seconds pass"),
        None => String::from("the process receives SIGINT or SIGTERM"),
    };
}

/// Print the processors held now,
/// provider by provider,
/// in today's clause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaWaitHoldersText(holders) { ... }
/// ```
fn quota_wait_holders_text(holders: &QuotaWaitHolders) -> String {
    // What: one clause per provider read.
    // Why:  the wait line prints each provider's holding or its unknown reason.
    let mut parts: Vec<String> = Vec::with_capacity(holders.parts.len());
    for part in holders.parts.iter() {
        match part {
            QuotaWaitHolderPart::Known {
                provider,
                mvm_vcpus,
                caller_vcpus,
            } => {
                parts.push(format!(
                    "{provider} holds {} vCPUs ({} under caller's prefix \"{}\")",
                    js_number(*mvm_vcpus),
                    js_number(*caller_vcpus),
                    holders.caller_prefix,
                ));
            }
            QuotaWaitHolderPart::Unknown {
                provider,
                why,
            } => {
                parts.push(format!("{provider} is not known: {why}"));
            }
        }
    }
    if parts.is_empty() {
        return String::from("no processor count was read");
    }
    return parts.join("; ");
}

/// Build the first line of a quota wait with its full facts and ways out.
/// What:
///     `pub(crate) fn quota_wait_first_line` prints where,
///     the quota,
///     the refusal,
///     the ask,
///     tries and elapsed time,
///     processors held and ways out.
///     Its sibling is today's `quotaWaitFirstLine`.
/// Why:
///     The first waiting line is today's full report of why the create waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaWaitFirstLine({ ... }) { ... }
/// ```
pub(crate) fn quota_wait_first_line(
    description: &QuotaWaitDescription,
    holders: &QuotaWaitHolders,
    now: i64,
    state: &QuotaWaitState,
    deadline_seconds: Option<u64>,
) -> String {
    // What: how long this wait has lasted, in today's short words.
    // Why:  the line names the elapsed time since the first refusal.
    let elapsed: String = quota_wait_elapsed_text(now - state.started_at_ms.unwrap_or(now));
    // What: the processors this create asks for, as a clause or empty text.
    // Why:  the line names the ask when it is positive.
    let asks: String = if description.request_vcpus > 0.0 {
        format!(
            " this create asks for {} vCPUs;",
            js_number(description.request_vcpus)
        )
    } else {
        String::new()
    };
    // What: how this wait's tries read, singular or plural.
    // Why:  the line names the count in words.
    let tries_word: &str = if state.tries == 1 { "try" } else { "tries" };
    return format!(
        "waiting for room {}: {} ({});{asks} {} {tries_word} in {elapsed}; processors held now: {}; ways out: {}; retrying until Beam accepts it or {}",
        description.lead,
        description.quota,
        description.reason,
        state.tries,
        quota_wait_holders_text(holders),
        quota_wait_way_out(description.request_vcpus),
        quota_wait_ending_text(deadline_seconds),
    );
}

/// Build one repeated line of a quota wait.
/// What:
///     `pub(crate) fn quota_wait_repeated_line` prints the short line with what changed since the first.
///     Its sibling is today's `quotaWaitRepeatedLine`.
/// Why:
///     A long wait prints one short line at each report interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaWaitRepeatedLine({ description, holders, now, state }) { ... }
/// ```
pub(crate) fn quota_wait_repeated_line(
    description: &QuotaWaitDescription,
    holders: &QuotaWaitHolders,
    now: i64,
    state: &QuotaWaitState,
) -> String {
    let elapsed: String = quota_wait_elapsed_text(now - state.started_at_ms.unwrap_or(now));
    let tries_word: &str = if state.tries == 1 { "try" } else { "tries" };
    let changed_reason: String = match state.last_reason.as_deref() {
        Some(last) if last != description.reason.as_str() => {
            format!("; refusal now: ({})", description.reason)
        }
        _ => String::new(),
    };
    let changed_quota: String = match state.last_quota.as_deref() {
        Some(last) if last != description.quota.as_str() => {
            format!("; quota now: {}", description.quota)
        }
        _ => String::new(),
    };
    return format!(
        "still waiting for room {}: {} {tries_word} in {elapsed}; processors held now: {}{changed_reason}{changed_quota}; ways out: see the first line",
        description.short_lead,
        state.tries,
        quota_wait_holders_text(holders),
    );
}

/// Tell whether a repeated wait line is due at one moment.
/// What:
///     `pub(crate) fn quota_wait_report_due` answers true for the first line,
///     a changed key,
/// or an interval since the last line.
///     Its sibling is today's `quotaWaitReportDue`.
/// Why:
///     A repeated line prints only when the report interval passed or its facts changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotaWaitReportDue({ key, now, state }) { if (!state.told || state.lastReportedAt === undefined) return true; if (state.lastKey !== key) return true; return now - state.lastReportedAt >= 180_000; }
/// ```
pub(crate) fn quota_wait_report_due(
    key: &str,
    now: i64,
    state: &QuotaWaitState,
) -> bool {
    if !state.told || state.last_reported_at.is_none() {
        return true;
    }
    if state.last_key.as_deref() != Some(key) {
        return true;
    }
    return now - state.last_reported_at.unwrap_or(now) >= QUOTA_WAIT_REPORT_INTERVAL_MS;
}

/// Read the delay between two quota tries from its environment variable.
/// What:
///     `pub(crate) fn quota_retry_interval_ms` reads `MVM_BEAM_QUOTA_RETRY_MS`,
///     truncates it toward zero and answers it when finite and positive,
///     else today's 20 seconds.
///     Its sibling is today's `beamQuotaRetryIntervalMs`.
/// Why:
///     A test shortens the wait and an unusable value keeps today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamQuotaRetryIntervalMs() { ... }
/// ```
pub(crate) fn quota_retry_interval_ms(who: &WhoAsked) -> u64 {
    // What: the variable's text value in the caller's environment, empty when unset.
    // Why:  an empty value parses to zero and keeps today's default.
    let raw: String = who
        .environment_text(QUOTA_RETRY_INTERVAL_ENV)
        .unwrap_or_default()
        .to_owned();
    let trimmed: &str = trim_javascript(raw.as_str());
    // What: the parsed number, or NaN when the text is not one.
    // Why:  only a finite positive number overrides today's default.
    let parsed: f64 = if trimmed.is_empty() {
        0.0
    } else {
        trimmed.parse::<f64>().unwrap_or(f64::NAN)
    };
    let truncated: f64 = parsed.trunc();
    if truncated.is_finite() && truncated > 0.0 {
        return truncated as u64;
    }
    return QUOTA_RETRY_INTERVAL_MS;
}

/// Tell whether this wait has printed its first line.
/// What:
///     `pub(crate) fn quota_wait_has_reported` answers whether a line was printed before.
///     Its sibling `record_quota_line` records one.
/// Why:
///     The report prints the full first line once and short lines afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = state.lastReportedAt === undefined;
/// ```
pub(crate) fn quota_wait_has_reported(state: &QuotaWaitState) -> bool {
    return state.last_reported_at.is_some();
}

/// Update the quota wait state after one progress line printed.
/// What:
///     `pub(crate) fn record_quota_line` stores when and what the line printed.
///     Its sibling is today's `reportQuotaWait` state updates.
/// Why:
///     The next due check compares against this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.lastReportedAt = now; state.lastKey = key; state.lastReason = description.reason; state.lastQuota = description.quota;
/// ```
pub(crate) fn record_quota_line(
    state: &mut QuotaWaitState,
    description: &QuotaWaitDescription,
    now: i64,
) {
    state.last_reported_at = Some(now);
    state.last_key = Some(quota_wait_key(description));
    state.last_reason = Some(description.reason.clone());
    state.last_quota = Some(description.quota.clone());
}

/// Key of one wait description as today's report keys it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const key = `${description.lead}\u0000${description.quota}\u0000${description.reason}`;
/// ```
pub(crate) fn quota_wait_key(description: &QuotaWaitDescription) -> String {
    return format!(
        "{}\u{0}{}\u{0}{}",
        description.lead, description.quota, description.reason
    );
}

/// Build the description of one wait for room on a tier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const description = { chosenBackend: 'beam', lead: `on Beam for ${fullName} on the ${tier} tier`, quota: `Beam's account processor quota is full: the account holds ${BEAM_ACCOUNT_VCPU_QUOTA} vCPUs`, reason, requestVcpus, shortLead: `on Beam for ${fullName}` };
/// ```
pub(crate) fn quota_wait_description(
    full_name: &str,
    tier: &str,
    reason: &str,
    request_vcpus: f64,
) -> QuotaWaitDescription {
    return QuotaWaitDescription {
        lead: format!("on Beam for {full_name} on the {tier} tier"),
        short_lead: format!("on Beam for {full_name}"),
        quota: format!(
            "Beam's account processor quota is full: the account holds {} vCPUs",
            js_number(BEAM_ACCOUNT_VCPU_QUOTA)
        ),
        reason: reason.to_owned(),
        request_vcpus,
    };
}

/// Read the current moment for one wait decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
pub(crate) fn wait_now_ms() -> i64 {
    return now_ms();
}
