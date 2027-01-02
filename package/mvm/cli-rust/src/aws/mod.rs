//! What:
//!     Answers the Amazon commands and talks to Amazon EC2 over HTTPS.
//! Why:
//!     One folder holds every Amazon file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `aws_credentials.rs`:
//!   Reads the profile's cached Identity Center role credentials from the AWS CLI's store
//! - `aws_destroy_text.rs`:
//!   Words the AWS destroy lines,
//!   refusals and failure sentences today's program prints.
//! - `aws_http_request_shape.rs`:
//!   Holds one Amazon request's method,
//!   service,
//!   protocol and body shape.
//!   The request context and the...
//! - `aws_local_records.rs`:
//!   Reads this computer's local AWS machine records,
//!   checking every plain record before Amazon is asked.
//! - `aws_requests.rs`:
//!   aws requests
//! - `aws_signature.rs`:
//!   Signs one Amazon request with AWS Signature Version 4,
//!   with the headers and canonical request aws...
//! - `aws_text_masking.rs`:
//!   Masks Amazon identifiers,
//!   account numbers,
//!   ARNs,
//!   access key ids,
//!   sign-in hosts and tokens in text...
//! - `aws_xml_reading.rs`:
//!   Parses Amazon Query XML answers into a bounded tree of elements,
//!   decodes only the five XML entiti...
//! - `aws_destroy_records.rs`:
//!   Reads and removes what this computer keeps of one AWS machine:
//!   its AWS machine record,
//! - `aws_http_failures.rs`:
//!   Words Amazon refusal and no-answer failures in today's sentences,
//!   masks identifiers,
//! - `aws_list_reading.rs`:
//!   Reads Amazon's region and instance XML answers into the fields the listing prints.
//! - `aws_fallback_reads.rs`:
//!   Runs the aws command for one Amazon read when today's direct HTTPS path
//! - `aws_http_requests.rs`:
//!   Sends signed Amazon EC2 Query requests over HTTPS with today's deadline,
//! - `aws_http_sending.rs`:
//!   Sends one signed Amazon request with today's retries,
//!   deadline,
//!   refusal reading and uncertainty r...
//! - `aws_list_requests.rs`:
//!   Reads the enabled regions and every region's standing machines from Amazon,
//! - `aws_destroy_machine_reads.rs`:
//!   Reads the machines destroy owns,
//!   sends the terminate change,
//!   waits until Amazon says each machine...
//! - `aws_list_answer.rs`:
//!   Answers mvm --backend aws list and its ls alias from Amazon EC2's signed HTTPS reads,
//! - `aws_destroy_schedules.rs`:
//!   Lists and deletes this machine's schedules,
//!   and extracts the machine name a schedule name was mad...
//! - `aws_destroy_templates.rs`:
//!   Lists and deletes the launch templates a stopped create of this machine left,
//! - `aws_destroy_answer.rs`:
//!   aws destroy answer
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aws/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// aws destroy answer
pub(crate) mod aws_destroy_answer;
/// Holds one Amazon request's method,
/// service,
/// protocol and body shape.
/// The request context and the...
pub(crate) mod aws_http_request_shape;
/// Answers mvm --backend aws list and its ls alias from Amazon EC2's signed HTTPS reads,
pub(crate) mod aws_list_answer;
/// aws requests
pub(crate) mod aws_requests;
/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two Amazon commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
