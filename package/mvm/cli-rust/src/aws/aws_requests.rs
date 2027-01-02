#![cfg(unix)]
//! What:
//!     Shares Amazon's sign-in,
//!     signed HTTPS requests,
//!     retry and refusal wording,
//!     XML and JSON answer reading,
//!     pages,
//!     the `aws` command fallback and this computer's records between `list` and `destroy`.
//! Why:
//!     Both commands ask Amazon the same way and read the same local files,
//!     so one copy serves them and only the commands themselves differ.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/{aws-credentials,aws-request,machines-found,kept-on-this-computer}.ts
//! ```

/// Import the cached profile credentials and the environment readers.
/// What:
///     `aws_credentials` reads the AWS profile and its fresh cached Identity Center role credentials.
///     Its sibling is the `aws` command stand-in check that hands a call over.
/// Why:
///     Every direct request signs with those credentials and tests point the command at a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as credentials from './backend/aws/aws-credentials.ts';
/// ```
#[path = "aws_credentials.rs"]
pub(crate) mod aws_credentials;
/// Import the `aws` command fallback readers.
/// What:
///     `aws_fallback_reads` runs the `aws` command when the direct path cannot serve a read.
///     Its sibling is the direct request layer that decides when to fall back.
/// Why:
///     Today's program hands an unanswerable read to the CLI and prints its answer or failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runAws } from './backend/aws/runner.ts';
/// ```
#[path = "aws_fallback_reads.rs"]
pub(crate) mod aws_fallback_reads;
/// Import the refusal sentences and retry classification.
/// What:
///     `aws_http_failures` words Amazon refusals,
///     deadlines and lost answers and classifies retries.
///     Its sibling is the request layer that retries and raises them.
/// Why:
///     Every failure line keeps today's words and masking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsFailureOf } from './backend/aws/failure.ts';
/// ```
#[path = "aws_http_failures.rs"]
pub(crate) mod aws_http_failures;
/// Import the signed HTTPS request layer.
/// What:
///     `aws_http_requests` signs and sends Query and REST-JSON requests with today's retries and deadlines.
///     Its sibling is the endpoint and signer it builds on.
/// Why:
///     Both commands send reads and changes through one retry and refusal path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendAwsRequest } from './backend/aws/aws-request.ts';
/// ```
#[path = "aws_http_requests.rs"]
pub(crate) mod aws_http_requests;
/// Import the signed request loop and its request shape.
/// What:
///      sends one signed request with today's retries and uncertainty rules.
///     Its sibling is the endpoint and wrapper context beside it.
/// Why:
///     Both commands share one retry loop apart from the calls that wrap it.
///
/// In TS you'd write (pseudocode):
///
#[path = "aws_http_sending.rs"]
pub(crate) mod aws_http_sending;
/// Import the region and instance XML readers.
/// What:
///     `aws_list_reading` reads regions and instances out of Amazon's Query XML answers.
///     Its sibling is the raw XML tree reader.
/// Why:
///     Both commands need the machines of a region and their states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { instancesOf } from './backend/aws/machine-answers.ts';
/// ```
#[path = "aws_list_reading.rs"]
pub(crate) mod aws_list_reading;
/// Import the region,
/// machine and launch-template requests.
/// What:
///     `aws_list_requests` asks regions for their standing machines and carries the Query form body.
///     Its sibling is the request layer that signs each page.
/// Why:
///     Both the listing and the destroy find machines through the same filtered requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { searchAwsRegions } from './backend/aws/machines-found.ts';
/// ```
#[path = "aws_list_requests.rs"]
pub(crate) mod aws_list_requests;
/// Import the local AWS machine record reader.
/// What:
///     `aws_local_records` finds the AWS data folder and reads the machine records under it.
///     Its sibling is the provider-record store that holds a second record.
/// Why:
///     Both commands read where the AWS folder is and what a record says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { awsDataDir } from './backend/aws/kept-on-this-computer.ts';
/// ```
#[path = "aws_local_records.rs"]
pub(crate) mod aws_local_records;
/// Import the Amazon SigV4 signer.
/// What:
///     `aws_signature` signs one request body with HMAC-SHA256.
///     Its sibling is the HTTP request that sends the signed headers.
/// Why:
///     The signed requests and their unit tests stand apart from transport.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AwsV4Signer } from 'aws4fetch';
/// ```
#[path = "aws_signature.rs"]
pub(crate) mod aws_signature;
/// Import the Amazon identifier masking.
/// What:
///     `aws_text_masking` masks account numbers,
///     ARNs,
///     access keys and sign-in hosts.
///     Its sibling is the failure sentences that call it.
/// Why:
///     No identifier reaches a failure line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskAwsText } from './backend/aws/masking.ts';
/// ```
#[path = "aws_text_masking.rs"]
pub(crate) mod aws_text_masking;
/// Import the bounded XML tree and refusal reader.
/// What:
///     `aws_xml_reading` parses Query XML with a depth bound and reads refusal words.
///     Its sibling is the model-shaped instance reader above it.
/// Why:
///     Every Query answer is read through the same entity and refusal rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseXmlRoot } from './backend/aws/aws-answer-text.ts';
/// ```
#[path = "aws_xml_reading.rs"]
pub(crate) mod aws_xml_reading;
