//! Page request queueing methods on the Android true-peak service handle.

/// Import the bounded reply channel used for page answers.
use std::sync::mpsc;

/// Import the listed row type carried across the JNI boundary.
use truepeak_core::PrivacyCacheListed;

/// Import the queue request and answer types owned by the parent module.
use super::{
    PageReply,
    Read,
    TruePeakService,
};

/// Queue page reads for the actor thread.
impl TruePeakService {
    /// Look up a page's cached decisions and report whether the page fit one read.
    pub(crate) fn get_page_reply(
        &self,
        unit: String,
        listed: Vec<PrivacyCacheListed>,
        screen: Option<(usize, usize)>,
    ) -> PageReply {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return PageReply {
                decisions: Vec::new(),
                whole_page: false,
            };
        }
        let count = listed.len();
        guard.reads.push_back(Read::GetPage {
            unit,
            listed,
            screen,
            reply: reply_tx,
        });
        self.shared.wake.notify_one();
        drop(guard);
        return match reply_rx.recv() {
            Ok(found) => found,
            Err(_) => PageReply {
                decisions: vec![None; count],
                whole_page: false,
            },
        };
    }

    /// Queue a read-ahead window lookup and wait for its answer.
    pub(crate) fn get_page_ahead(
        &self,
        unit: String,
        listed: Vec<PrivacyCacheListed>,
        screen: Option<(usize, usize)>,
    ) -> PageReply {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return PageReply {
                decisions: Vec::new(),
                whole_page: false,
            };
        }
        guard.reads.push_back(Read::PageAhead {
            unit,
            listed,
            screen,
            reply: reply_tx,
        });
        self.shared.wake.notify_one();
        drop(guard);
        return match reply_rx.recv() {
            Ok(answer) => answer,
            Err(_) => PageReply {
                decisions: Vec::new(),
                whole_page: false,
            },
        };
    }
}
