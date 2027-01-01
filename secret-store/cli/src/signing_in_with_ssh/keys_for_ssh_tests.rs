//! What:
//! Signing with SSH keys.
//! Why:
//! The other computer has to accept the signature.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('keys for SSH', () => {});
//! ```

/// What:
/// Another program.
/// Why:
/// The keys are made by the usual program and not by the library under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
/// Checking a signature.
/// `Verifier` is the promise of a public key that it can.
/// Why:
/// It is what the other computer does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { verify } from 'node:crypto';
/// ```
use signature::Verifier;

/// What:
/// Signatures and public keys of SSH.
/// Why:
/// They are read from the bytes that are sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // npm: sshpk
/// ```
use ssh_key::Signature;

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// Keys come in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions under test.
/// Why:
/// Every test reads a key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKey, sign } from './keys_for_ssh.ts';
/// ```
use super::{
    WITH_SHA256,
    WITH_SHA512,
    read_key,
    sign,
};

/// What:
/// The text of a new key file.
/// Why:
/// `kind` and `passphrase` go to `ssh-keygen` as they are.
fn new_key(
    kind: &str,
    passphrase: &str,
) -> Zeroizing<Vec<u8>> {
    let path = fixture("ssh-key").join("key");
    let status = Command::new("ssh-keygen")
        .args(["-q", "-t", kind, "-N", passphrase, "-C", "test", "-f"])
        .arg(&path)
        .status()
        .expect("ssh-keygen can be started");
    assert!(status.success());
    return Zeroizing::new(std::fs::read(&path).expect("is there"));
}

/// A signature by a key of each common kind is accepted by its public half,
/// and not for other data.
#[test]
fn signatures_are_accepted() {
    for (kind, flags) in [
        ("ed25519", 0),
        ("ecdsa", 0),
        ("rsa", WITH_SHA256),
        ("rsa", WITH_SHA512),
    ] {
        let key = read_key("KEY", &new_key(kind, "")).expect("can be read");
        let bytes = sign(&key, b"data", flags).expect("can sign");
        let signature = Signature::try_from(bytes.as_slice()).expect("is a signature");
        let public = key.key.public_key().key_data();
        assert!(public.verify(b"data", &signature).is_ok(), "{kind} {flags}");
        assert!(
            public.verify(b"other", &signature).is_err(),
            "{kind} {flags}"
        );
    }
}

/// The oldest way to sign with RSA is refused.
#[test]
fn the_old_way_is_refused() {
    let key = read_key("KEY", &new_key("rsa", "")).expect("can be read");
    assert!(
        sign(&key, b"data", 0)
            .expect_err("is refused")
            .contains("not safe")
    );
}

/// A key with a passphrase and a text that is no key are told apart.
#[test]
fn unusable_keys_are_explained() {
    let Err(locked) = read_key("KEY", &new_key("ed25519", "secret words")) else {
        panic!("was opened");
    };
    assert!(locked.contains("ssh-keygen -p"), "{locked}");
    let Err(other) = read_key("KEY", &Zeroizing::new(b"hello".to_vec())) else {
        panic!("was read");
    };
    assert!(
        other.contains("no private key") && !other.contains("hello"),
        "{other}"
    );
}
