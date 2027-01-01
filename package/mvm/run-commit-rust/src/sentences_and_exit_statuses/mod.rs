//! Temporary API skeleton so the comparison tests run before their change.

#![allow(missing_docs)]

pub const RUN_COMMIT_MACHINE_GONE_EXIT_STATUS: i32 = 0;
pub const RUN_COMMIT_NO_MACHINE_EXIT_STATUS: i32 = 0;
pub const RUN_COMMIT_NO_RECORD_EXIT_STATUS: i32 = 0;
pub const RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS: i32 = 0;
pub const RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS: i32 = 0;
pub const MACHINE_MAY_STILL_STAND_EXIT_STATUS: i32 = 0;
pub const CONNECTION_LOST_EXIT_STATUS: i32 = 0;
pub const LOSSES_BEFORE_NO_SPOT: usize = 0;
pub const NEEDS_VM_HINT: &str = "";

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RunCommitMachineGoneReason {
    Because { words: String, by_provider: bool },
    SpotTakenBack,
    Unknown,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GuestCommandOutcome {
    Exited {
        code: i32,
    },
    ConnectionLost {
        code: Option<i32>,
        gone_reason: Option<RunCommitMachineGoneReason>,
        detail: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeedReasons {
    pub android: Vec<String>,
    pub npm: Vec<String>,
    pub pinned_tools: Vec<String>,
    pub rust: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct KeepMachineAskDefaults {
    pub default_image: String,
    pub default_vcpus: f64,
    pub gib_per_vcpu: f64,
    pub normal_account: String,
}

#[derive(Clone, Debug)]
pub struct KeepMachineCall {
    pub as_normal_user: Option<bool>,
    pub image: Option<String>,
    pub memory_gib: Option<f64>,
    pub needs: NeedReasons,
    pub vcpus: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeepMachineAsk {
    pub command_user: String,
    pub image: String,
    pub memory_gib: f64,
    pub needs: Vec<String>,
    pub vcpus: f64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct KeptTemplateWords<'a> {
    pub provider_kind: &'a str,
    pub kept_template_lifetime: Option<&'a str>,
    pub no_kept_template_reason: Option<&'a str>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RunCommitTemplateState {
    pub saved: bool,
    pub no_keep_reason: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LostMachine {
    pub duration_seconds: String,
    pub full_name: String,
    pub place: Option<String>,
    pub provider: String,
}

#[derive(Debug)]
pub struct RunCommitNoMachineError {
    pub message: String,
    pub cause: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl RunCommitNoMachineError {
    pub fn new(message: String) -> Self {
        return Self {
            message,
            cause: None,
        };
    }
    pub fn with_cause(
        message: String,
        cause: Box<dyn std::error::Error + Send + Sync>,
    ) -> Self {
        return Self {
            message,
            cause: Some(cause),
        };
    }
}

impl std::fmt::Display for RunCommitNoMachineError {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(formatter, "{}", self.message);
    }
}

impl std::error::Error for RunCommitNoMachineError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        return self.cause.as_deref().map(|cause| return cause as &(dyn std::error::Error + 'static));
    }
}

pub fn run_commit_machine_gone_sentence(
    _full_name: &str,
    _provider: &str,
    _spot_provider_name: &str,
    _reason: Option<&RunCommitMachineGoneReason>,
) -> String {
    return String::new();
}

pub fn guest_command_outcome_of(
    _code: i32,
    _detail: Option<&str>,
) -> GuestCommandOutcome {
    return GuestCommandOutcome::Exited { code: 0 };
}

pub fn run_commit_command_was_lost(_exit_code: i32) -> bool {
    return false;
}

pub fn no_record_sentence(
    _full_name: &str,
    _give_up_ms: f64,
    _ssh_words: &str,
) -> String {
    return String::new();
}

pub fn connection_lost_sentence(
    _full_name: &str,
    _give_up_ms: f64,
    _ssh_words: &str,
) -> String {
    return String::new();
}

pub fn connection_broke_while_running_sentence(_full_name: &str) -> String {
    return String::new();
}

pub fn connection_broke_unanswered_sentence(
    _full_name: &str,
    _provider_word: &str,
) -> String {
    return String::new();
}

pub fn machine_may_still_stand_sentence(
    _provider_kind: &str,
    _name: &str,
    _machine_prefix: &str,
) -> String {
    return String::new();
}

pub fn run_commit_no_offer_message(
    _machine_name: &str,
    _passovers: &[String],
) -> String {
    return String::new();
}

pub fn run_commit_exhausted_message(
    _full_name: &str,
    _passovers: &[String],
    _refusals: &[String],
) -> String {
    return String::new();
}

pub fn provider_took_the_machine(_reason: Option<&RunCommitMachineGoneReason>) -> bool {
    return false;
}

pub fn starts_again_after_a_loss(
    _earlier_losses: &[LostMachine],
    _only_spot: bool,
    _provider: &str,
) -> bool {
    return false;
}

pub fn keep_machine_ask_of(
    _call: &KeepMachineCall,
    _defaults: &KeepMachineAskDefaults,
) -> KeepMachineAsk {
    return KeepMachineAsk {
        command_user: String::new(),
        image: String::new(),
        memory_gib: 0.0,
        needs: Vec::new(),
        vcpus: 0.0,
    };
}

pub fn keep_machine_ask_difference_of(
    _asked: &KeepMachineAsk,
    _kept: &KeepMachineAsk,
    _name: &str,
) -> String {
    return String::new();
}

pub fn run_commit_start_line(
    _words: &KeptTemplateWords<'_>,
    _template_name: &str,
    _template_present: bool,
) -> String {
    return String::new();
}

pub fn run_commit_end_line(
    _words: &KeptTemplateWords<'_>,
    _template_name: &str,
    _template_state: &RunCommitTemplateState,
) -> String {
    return String::new();
}
