//! What:
//!     Answers the Google Cloud commands and talks to Compute Engine over HTTPS and SSH.
//! Why:
//!     One folder holds every Google Cloud file and no other folder uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `gcloud_answer.rs`:
//!   Holds one Google Cloud command answer's status,
//!   streams and deadline fields.
//! - `gcloud_list_reading.rs`:
//!   Reads Google Cloud instance and machine-type records into the fields the listing prints.
//! - `gcloud_sizes_settings.rs`:
//!   Holds the fixed numbers,
//!   environment variable names and value types the Google Cloud sizes listin...
//! - `gcloud_configuration.rs`:
//!   Reads the project,
//!   account and auth setting from gcloud's configuration files and environment.
//! - `gcloud_shared_sign_ins.rs`:
//!   Keeps each sign-in's token shared across listings.
//! - `gcloud_destroy_text.rs`:
//!   Builds the sentences a Google Cloud destroy prints when its delete fails or the listing never con...
//! - `gcloud_kept_types_choice.rs`:
//!   Chooses the machine types a listing prints from the kept file when it covers every wanted type.
//! - `gcloud_sizes_prices.rs`:
//!   Prices Google Cloud machine types and cards from the dated price list,
//!   and filters the types a jo...
//! - `kept_socket.rs`:
//!   Names a Google Cloud kept connection's socket as today's program does,
//!   from the project,
//! - `gcloud_exec_ssh.rs`:
//!   Asks whether a Google Cloud kept connection answers,
//!   and carries one command over it with OpenSSH...
//! - `gcloud_exec_answer.rs`:
//!   Answers mvm --backend gcloud exec <name> -- <command…> over a kept SSH connection that already st...
//! - `kept_zones_file.rs`:
//!   Reads the kept Google Cloud zone list and selects zones from it.
//!   A fresh kept zone list answers a...
//! - `gcloud_http_agent.rs`:
//!   Builds the one HTTP agent this process keeps and hands each listing a clone of it,
//! - `gcloud_https_token.rs`:
//!   Holds one HTTPS read context,
//!   obtains its bearer token from gcloud's database or command,
//! - `gcloud_sizes_candidates.rs`:
//!   Builds one priced candidate per machine type and orders candidates cheapest first.
//! - `gcloud_sizes_folders.rs`:
//!   Finds the folders,
//!   project id and zones the Google Cloud sizes listing reads from.
//! - `gcloud_sizes_row.rs`:
//!   Prints one Google Cloud sizes row in today's words.
//!   Every listing line,
//! - `gcloud_zone_selection.rs`:
//!   Reads Google Cloud zone records and selects the ordered zones from entries.
//! - `gcloud_https_refusal.rs`:
//!   Turns a Compute Engine refusal into the answer gcloud would have given.
//! - `gcloud_sizes_answer.rs`:
//!   Answers mvm --backend gcloud sizes from the zone list,
//!   machine types and price list the program k...
//! - `gcloud_https_client.rs`:
//!   Sends one authenticated Compute Engine HTTPS request and renews the token once on 401.
//! - `gcloud_https_pages.rs`:
//!   Reads every page of one Compute Engine list,
//!   parses Google Cloud JSON answers,
//! - `gcloud_https_write_requests.rs`:
//!   Sends one Compute Engine instance delete over HTTPS,
//!   waits for its operation and asks an unanswer...
//! - `gcloud_answer_value.rs`:
//!   Reads the JSON value out of one Google Cloud command answer.
//!   Zone requests and listing requests b...
//! - `gcloud_instances_aggregated.rs`:
//!   Reads every page of one project-wide aggregated instances listing and keeps the records of the se...
//! - `gcloud_zone_requests.rs`:
//!   Reads one selected zone's pages and asks the zones side by side.
//!   The listing overlapped every zon...
//! - `gcloud_disk_reading.rs`:
//!   Reads Google Cloud disk records and lists every disk in the selected zones over HTTPS.
//! - `gcloud_list_requests.rs`:
//!   Reads the zones,
//!   instances and machine types of a Google Cloud listing over HTTPS,
//! - `gcloud_shared_listings.rs`:
//!   Shares one listing still under way between clients asking the same thing.
//! - `gcloud_destroy_waiting_and_kept_connections.rs`:
//!   Waits until two reads an interval apart find a Google Cloud machine and its boot disk gone from t...
//! - `gcloud_https_writes.rs`:
//!   Sends one Compute Engine instance delete over HTTPS and asks an unanswered delete again with the...
//! - `gcloud_list_answer.rs`:
//!   Answers mvm --backend gcloud list and its ls alias from Compute Engine's HTTPS reads,
//! - `gcloud_destroy_answer.rs`:
//!   Answers mvm --backend gcloud destroy <name> over Compute Engine's HTTPS API
//! - `run_commit_lock.rs`:
//!   Holds and reads the local run-commit lock that guards a leftover disk.
//! - `gcloud_remove_template_finding.rs`:
//!   Finds,
//!   in one disks listing,
//!   the disks that belong to the typed name.
//! - `gcloud_remove_template_refusals.rs`:
//!   Builds today's refusals of a template removal when no disk of the name stands.
//! - `gcloud_remove_template_removing.rs`:
//!   Removes every matched disk,
//!   waiting until Google's listing omits each one.
//! - `gcloud_remove_template_answer.rs`:
//!   Answers `mvm --backend gcloud remove-template <name>` from Compute Engine's HTTPS writes.
//! - `answer_the_commands_it_names.rs`:
//!   Answers the commands this folder names and returns nothing for any other command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gcloud/index.ts: one export per file in this folder.
//! ```

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) mod answer_the_commands_it_names;
/// Holds one Google Cloud command answer's status,
/// streams and deadline fields.
pub(crate) mod gcloud_answer;
/// Reads the JSON value out of one Google Cloud command answer.
/// Zone requests and listing requests b...
pub(crate) mod gcloud_answer_value;
/// Reads the project,
/// account and auth setting from gcloud's configuration files and environment.
pub(crate) mod gcloud_configuration;
/// Answers mvm --backend gcloud destroy <name> over Compute Engine's HTTPS API
pub(crate) mod gcloud_destroy_answer;
/// Builds the sentences a Google Cloud destroy prints when its delete fails or the listing never con...
pub(crate) mod gcloud_destroy_text;
/// Waits until two reads an interval apart find a Google Cloud machine and its boot disk gone from t...
pub(crate) mod gcloud_destroy_waiting_and_kept_connections;
/// Reads Google Cloud disk records and lists every disk in the selected zones over HTTPS.
pub(crate) mod gcloud_disk_reading;
/// Answers mvm --backend gcloud exec <name> -- <command…> over a kept SSH connection that already st...
pub(crate) mod gcloud_exec_answer;
/// Asks whether a Google Cloud kept connection answers,
/// and carries one command over it with OpenSSH...
pub(crate) mod gcloud_exec_ssh;
/// Builds the one HTTP agent this process keeps and hands each listing a clone of it.
pub(crate) mod gcloud_http_agent;
/// Sends one authenticated Compute Engine HTTPS request and renews the token once on 401.
pub(crate) mod gcloud_https_client;
/// Reads every page of one Compute Engine list,
/// parses Google Cloud JSON answers,
pub(crate) mod gcloud_https_pages;
/// Turns a Compute Engine refusal into the answer gcloud would have given.
pub(crate) mod gcloud_https_refusal;
/// Holds one HTTPS read context,
/// obtains its bearer token from gcloud's database or command,
pub(crate) mod gcloud_https_token;
/// Sends one Compute Engine instance delete over HTTPS,
/// waits for its operation and asks an unanswer...
pub(crate) mod gcloud_https_write_requests;
/// Sends one Compute Engine instance delete over HTTPS and asks an unanswered delete again with the...
pub(crate) mod gcloud_https_writes;
/// Reads every page of one project-wide aggregated instances listing and keeps the records of the se...
pub(crate) mod gcloud_instances_aggregated;
/// Chooses the machine types a listing prints from the kept file when it covers every wanted type.
pub(crate) mod gcloud_kept_types_choice;
/// Answers mvm --backend gcloud list and its ls alias from Compute Engine's HTTPS reads,
pub(crate) mod gcloud_list_answer;
/// Reads Google Cloud instance and machine-type records into the fields the listing prints.
pub(crate) mod gcloud_list_reading;
/// Reads the zones,
/// instances and machine types of a Google Cloud listing over HTTPS,
pub(crate) mod gcloud_list_requests;
/// Shares one listing still under way between clients asking the same thing.
pub(crate) mod gcloud_shared_listings;
/// Answers `mvm --backend gcloud remove-template <name>` from Compute Engine's HTTPS writes.
pub(crate) mod gcloud_remove_template_answer;
/// Finds,
/// in one disks listing,
/// the disks that belong to the typed name.
pub(crate) mod gcloud_remove_template_finding;
/// Builds today's refusals of a template removal when no disk of the name stands.
pub(crate) mod gcloud_remove_template_refusals;
/// Removes every matched disk,
/// waiting until Google's listing omits each one.
pub(crate) mod gcloud_remove_template_removing;
/// Keeps each sign-in's token shared across listings.
pub(crate) mod gcloud_shared_sign_ins;
/// Answers mvm --backend gcloud sizes from the zone list,
/// machine types and price list the program k...
pub(crate) mod gcloud_sizes_answer;
/// Builds one priced candidate per machine type and orders candidates cheapest first.
pub(crate) mod gcloud_sizes_candidates;
/// Finds the folders,
/// project id and zones the Google Cloud sizes listing reads from.
pub(crate) mod gcloud_sizes_folders;
/// Prices Google Cloud machine types and cards from the dated price list,
/// and filters the types a jo...
pub(crate) mod gcloud_sizes_prices;
/// Prints one Google Cloud sizes row in today's words.
/// Every listing line,
pub(crate) mod gcloud_sizes_row;
/// Holds the fixed numbers,
/// environment variable names and value types the Google Cloud sizes listin...
pub(crate) mod gcloud_sizes_settings;
/// Reads one selected zone's pages and asks the zones side by side.
/// The listing overlapped every zon...
pub(crate) mod gcloud_zone_requests;
/// Reads Google Cloud zone records and selects the ordered zones from entries.
pub(crate) mod gcloud_zone_selection;
/// Reads the kept Google Cloud zone list and selects zones from it.
/// A fresh kept zone list answers a...
pub(crate) mod kept_zones_file;
/// Holds and reads the local run-commit lock that guards a leftover disk.
pub(crate) mod run_commit_lock;

/// Answers the commands this folder names,
/// and returns nothing for any other command.
pub(crate) use answer_the_commands_it_names::answer;

/// Controls for two Google Cloud commands at once in one process.
#[cfg(test)]
#[path = "who_asked_tests.rs"]
mod who_asked_tests;
