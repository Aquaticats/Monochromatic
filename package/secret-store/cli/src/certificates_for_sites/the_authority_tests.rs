//! What:
//! Making an authority and certificates with it.
//! Why:
//! A program must accept them for the right site and for no other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the authority', () => {});
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// The checking part wants one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// The part of `rustls` that checks a certificate.
/// Why:
/// It checks as strictly as a real program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkServerIdentity } from 'node:tls';
/// ```
use rustls::{
    RootCertStore,
    client::{
        WebPkiServerVerifier,
        danger::ServerCertVerifier,
    },
    crypto::aws_lc_rs,
    pki_types::{
        CertificateDer,
        ServerName,
        UnixTime,
        pem::PemObject,
    },
};

/// What:
/// The functions and types under test.
/// Why:
/// Every test makes an authority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { newAuthority, SiteCertificates } from './the_authority.ts';
/// ```
use super::{
    AuthorityText,
    SiteCertificates,
    new_authority,
};

/// What:
/// Whether a program that trusts `trusted` accepts a certificate as that of `site`.
/// Why:
/// This is the question that every program asks.
fn is_accepted(
    trusted: &AuthorityText,
    made_by: &AuthorityText,
    certificate_for: &str,
    site: &str,
) -> bool {
    let mut roots: RootCertStore = RootCertStore::empty();
    roots
        .add(
            CertificateDer::from_pem_slice(trusted.certificate.as_bytes())
                .expect("is a certificate"),
        )
        .expect("is an authority");
    let checker = WebPkiServerVerifier::builder_with_provider(
        Arc::new(roots),
        Arc::new(aws_lc_rs::default_provider()),
    )
    .build()
    .expect("can check");
    let certificates =
        SiteCertificates::from_text(&made_by.certificate, &made_by.key).expect("can be read");
    let made = certificates.for_site(certificate_for).expect("can be made");
    let name = ServerName::try_from(site.to_owned()).expect("is a name");
    return checker
        .verify_server_cert(&made.cert[0], &[], &name, &[], UnixTime::now())
        .is_ok();
}

/// A certificate is good for its own site,
/// also when that is a number,
/// and for no other.
#[test]
fn a_certificate_is_for_one_site() {
    let authority = new_authority().expect("can be made");
    for name in ["api.github.com", "localhost", "127.0.0.1"] {
        assert!(is_accepted(&authority, &authority, name, name), "{name}");
        assert!(
            !is_accepted(&authority, &authority, name, "other.example"),
            "{name}"
        );
    }
}

/// A program that trusts another authority refuses it.
#[test]
fn another_authority_does_not_count() {
    let ours = new_authority().expect("can be made");
    let theirs = new_authority().expect("can be made");
    assert!(!is_accepted(&theirs, &ours, "a.example", "a.example"));
}

/// A key that does not belong to the certificate is of no use to anyone.
#[test]
fn a_foreign_key_does_not_fit() {
    let ours = new_authority().expect("can be made");
    let theirs = new_authority().expect("can be made");
    let mixed = AuthorityText {
        certificate: ours.certificate.clone(),
        key: theirs.key.clone(),
    };
    assert!(!is_accepted(&ours, &mixed, "a.example", "a.example"));
}
