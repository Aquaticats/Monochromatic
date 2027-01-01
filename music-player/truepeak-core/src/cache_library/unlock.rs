//! Cross-generation unlock and the sealed `chain` blob sharing one secret (behind `service`).

/// Import the library types and generation helpers this module extends.
use super::{
    Answer,
    Library,
    Unlocked,
    gen_dir,
    generation_caps,
};
/// Import derivation helpers for the chain key.
use crate::cache_derive::{
    self,
    Key,
};
/// Import single-generation cache types and helpers.
use crate::cache_flow::{
    Cache,
    Listed,
    Opened,
    replace_through_rename_forced_to_disk,
};

/// Import AES-256-GCM for sealing `chain`.
use aes_gcm::{
    Aes256Gcm,
    KeyInit,
    Nonce,
    aead::Aead,
};

/// Import filesystem reads for the chain blob.
use std::fs;
/// Import the standard I/O result type.
use std::io;

/// Multi-generation unlock and the chain blob bridging both generations.
impl Library {
    /// Complete unlock across generations using time locks,
    /// the keystore answer,
    /// Opus locks,
    /// and `chain`.
    pub fn unlock(
        &mut self,
        view: &[Listed],
        answer: Answer,
        opus_content: &mut dyn FnMut(usize) -> Option<u128>,
    ) -> io::Result<Unlocked> {
        return self.unlock_with(view, answer, opus_content, false);
    }

    /// Open a library whose listing already tried every folder's time locks,
    /// so only the keystore answer,
    /// Opus locks,
    /// and generation handling remain.
    pub fn unlock_after_listing(
        &mut self,
        view: &[Listed],
        answer: Answer,
        opus_content: &mut dyn FnMut(usize) -> Option<u128>,
    ) -> io::Result<Unlocked> {
        return self.unlock_with(view, answer, opus_content, true);
    }

    /// Shared unlock flow with an option to skip the time-lock step.
    fn unlock_with(
        &mut self,
        view: &[Listed],
        answer: Answer,
        opus_content: &mut dyn FnMut(usize) -> Option<u128>,
        skip_time_locks: bool,
    ) -> io::Result<Unlocked> {
        let cur_ks = match answer {
            Answer::Opened(key) if self.gens[0].1.accepts(&key) => Some(Some(key)),
            Answer::NeedsYou => Some(None),
            _ => None,
        };
        let mut opened = if skip_time_locks {
            self.gens[0].1.fall_back(view, cur_ks, opus_content)?
        } else {
            self.gens[0].1.unlock(view, cur_ks, opus_content)?
        };
        self.follow_chain()?;
        if self.gens.len() > 1 && !self.gens[1].1.is_open() {
            let prev_ks = match answer {
                Answer::Opened(key) if self.gens[1].1.accepts(&key) => Some(Some(key)),
                _ => None,
            };
            let prev_opened = if skip_time_locks {
                self.gens[1].1.fall_back(view, prev_ks, opus_content)?
            } else {
                self.gens[1].1.unlock(view, prev_ks, opus_content)?
            };
            if !self.gens[0].1.is_open() && self.gens[1].1.is_open() {
                opened = prev_opened;
            }
        }
        self.write_chain()?;
        let prev_open_before_roll = self.gens.get(1).is_some_and(|slot| return slot.1.is_open());
        if !self.gens[0].1.is_open() && !prev_open_before_roll {
            if answer == Answer::NeedsYou {
                return Ok(Unlocked {
                    opened: Opened::Waiting,
                    previous_open: false,
                    reseal: None,
                });
            }
            let next_num = self.gens[0].0 + 1;
            if self.gens.len() > 1 {
                let (oldest_num, _) = self.gens.pop().expect("len checked > 1");
                fs::remove_dir_all(gen_dir(&self.root, oldest_num))?;
            }
            let (new_cap, old_cap) = generation_caps(self.cap, true);
            let mut fresh = Cache::open(
                &gen_dir(&self.root, next_num),
                self.identity,
                new_cap,
                self.transient,
            )?;
            fresh.set_read_size(self.read_size);
            opened = fresh.unlock(view, None, &mut |_| return None)?;
            let (prev_num, prev_cache) = self.gens.pop().expect("len >= 1");
            drop(prev_cache);
            let mut reopened_prev = Cache::open(
                &gen_dir(&self.root, prev_num),
                self.identity,
                old_cap,
                self.transient,
            )?;
            reopened_prev.set_read_size(self.read_size);
            self.gens = vec![(next_num, fresh), (prev_num, reopened_prev)];
        }
        let working_idx = self.working_index();
        let reseal = match (working_idx, answer) {
            (0, Answer::Opened(key)) if self.gens[0].1.secret() == Some(key) => None,
            (0, Answer::NeedsYou) => None,
            (0, _) => self.gens[0].1.secret(),
            _ => None,
        };
        let previous_open = self.gens.get(1).is_some_and(|slot| return slot.1.is_open());
        return Ok(Unlocked {
            opened,
            previous_open,
            reseal,
        });
    }

    /// Attempt to open the previous generation using the current generation's `chain` blob.
    pub(super) fn follow_chain(&mut self) -> io::Result<()> {
        if self.gens.len() < 2 || self.gens[1].1.is_open() {
            return Ok(());
        }
        let Some(cur_secret) = self.gens[0].1.secret() else {
            return Ok(());
        };
        let Ok(bytes) = fs::read(self.gens[0].1.root().join("chain")) else {
            return Ok(());
        };
        if bytes.len() < 12 {
            return Ok(());
        }
        let key = cache_derive::chain_key(&cur_secret);
        let cipher = Aes256Gcm::new(&key.into());
        let mut nonce_bytes: [u8; 12] = [0_u8; 12];
        nonce_bytes.copy_from_slice(&bytes[..12]);
        let nonce = Nonce::from(nonce_bytes);
        if let Ok(plain) = cipher.decrypt(&nonce, &bytes[12..])
            && plain.len() == 32
        {
            let mut prev_secret: Key = [0_u8; 32];
            prev_secret.copy_from_slice(&plain);
            self.gens[1].1.open_with(prev_secret)?;
        }
        return Ok(());
    }

    /// Write the `chain` blob once both generations are unlocked together.
    pub(super) fn write_chain(&mut self) -> io::Result<()> {
        if self.gens.len() < 2 {
            return Ok(());
        }
        let (Some(cur_secret), Some(prev_secret)) =
            (self.gens[0].1.secret(), self.gens[1].1.secret())
        else {
            return Ok(());
        };
        let chain_path = self.gens[0].1.root().join("chain");
        if chain_path.exists() {
            return Ok(());
        }
        let key = cache_derive::chain_key(&cur_secret);
        let cipher = Aes256Gcm::new(&key.into());
        let mut nonce_bytes: [u8; 12] = [0_u8; 12];
        getrandom::fill(&mut nonce_bytes).map_err(|error| {
            return io::Error::other(format!("getrandom failed: {error}"));
        })?;
        let nonce = Nonce::from(nonce_bytes);
        let ciphertext = cipher
            .encrypt(&nonce, prev_secret.as_slice())
            .map_err(|_| {
                return io::Error::other("AES-256-GCM chain encryption failed");
            })?;
        let mut out: Vec<u8> = Vec::with_capacity(12 + ciphertext.len());
        out.extend_from_slice(&nonce_bytes);
        out.extend_from_slice(&ciphertext);
        return replace_through_rename_forced_to_disk(&chain_path, &out);
    }
}
