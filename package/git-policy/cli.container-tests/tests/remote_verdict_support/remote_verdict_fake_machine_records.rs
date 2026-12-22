//! Records the inert recording machine backend keeps for each call.

use std::path::PathBuf;

use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;

/// One script builder invocation recorded by the fake machine.
#[derive(Debug, Clone)]
pub struct ScriptCall {
    pub kind: &'static str,
    pub archive_path: String,
    pub checks_deadline_seconds: f64,
    pub fetched_commit: Option<RentedFetchedCommit>,
}

/// One in-machine script run recorded by the fake machine.
#[derive(Debug, Clone)]
pub struct RunRecord {
    pub chosen: GuestFacts,
    pub backend: GuestBackend,
    pub script: String,
    pub log: String,
    pub timeout_milliseconds: i64,
}

/// One machine create recorded by the fake machine.
#[derive(Debug, Clone)]
pub struct CreateRecord {
    pub chosen: GuestFacts,
    pub backend: GuestBackend,
    pub create_words: Vec<String>,
}

/// One commit fetch recorded by the fake machine.
#[derive(Debug, Clone)]
pub struct FetchRecord {
    pub chosen: GuestFacts,
    pub backend: GuestBackend,
    pub fetched: RentedFetchedCommit,
    pub call_token: String,
}

/// One snapshot push recorded by the fake machine.
#[derive(Debug, Clone)]
pub struct PushRecord {
    pub chosen: GuestFacts,
    pub backend: GuestBackend,
    pub root: PathBuf,
}
