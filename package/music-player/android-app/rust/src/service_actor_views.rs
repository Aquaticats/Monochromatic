//! View registration,
//! lock unlocking,
//! and view relocking for the Android service actor.
//!
//! All methods run on the actor thread,
//! so the view map needs no lock of its own.

/// Import the standard I/O result type for the unlock helper.
use std::io;
/// Import shared ownership so the unlock closure owns its metadata copy.
use std::sync::Arc;

/// Import shared cache types used by unlock and relock.
use truepeak_core::{
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    PrivacyCacheUnlocked,
};
/// Import the view types and descriptor-backed content read.
use crate::service_views::{
    SharedFileOpener,
    UnitView,
    ViewPayload,
};

/// Import the actor state this module extends.
use super::ActorState;

/// Unlock through a resolver whose closure the callee keeps for the whole call.
fn unlock_with_resolver<F>(
    lib: &mut PrivacyCacheLibrary,
    listed: &[PrivacyCacheListed],
    keystore: KeystoreAnswer,
    mut opus_content: F,
) -> io::Result<PrivacyCacheUnlocked>
where
    F: FnMut(usize) -> Option<u128> + 'static,
{
    return lib.unlock(listed, keystore, &mut opus_content);
}

/// Read the Opus content ID of view entry `index` through the registered opener.
fn opus_content_at(
    listed: &[PrivacyCacheListed],
    uris: &[String],
    opener: Option<&SharedFileOpener>,
    index: usize,
) -> Option<u128> {
    let file = listed.get(index)?;
    let uri = uris.get(index)?;
    let opener_ref = opener?;
    return crate::service_views::read_opus_content(opener_ref.as_ref(), uri, file.size);
}

/// View and lock operations performed on the actor thread.
impl ActorState {
    /// Unlock the cache library with the stored keystore answer and any registered view's locks.
    pub(super) fn ensure_unlocked(
        &mut self,
        unit: Option<&str>,
        view: &[PrivacyCacheListed],
    ) -> bool {
        if self.unlocked {
            return true;
        }
        let unit_key: Option<String> = match unit {
            Some(text) => Some(text.to_owned()),
            None => self.views.keys().next().cloned(),
        };
        let stored = match unit_key.as_deref() {
            Some(key) => self.views.get(key),
            None => None,
        };
        let has_registered_view = match stored {
            Some(unit_view) => !unit_view.listed.is_empty(),
            None => false,
        };
        if !has_registered_view && !matches!(self.keystore, KeystoreAnswer::Opened(_)) {
            tracing::debug!("android cache unlock deferred until a view is registered");
            return false;
        }
        let (unlock_listed, unlock_uris, opener) = match stored {
            Some(unit_view) if !unit_view.listed.is_empty() => {
                (
                    Arc::clone(&unit_view.listed),
                    Arc::clone(&unit_view.uris),
                    unit_view.opener.clone(),
                )
            }
            _ => (Arc::from(view), Arc::from(Vec::<String>::new()), None),
        };
        let resolver_listed = Arc::clone(&unlock_listed);
        let resolver_uris = Arc::clone(&unlock_uris);
        let resolver_opener = opener.clone();
        let keystore = self.keystore;
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome = unlock_with_resolver(lib, unlock_listed.as_ref(), keystore, move |index| {
            return opus_content_at(
                resolver_listed.as_ref(),
                resolver_uris.as_ref(),
                resolver_opener.as_ref(),
                index,
            );
        });
        match outcome {
            Ok(unlocked) => {
                if let Some(secret) = unlocked.reseal {
                    self.pending_reseal = Some(secret);
                }
                tracing::info!(
                    opened = ?unlocked.opened,
                    previous_open = unlocked.previous_open,
                    "android encrypted peak cache unlocked"
                );
                self.opened = Some(unlocked.opened);
                self.unlocked = true;
                return true;
            }
            Err(error) => {
                tracing::warn!(%error, "android encrypted peak cache unlock failed; running degraded");
                return false;
            }
        }
    }

    /// Register one Android view and try to unlock the library from its locks.
    pub(crate) fn register_view(
        &mut self,
        payload: ViewPayload,
    ) -> bool {
        let unit = payload.unit.clone();
        let count = payload.listed.len();
        self.views.insert(unit.clone(), UnitView::new(payload));
        tracing::info!(unit = %unit, files = count, "android cache view registered");
        return self.ensure_unlocked(Some(&unit), &[]);
    }

    /// Append fresh locks for one view after its lookups and return how many records were written.
    pub(crate) fn finish_view(
        &mut self,
        unit: &str,
    ) -> u64 {
        if !self.unlocked && !self.ensure_unlocked(Some(unit), &[]) {
            return 0;
        }
        let ActorState {
            library,
            views,
            ..
        } = self;
        let Some(view) = views.get_mut(unit) else {
            return 0;
        };
        let Some(lib) = library.as_mut() else {
            return 0;
        };
        view.fill_opus_contents();
        match lib.relock(&view.listed, &view.fresh, &view.contents) {
            Ok(written) => {
                view.fresh.fill(false);
                tracing::debug!(
                    unit,
                    tracks = view.listed.len(),
                    written,
                    "android view locks updated"
                );
                return written;
            }
            Err(error) => {
                tracing::warn!(unit, %error, "android view lock update failed");
                return 0;
            }
        }
    }

    /// Record a lookup result in the matching view when one is registered.
    pub(crate) fn observe_lookup(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        found: Option<truepeak_core::cache_flow::Track>,
    ) {
        if let Some(view) = self.views.get_mut(unit) {
            view.note_lookup(listed, found);
        }
    }

    /// Record a content ID from a write in the matching view when one is registered.
    pub(crate) fn observe_content(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        content: u128,
    ) {
        if let Some(view) = self.views.get_mut(unit) {
            view.note_content(listed, content);
        }
    }
}
