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
/// The DER tag of a SEQUENCE.
/// Why:
/// Certificates and their nested values are sequences.
const SEQUENCE_TAG: u8 = 0x30;

/// What:
/// The DER tag of an OCTET STRING.
/// Why:
/// An extension value is one.
const OCTET_STRING_TAG: u8 = 0x04;

/// What:
/// The DER tag of an OBJECT IDENTIFIER.
/// Why:
/// Each extension starts with one.
const OBJECT_IDENTIFIER_TAG: u8 = 0x06;

/// What:
/// The DER tag of the optional version at the start of a TBSCertificate.
/// Why:
/// Its presence shifts every later field by one.
const VERSION_TAG: u8 = 0xa0;

/// What:
/// The DER tag of the extensions field of a TBSCertificate.
/// Why:
/// The key identifiers are extensions inside it.
const EXTENSIONS_TAG: u8 = 0xa3;

/// What:
/// The DER tag of the key identifier inside an authority key identifier.
/// Why:
/// The authority key identifier names its key identifier this way.
const KEY_IDENTIFIER_TAG: u8 = 0x80;

/// What:
/// The DER contents of the OID 2.5.29.14,
/// the subject key identifier.
/// Why:
/// The authority certificate carries this extension.
const SUBJECT_KEY_IDENTIFIER_OID: &[u8] = &[0x55, 0x1d, 0x0e];

/// What:
/// The DER contents of the OID 2.5.29.35,
/// the authority key identifier.
/// Why:
/// A site certificate signed by the authority carries this extension.
const AUTHORITY_KEY_IDENTIFIER_OID: &[u8] = &[0x55, 0x1d, 0x23];

/// What:
/// One element of the DER encoding of a certificate:
/// its tag,
/// where the element starts,
/// where its value starts and where it ends.
/// Why:
/// The tests read the issuer name and the key identifiers without an X.509 parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Element = { tag: number; start: number; value: number; end: number };
/// ```
#[derive(Clone, Copy)]
struct Element {
    /// The tag byte that says what kind of value it is.
    tag: u8,
    /// Where its tag starts in the certificate's bytes.
    start: usize,
    /// Where its value starts.
    value: usize,
    /// Where its value ends,
    /// which is where the next element starts.
    end: usize,
}

/// What:
/// Reads one DER element at a byte offset.
/// Why:
/// Every value read in these tests comes from a certificate the test made itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function elementAt(bytes: Uint8Array, at: number): Element
/// ```
fn element_at(
    der: &[u8],
    at: usize,
) -> Element {
    let tag: u8 = der[at];
    let first_length: u8 = der[at + 1];
    let (length, value): (usize, usize) = if first_length < 0x80 {
        (usize::from(first_length), at + 2)
    } else {
        let count: usize = usize::from(first_length & 0x7f);
        let mut length: usize = 0;
        for offset in 0..count {
            length = (length << 8) | usize::from(der[at + 2 + offset]);
        }
        (length, at + 2 + count)
    };
    return Element {
        tag,
        start: at,
        value,
        end: value + length,
    };
}

/// What:
/// Reads the elements directly inside another element.
/// Why:
/// A certificate is a sequence of sequences and the fields are its children.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function childrenOf(bytes: Uint8Array, parent: Element): Element[]
/// ```
fn children_of(
    der: &[u8],
    parent: Element,
) -> Vec<Element> {
    let mut children: Vec<Element> = Vec::new();
    let mut at: usize = parent.value;
    while at < parent.end {
        let child: Element = element_at(der, at);
        at = child.end;
        children.push(child);
    }
    return children;
}

/// What:
/// Reads the fields of the signed part of a certificate.
/// Why:
/// The issuer and subject names and the extensions all sit there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tbsChildrenOf(bytes: Uint8Array): Element[]
/// ```
fn tbs_children_of(der: &[u8]) -> Vec<Element> {
    let outer: Element = element_at(der, 0);
    assert_eq!(outer.tag, SEQUENCE_TAG);
    let tbs: Element = children_of(der, outer)[0];
    assert_eq!(tbs.tag, SEQUENCE_TAG);
    return children_of(der, tbs);
}

/// What:
/// The full DER encoding of the issuer name of a certificate.
/// Why:
/// A site certificate must name the subject of its authority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function issuerOf(bytes: Uint8Array): Uint8Array
/// ```
fn issuer_of(der: &[u8]) -> &[u8] {
    let children: Vec<Element> = tbs_children_of(der);
    let start: usize = if children[0].tag == VERSION_TAG { 1 } else { 0 };
    let issuer: Element = children[start + 2];
    return &der[issuer.start..issuer.end];
}

