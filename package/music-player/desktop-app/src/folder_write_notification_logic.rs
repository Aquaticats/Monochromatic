//! Temporary stub for the folder write notification logic.
//! It exists only until the failing tests are written and run.

use std::collections::{
    BTreeMap,
    HashMap,
};
use std::path::Path;

use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};

pub const ACTION_LEARN_MORE: &str = "learn-more";
pub const ACTION_LABEL_LEARN_MORE: &str = "Learn more";
pub const URGENCY_LOW: u8 = 0;
pub const URGENCY_NORMAL: u8 = 1;
pub const EXPIRY_SERVER_DEFAULT: i32 = -1;
pub const CAPABILITY_ACTIONS: &str = "actions";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWriteNotificationContent {
    pub title: String,
    pub body: String,
    pub help_url: String,
    pub urgency: u8,
}

pub(crate) struct Batch {
    pub folder_key: u64,
    pub situation_code: u8,
    pub content: FolderWriteNotificationContent,
}

pub struct Ledger {
    entry_key: Option<[u8; 32]>,
    attempted: HashMap<u64, u8>,
    delivered: BTreeMap<u64, u8>,
}

impl Default for Ledger {
    fn default() -> Self {
        return Ledger {
            entry_key: None,
            attempted: HashMap::new(),
            delivered: BTreeMap::new(),
        };
    }
}

pub fn situation_code(_situation: &FolderWriteFailureSituation) -> u8 {
    return 0;
}

pub fn notification_content(_notice: &FolderWriteFailureNotice) -> FolderWriteNotificationContent {
    return FolderWriteNotificationContent {
        title: String::new(),
        body: String::new(),
        help_url: String::new(),
        urgency: URGENCY_LOW,
    };
}

pub fn supports_actions(_capabilities: &[String]) -> bool {
    return false;
}

pub fn notification_actions(_actions_supported: bool) -> Vec<&'static str> {
    return Vec::new();
}

impl Ledger {
    pub fn new() -> Self {
        return Self::default();
    }

    pub fn admit(
        &mut self,
        _folder: &Path,
        _notice: &FolderWriteFailureNotice,
    ) -> Option<FolderWriteNotificationContent> {
        return None;
    }

    pub(crate) fn prepare(
        &mut self,
        _folder: &Path,
        _notice: &FolderWriteFailureNotice,
    ) -> Option<Batch> {
        return None;
    }
}

#[cfg(test)]
#[path = "folder_write_notification_logic_tests.rs"]
mod tests;
