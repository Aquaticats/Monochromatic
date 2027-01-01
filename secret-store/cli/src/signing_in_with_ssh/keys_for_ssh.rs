//! What:
//! The keys that the rules name,
//! and signing with one of them.
//! Why:
//! A key is opened for each request and forgotten afterwards.
//! Only the signature leaves this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function keysForSsh(held: Held, rules: Rules): SshKey[]; function sign(key: SshKey, data: Uint8Array, flags: number): Uint8Array;
//! ```

/// What:
/// Making a signature.
/// `Signer` is the promise of a key that it can.
/// Why:
/// Keys of different kinds are used in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sign } from 'node:crypto';
/// ```
use signature::Signer;

/// What:
/// Keys and signatures of SSH.
/// `ssh-key` is the usual library for them in Rust.
/// `PrivateKey` is a whole key,
/// `KeypairData` its contents for each kind,
/// `Signature` what comes out,
/// `HashAlg` a hash,
/// and `Encode` turns something into the bytes that SSH sends.
/// Why:
/// The files of OpenSSH have a form of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // npm: sshpk
/// ```
use ssh_key::{
    HashAlg,
    PrivateKey,
    Signature,
    encoding::Encode,
    private::KeypairData,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// The text of a whole key passes through here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Writes a line beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// Everything that the service holds.
/// Why:
/// The keys are secrets like all others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Held } from '../passing_requests_on/what_the_service_holds.ts';
/// ```
use crate::passing_requests_on::what_the_service_holds::Held;

/// What:
/// The rules.
/// Why:
/// They say which secrets are keys for SSH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Rules } from '../reading_the_rules/rules_that_were_checked.ts';
/// ```
use crate::reading_the_rules::rules_that_were_checked::Rules;

/// What:
/// The wish for a signature with the shorter hash.
/// Why:
/// It is a bit in the flags of a request,
/// and it only means something for RSA.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WITH_SHA256 = 2;
/// ```
const WITH_SHA256: u32 = 2;

/// What:
/// The wish for a signature with the longer hash.
/// Why:
/// It is what OpenSSH asks for today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WITH_SHA512 = 4;
/// ```
const WITH_SHA512: u32 = 4;

/// What:
/// One key,
/// open for a moment.
/// Why:
/// Its public half is what programs know it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SshKey = { name: string; publicHalf: Uint8Array; key: PrivateKey };
/// ```
pub struct SshKey {
    /// The name of the secret.
    pub name: String,
    /// The public half as SSH writes it.
    pub public_half: Vec<u8>,
    /// The whole key.
    key: PrivateKey,
}

/// What:
/// Opens all keys for SSH that the rules name.
/// Why:
/// One that cannot be used is told in the log,
/// and the others still work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keysForSsh(held: Held, rules: Rules): SshKey[]
/// ```
pub fn keys_for_ssh(
    held: &Held,
    rules: &Rules,
) -> Vec<SshKey> {
    let mut keys: Vec<SshKey> = Vec::new();
    for rule in &rules.secrets {
        if !rule.ssh_key {
            continue;
        }
        let opened: Result<SshKey, String> = match held.secrets.read(&rule.name, &held.keys) {
            Ok(text) => read_key(rule.name.as_text(), &text),
            Err(problem) => Err(problem.to_string()),
        };
        match opened {
            Ok(key) => keys.push(key),
            Err(problem) => remark(&format!("{} cannot be used for SSH: {problem}", rule.name)),
        }
    }
    return keys;
}

/// What:
/// Reads the text of a key file of OpenSSH.
/// Why:
/// A key with a passphrase of its own cannot be opened,
/// because nobody is there to type it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readKey(name: string, text: Uint8Array): SshKey
/// ```
fn read_key(
    name: &str,
    text: &Zeroizing<Vec<u8>>,
) -> Result<SshKey, String> {
    let key: PrivateKey = match PrivateKey::from_openssh(text.as_slice()) {
        Ok(key) => key,
        Err(problem) => {
            return Err(format!(
                "it is no private key in the form of OpenSSH ({problem})"
            ));
        }
    };
    if key.is_encrypted() {
        return Err(String::from(
            "it has a passphrase; take that off with: ssh-keygen -p, and set it again",
        ));
    }
    return match key.public_key().to_bytes() {
        Ok(public_half) => Ok(SshKey {
            name: name.to_owned(),
            public_half,
            key,
        }),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// Signs something and gives back the signature as SSH writes it.
/// Why:
/// RSA keys can sign in several ways,
/// and the oldest one is not safe any more.
/// It is what a program gets that wishes for nothing,
/// so that is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sign(key: SshKey, data: Uint8Array, flags: number): Uint8Array
/// ```
pub fn sign(
    key: &SshKey,
    data: &[u8],
    flags: u32,
) -> Result<Vec<u8>, String> {
    let made: Result<Signature, signature::Error> = match key.key.key_data() {
        KeypairData::Rsa(pair) if flags & WITH_SHA512 != 0 => {
            (pair, Some(HashAlg::Sha512)).try_sign(data)
        }
        KeypairData::Rsa(pair) if flags & WITH_SHA256 != 0 => {
            (pair, Some(HashAlg::Sha256)).try_sign(data)
        }
        KeypairData::Rsa(_) => {
            return Err(String::from(
                "the program wants an old kind of signature that is not safe",
            ));
        }
        _ => key.key.try_sign(data),
    };
    let signature: Signature = match made {
        Ok(signature) => signature,
        Err(problem) => return Err(problem.to_string()),
    };
    return match signature.encode_vec() {
        Ok(bytes) => Ok(bytes),
        Err(problem) => Err(problem.to_string()),
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // keys_for_ssh.unit.test.ts
/// ```
#[cfg(test)]
#[path = "keys_for_ssh_tests.rs"]
mod tests;
