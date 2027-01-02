//! What:
//!     Reads the machines destroy owns,
//!     sends the terminate change,
//!     waits until Amazon says each machine terminated,
//!     and warns when a read falls back to the `aws` command.
//! Why:
//!     The wait and terminate keep today's retry,
//!     deadline and fallback rules apart from schedule and template cleanup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/machines-found.ts terminateAwsMachines
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     Retry pauses,
/// deadlines and fallback warnings come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;
/// Import the sleep call between two attempts or looks.
use std::thread;
/// Import the clock span type for those pauses.
use std::time::Duration;

/// Import the destroy sentences and logger line.
use crate::aws::aws_destroy_answer::aws_destroy_text::say_warn;
/// Import the `aws` command fallback reader.
use crate::aws::aws_requests::aws_fallback_reads::read_instances_fallback;
/// Import the wait deadline reader.
use crate::aws::aws_requests::aws_http_failures::configured_wait_deadline_ms;
/// Import the request context.
use crate::aws::aws_requests::aws_http_requests::AwsHttpContext;
/// Import the merged instance answer and its reader.
use crate::aws::aws_requests::aws_list_reading::{
    AwsInstance,
    InstancesListing,
    instances_of_listing,
};
/// Import the direct instance read and the Query form builder.
use crate::aws::aws_requests::aws_list_requests::{
    query_body,
    read_instances_direct,
};
/// Import the Amazon identifier masking.
use crate::aws::aws_requests::aws_text_masking::mask_aws_text;
/// Import the XML root reader.
use crate::aws::aws_requests::aws_xml_reading::parse_xml_root;
/// Import the system clock.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Attempts one change's unreadable accepted answer gets before it fails.
pub(crate) const MAX_ATTEMPTS: u32 = 10;

/// Wait when `MVM_AWS_RETRY_MS` names none,
/// in milliseconds.
const DEFAULT_RETRY_MS: u64 = 10_000;

/// The pause between two looks of the termination wait,
/// from the environment or today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsRetryMs() { const text = (process.env.MVM_AWS_RETRY_MS ?? '').trim(); if (text === '') return 10_000; const value = Number(text); if (!Number.isInteger(value) || value < 0) throw new Error(`MVM_AWS_RETRY_MS holds no whole number of milliseconds: "${text}"`); return value; }
/// ```
fn aws_retry_ms(who: &WhoAsked) -> Result<u64, String> {
    let raw: &str = who.environment_text("MVM_AWS_RETRY_MS").unwrap_or_default();
    let text: &str = raw.trim();
    if text.is_empty() {
        return Ok(DEFAULT_RETRY_MS);
    }
    let parsed: f64 = match text.parse::<f64>() {
        Ok(found) => found,
        Err(_) => {
            return Err(format!(
                "MVM_AWS_RETRY_MS holds no whole number of milliseconds: \"{text}\""
            ));
        }
    };
    if !parsed.is_finite() || parsed < 0.0 || parsed.fract() != 0.0 {
        return Err(format!(
            "MVM_AWS_RETRY_MS holds no whole number of milliseconds: \"{text}\""
        ));
    }
    return Ok(parsed as u64);
}

/// Warn that one read falls back to the `aws` command,
/// as today's `readAws` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// l.warn(`the Amazon read ${what} cannot go over HTTPS (${maskAwsText(reason)}), so aws runs it`);
/// ```
pub(crate) fn warn_fallback(
    who: &WhoAsked,
    what: &str,
    reason: &str,
) {
    // What: the masked failure text the warning quotes.
    // Why:  the reason may hold identifiers.
    let masked: String = mask_aws_text(reason);
    say_warn(
        who,
        format!("the Amazon read {what} cannot go over HTTPS ({masked}), so aws runs it"),
    );
}

/// Read machines directly or through the `aws` command when today's program falls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readInstances(profile, region, filters) { return instancesOf(await readAws({ args: ['ec2','describe-instances','--filters', ...], region })); }
/// ```
pub(crate) fn read_instances_query(
    who: &WhoAsked,
    context: &AwsHttpContext,
    profile: &str,
    region: &str,
    filters: &[(String, Vec<String>)],
) -> Result<Vec<AwsInstance>, String> {
    // What: the call as messages name it.
    // Why:  both the direct and fallback failures name this call.
    let what: String = format!("ec2 describe-instances in {region}");
    return match read_instances_direct(context, region, filters) {
        Ok(listing) => instances_of_listing(listing),
        Err(failure) => {
            if !failure.fallback {
                return Err(failure.message);
            }
            warn_fallback(who, what.as_str(), failure.message.as_str());
            // What: the fallback answer through the `aws` command,
            // or its failure sentence.
            // Why:  today's read joins it the same way after the fallback.
            let listing: InstancesListing = read_instances_fallback(who, profile, region, filters)?;
            instances_of_listing(listing)
        }
    };
}

