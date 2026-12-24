//! Sealing and opening the name of the selected track through the peak cache's thread.
//!
//! The controller only asks and takes the answer later.

/// Import the parent's names.
/// What:
///     `use super::*` brings the handle's type,
/// the reply channels and the request enum.
/// Why:
///     This is another `impl CacheHandle` block and sends through the parent's private sender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parent from './peakcacheHandle';
/// ```
use super::*;

/// What:
///     `impl CacheHandle` adds methods to the handle from this file.
/// Why:
///     The sealed names are one job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // More methods of class CacheHandle.
/// ```
impl CacheHandle {
    /// Ask for a track's sealed name without waiting.
    /// What:
    ///     `&Path` lends the path;
    /// `Thread` is the thread to wake;
    /// the result is where the answer arrives.
    /// Why:
    ///     The controller must not wait for the cache's thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askToSeal(path: string): Promise<Uint8Array | undefined> | undefined
    /// ```
    pub(crate) fn ask_to_seal(
        &self,
        path: &Path,
        wake: std::thread::Thread,
    ) -> Option<mpsc::Receiver<Option<Vec<u8>>>> {
        // `sync_channel(1)` makes a channel holding one answer.
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // `to_string_lossy().into_owned().into_bytes()` turns the path into owned text bytes.
        let plaintext = path.to_string_lossy().into_owned().into_bytes();
        // `.then_some` gives the receiver only when the request went out.
        let sent = self.read_tx.send(Read::SealSelected {
            plaintext,
            reply: reply_tx,
            wake: Some(wake),
        });
        return sent.then_some(reply_rx);
    }

    /// Ask for a sealed name to be opened without waiting.
    /// What:
    ///     `&str` lends the hexadecimal text of the session file.
    /// Why:
    ///     A restore shows its list while the name is opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askToOpen(sealedHex: string): Promise<Uint8Array | undefined> | undefined
    /// ```
    pub(crate) fn ask_to_open(
        &self,
        sealed_hex: &str,
        wake: std::thread::Thread,
    ) -> Option<mpsc::Receiver<Option<Vec<u8>>>> {
        // `?` returns "nothing" for text that is not hexadecimal.
        let sealed = crate::peakcache::decode_hex(sealed_hex)?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let sent = self.read_tx.send(Read::OpenSelected {
            sealed,
            reply: reply_tx,
            wake: Some(wake),
        });
        return sent.then_some(reply_rx);
    }

    /// Seal a selected track path as lowercase hex using the unlocked working generation secret.
    #[cfg(test)]
    pub(crate) fn seal_selected(
        &self,
        path: &Path,
    ) -> Option<String> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        let plaintext = path.to_string_lossy().into_owned().into_bytes();
        if !self.read_tx.send(Read::SealSelected {
            plaintext,
            reply: reply_tx,
            wake: None,
        }) {
            return None;
        }
        let bytes = reply_rx.recv().ok().flatten()?;
        return Some(crate::peakcache::encode_hex(&bytes));
    }

    /// Open a hex-encoded sealed selected track path using any unlocked generation secret.
    pub(crate) fn open_selected(
        &self,
        sealed_hex: &str,
    ) -> Option<PathBuf> {
        let sealed = crate::peakcache::decode_hex(sealed_hex)?;
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::OpenSelected {
            sealed,
            reply: reply_tx,
            wake: None,
        }) {
            return None;
        }
        let plain = reply_rx.recv().ok().flatten()?;
        let text = String::from_utf8(plain).ok()?;
        return Some(PathBuf::from(text));
    }
}