/// What:
/// The full DER encoding of the subject name of a certificate.
/// Why:
/// The authority certificate must name itself as the issuer of its sites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subjectOf(bytes: Uint8Array): Uint8Array
/// ```
fn subject_of(der: &[u8]) -> &[u8] {
    let children: Vec<Element> = tbs_children_of(der);
    let start: usize = if children[0].tag == VERSION_TAG { 1 } else { 0 };
    let subject: Element = children[start + 4];
    return &der[subject.start..subject.end];
}

/// What:
/// The key identifier inside one extension of a certificate.
/// Why:
/// The authority's subject key identifier and a site certificate's authority key identifier must be the same bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyIdentifierInExtension(bytes: Uint8Array, oid: Uint8Array): Uint8Array
/// ```
fn key_identifier_in_extension(
    der: &[u8],
    wanted_oid: &[u8],
) -> Vec<u8> {
    let children: Vec<Element> = tbs_children_of(der);
    let holder: Element = *children
        .iter()
        .find(|child: &&Element| return child.tag == EXTENSIONS_TAG)
        .expect("has extensions");
    let extensions: Element = children_of(der, holder)[0];
    for extension in children_of(der, extensions) {
        let fields: Vec<Element> = children_of(der, extension);
        let oid: Element = fields[0];
        assert_eq!(oid.tag, OBJECT_IDENTIFIER_TAG);
        if &der[oid.value..oid.end] != wanted_oid {
            continue;
        }
        let value_field: Element = *fields
            .iter()
            .find(|field: &&Element| return field.tag == OCTET_STRING_TAG)
            .expect("has an extension value");
        let value: &[u8] = &der[value_field.value..value_field.end];
        let inside: Element = element_at(value, 0);
        if inside.tag == OCTET_STRING_TAG {
            return value[inside.value..inside.end].to_vec();
        }
        assert_eq!(inside.tag, SEQUENCE_TAG);
        for component in children_of(value, inside) {
            if component.tag == KEY_IDENTIFIER_TAG {
                return value[component.value..component.end].to_vec();
            }
        }
        panic!("the authority key identifier has no key identifier");
    }
    panic!("the extension is absent");
}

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
    let Ok(certificates) = SiteCertificates::from_text(&made_by.certificate, &made_by.key) else {
        return false;
    };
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

/// An authority certificate written before the issuer was rebuilt from its values
/// still signs accepted certificates and names the same authority.
#[test]
fn an_authority_certificate_from_before_keeps_working() {
    let authority = new_authority().expect("can be made");
    assert!(is_accepted(
        &authority,
        &authority,
        "api.github.com",
        "api.github.com"
    ));
    let certificates =
        SiteCertificates::from_text(&authority.certificate, &authority.key).expect("can be read");
    let made = certificates
        .for_site("api.github.com")
        .expect("can be made");
    let authority_der =
        CertificateDer::from_pem_slice(authority.certificate.as_bytes()).expect("is a certificate");
    let leaf_der: &[u8] = made.cert[0].as_ref();
    assert_eq!(
        issuer_of(leaf_der),
        subject_of(authority_der.as_ref()),
        "the site certificate names the authority"
    );
    let authority_identifier =
        key_identifier_in_extension(authority_der.as_ref(), SUBJECT_KEY_IDENTIFIER_OID);
    assert!(!authority_identifier.is_empty());
    assert_eq!(
        key_identifier_in_extension(leaf_der, AUTHORITY_KEY_IDENTIFIER_OID),
        authority_identifier,
        "the site certificate names the key of the authority"
    );
}

/// A damaged certificate file is refused.
#[test]
fn a_damaged_certificate_file_is_refused() {
    let authority = new_authority().expect("can be made");
    let not_a_certificate = "not a certificate";
    let not_der = "-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
    for damaged in [not_a_certificate, not_der] {
        assert!(
            SiteCertificates::from_text(damaged, &authority.key).is_err(),
            "{damaged}"
        );
    }
}

/// A certificate of another authority beside this authority's key is refused.
#[test]
fn a_foreign_certificate_file_is_refused() {
    let ours = new_authority().expect("can be made");
    let theirs = new_authority().expect("can be made");
    assert!(SiteCertificates::from_text(&theirs.certificate, &ours.key).is_err());
}