/// Send one EC2 Query change and retry only an unreadable accepted answer,
/// as today's `ec2Change` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ec2Change({ action, operation, params, region, what }) { const body = queryBody({ action, params }); for (let attempt = 1; attempt <= 10; attempt += 1) { const answer = await sendAwsRequest({ body, operation, protocol: 'query', read: false, region, retryWrite: true, service: 'ec2', what }); try { return parseEc2Answer({ operation, text: answer.text, what }); } catch { if (attempt < 10) { await wait(awsRetryPauseMs(attempt)); continue; } throw new AwsUncertainError(`aws ${what} accepted the request and answered something mvm cannot read`); } } }
/// ```
pub(crate) fn ec2_change(
    context: &AwsHttpContext,
    region: &str,
    action: &str,
    operation: &str,
    params: &[(String, String)],
    what: &str,
) -> Result<(), String> {
    // What: the form body sent unchanged on every attempt.
    // Why:  TerminateInstances and DeleteLaunchTemplate repeat the same ids alone.
    let body: String = query_body(action, params);
    // What: the root element an accepted answer must carry.
    // Why:  today's model reader refuses any other root as not XML.
    let expected_root: String = format!("{operation}Response");
    let mut attempt: u32 = 1;
    loop {
        let text: String = match context.send_query_write(region, operation, body.as_str(), what) {
            Ok(found) => found,
            Err(failure) => return Err(failure.message),
        };
        // What: whether the accepted body is well-formed XML of the expected operation.
        // Why:  a cut-off or wrong answer is retried as today's parser error is.
        let parsed = parse_xml_root(text.as_str(), what);
        let accepted: bool = match parsed {
            Ok(root) => root.tag == expected_root,
            Err(_) => false,
        };
        if accepted {
            return Ok(());
        }
        if attempt < MAX_ATTEMPTS {
            thread::sleep(Duration::from_millis(context.pause_ms(attempt)));
            attempt += 1;
            continue;
        }
        return Err(format!(
            "aws {what} accepted the request and answered something mvm cannot read"
        ));
    }
}

/// Terminate one region's machines and wait until Amazon says each is terminated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function terminateAwsMachines({ ids, region }) { await writeAws({ args: ['ec2','terminate-instances','--instance-ids', ...ids], region }); const deadline = Date.now() + awsCallDeadlineMs(); for (;;) { const machines = instancesOf({ answer: await readAws({ args: ['ec2','describe-instances','--filters', `Name=instance-id,Values=${ids.join(',')}`], region }), region }); const standing = machines.find((m) => m.state !== 'terminated'); if (standing === undefined) return; if (Date.now() >= deadline) throw new AwsCallError(`aws ec2 wait instance-terminated in ${region} did not see ${standing.id} terminated (it is ${standing.state}) before its deadline`); await wait(awsRetryMs()); } }
/// ```
pub(crate) fn terminate_region(
    who: &WhoAsked,
    context: &AwsHttpContext,
    profile: &str,
    region: &str,
    ids: &[String],
) -> Result<(), String> {
    // What: the numbered InstanceId parameters of the terminate request.
    // Why:  Amazon's Query form takes one parameter per machine id.
    let mut params: Vec<(String, String)> = Vec::with_capacity(ids.len());
    for (index, id) in ids.iter().enumerate() {
        params.push((format!("InstanceId.{}", index + 1), id.clone()));
    }
    // What: the terminate change's call word.
    // Why:  refusals and deadlines name it.
    let what: String = format!("ec2 terminate-instances in {region}");
    ec2_change(
        context,
        region,
        "TerminateInstances",
        "TerminateInstances",
        params.as_slice(),
        what.as_str(),
    )?;
    // What: milliseconds one wait may take.
    // Why:  today's wait gives up after `awsWaitDeadlineMs` from now.
    let deadline_ms: u64 = configured_wait_deadline_ms(who);
    let deadline_at: i64 =
        system_clock_ms().saturating_add(i64::try_from(deadline_ms).unwrap_or(i64::MAX));
    loop {
        // What: the filter that asks Amazon for these machines by id.
        // Why:  the wait reads the state of every id at once.
        let filters: Vec<(String, Vec<String>)> =
            vec![(String::from("instance-id"), vec![ids.join(",")])];
        let machines: Vec<AwsInstance> =
            read_instances_query(who, context, profile, region, filters.as_slice())?;
        // What: the first machine not yet reported terminated,
        // or none once every id is gone.
        // Why:  today's wait ends only when every machine is terminated.
        let standing: Option<&AwsInstance> = machines
            .iter()
            .find(|machine| return machine.state != "terminated");
        let Some(remaining) = standing else {
            return Ok(());
        };
        // What: the pause before the next look,
        // or today's refusal when the variable is malformed.
        // Why:  the loop waits as `awsRetryMs` says.
        let pause_ms: u64 = aws_retry_ms(who)?;
        // What: the pause in the clock's own signed width.
        // Why:  the deadline comparison adds it to the current moment.
        let pause_i64: i64 = i64::try_from(pause_ms).unwrap_or(i64::MAX);
        if system_clock_ms().saturating_add(pause_i64) >= deadline_at {
            return Err(format!(
                "aws ec2 wait instance-terminated in {region} did not see {} terminated (it is {}) before its deadline",
                remaining.id, remaining.state
            ));
        }
        thread::sleep(Duration::from_millis(pause_ms));
    }
}
