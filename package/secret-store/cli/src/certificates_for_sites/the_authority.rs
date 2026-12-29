//! What:
//! The authority that signs the service's certificates,
//! and the certificate for one site.
//! Why:
//! It is made at the installation,
//! and each computer has a different one.
//! Only programs that are told to trust it do so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: node-forge or @peculiar/x509
//! ```

/// What:
/// The standard library's part for turning values into text.
/// Why:
/// What goes wrong here is told to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class has `toString()`.
/// ```
use std::fmt;

/// What:
/// A value that several owners share.
/// `Arc` counts its owners and goes away with the last one.
/// Its sibling `Rc` does the same within one thread.
/// Why:
/// Connections are handled on several threads at once,
/// and all of them use the same settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// The maker of certificates.
/// `rcgen` is the usual library for that in Rust.
/// `CertificateParams` is what will be in one,
/// `KeyPair` is a key with both halves,
/// `Issuer` is an authority that can sign,
/// `PublicKeyData` reads the public half of a key as bytes,
/// and the others are single details.
/// Why:
/// Nothing outside of this computer has to know these certificates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { X509CertificateGenerator } from '@peculiar/x509';
/// ```
use rcgen::{
    BasicConstraints,
    CertificateParams,
    DistinguishedName,
    DnType,
    ExtendedKeyUsagePurpose,
    IsCa,
    Issuer,
    KeyPair,
    KeyUsagePurpose,
    PublicKeyData,
};

/// What:
/// The library for secure connections.
/// `rustls` is the usual one written in Rust.
/// `ServerConfig` is what a server needs to know,
/// `aws_lc_rs` does the calculations,
/// `PrivateKeyDer` and `PrivatePkcs8KeyDer` are a key as bytes,
/// and `CertifiedKey`,
/// `SigningKey` and `SingleCertAndKey` are a certificate with its key.
/// Why:
/// Towards the program the service is the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSecureContext } from 'node:tls';
/// ```
use rustls::{
    RootCertStore,
    ServerConfig,
    crypto::aws_lc_rs,
    pki_types::{
        CertificateDer,
        PrivateKeyDer,
        PrivatePkcs8KeyDer,
        pem::PemObject,
    },
    sign::{
        CertifiedKey,
        SigningKey,
        SingleCertAndKey,
    },
};

/// What:
/// The time of day and lengths of time.
/// `time` is one of the two usual libraries for it in Rust,
/// and `rcgen` takes its values.
/// Why:
/// A certificate counts from one moment to another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.
/// ```
use time::{
    Duration,
    OffsetDateTime,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// Whoever has the key of the authority can pretend to be any site to these programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// The name in the certificate of the authority.
/// Why:
/// Someone who finds it in a list should see where it comes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME = 'secret, only for programs on this computer';
/// ```
const NAME: &str = "secret, only for programs on this computer";

/// What:
/// How long before now a certificate for a site begins to count,
/// and how long after now it stops.
/// Why:
/// It is made anew for each connection,
/// so a few days are plenty,
/// and a clock that was set back in between does no harm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE = days(1), AFTER = days(7);
/// ```
const BEFORE: Duration = Duration::days(1);

/// What:
/// How long a certificate for a site counts from now on.
/// Why:
/// No connection stays open for longer than that before a new one is made.
/// Browsers and some programs refuse certificates that count for years.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AFTER = days(7);
/// ```
const AFTER: Duration = Duration::days(7);

/// What:
/// A new authority as text.
/// Why:
/// The certificate is for everyone to read and the key only for the administrator,
/// so they go into two files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AuthorityText = { certificate: string; key: string };
/// ```
pub struct AuthorityText {
    /// What programs are told to trust.
    pub certificate: String,
    /// What signs in its name.
    pub key: Zeroizing<String>,
}

/// What:
/// Why a certificate could not be made.
/// Why:
/// It wraps the errors of two libraries in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CertificateProblem extends Error {}
/// ```
#[derive(Debug)]
pub enum CertificateProblem {
    /// The certificate itself could not be made or read.
    Making(
        /// What the library says.
        rcgen::Error,
    ),
    /// It could not be used for a connection.
    Using(
        /// What the library says.
        rustls::Error,
    ),
    /// The certificate file is not the certificate of the key beside it.
    Foreign,
}

/// What:
/// The words for such a problem.
/// Why:
/// It ends up in the answer to a program,
/// which usually shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl fmt::Display for CertificateProblem {
    /// Picks the sentence.
    fn fmt(
        &self,
        out: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            CertificateProblem::Making(cause) => write!(out, "cannot make a certificate: {cause}"),
            CertificateProblem::Using(cause) => write!(out, "cannot use a certificate: {cause}"),
            CertificateProblem::Foreign => write!(
                out,
                "the certificate and the key belong to different authorities"
            ),
        };
    }
}

/// What:
/// Marks the type as an error.
/// Why:
/// Code that passes on any kind of error can then pass on this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CertificateProblem extends Error {}
/// ```
impl std::error::Error for CertificateProblem {}

/// What:
/// Turns an error of `rcgen` into one of ours.
/// Why:
/// With this,
/// a `?` behind a call to that library is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (cause) { throw new CertificateProblem(cause); }
/// ```
impl From<rcgen::Error> for CertificateProblem {
    /// Wraps it.
    fn from(cause: rcgen::Error) -> CertificateProblem {
        return CertificateProblem::Making(cause);
    }
}

/// What:
/// Turns an error of `rustls` into one of ours.
/// Why:
/// With this,
/// a `?` behind a call to that library is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// catch (cause) { throw new CertificateProblem(cause); }
/// ```
impl From<rustls::Error> for CertificateProblem {
    /// Wraps it.
    fn from(cause: rustls::Error) -> CertificateProblem {
        return CertificateProblem::Using(cause);
    }
}

/// What:
/// Makes a new authority.
/// It may sign certificates for sites and nothing else,
/// not even another authority.
/// Why:
/// The installation calls it once.
/// The certificate has no real end,
/// because it goes away when the program is uninstalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newAuthority(): AuthorityText
/// ```
pub fn new_authority() -> Result<AuthorityText, CertificateProblem> {
    let details: CertificateParams = authority_details()?;
    let key: KeyPair = KeyPair::generate()?;
    return Ok(AuthorityText {
        certificate: details.self_signed(&key)?.pem(),
        key: Zeroizing::new(key.serialize_pem()),
    });
}

/// What:
/// The details every certificate of this authority carries.
/// Why:
/// The authority is made once at the installation,
/// and each start of the service builds the same authority again from the key,
/// without reading the certificate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function authorityDetails(): CertificateParams
/// ```
fn authority_details() -> Result<CertificateParams, rcgen::Error> {
    let mut details: CertificateParams = CertificateParams::new(Vec::<String>::new())?;
    details.distinguished_name = DistinguishedName::new();
    details.distinguished_name.push(DnType::CommonName, NAME);
    details.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    // Python refuses an authority that does not say this about itself.
    details.key_usages = vec![KeyUsagePurpose::KeyCertSign];
    return Ok(details);
}

/// What:
/// Refuses a certificate file that cannot be read,
/// or that is not the certificate of the key beside it.
/// Why:
/// A damaged or foreign file must not turn into a working authority
/// because the new issuer is built from its own values and the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAuthorityCertificate(certificate: string, key: KeyPair): void
/// ```
fn check_authority_certificate(
    certificate: &str,
    key: &KeyPair,
) -> Result<(), CertificateProblem> {
    let certificate_der: CertificateDer<'static> =
        CertificateDer::from_pem_slice(certificate.as_bytes())
            .map_err(unreadable_certificate)?;
    let mut roots: RootCertStore = RootCertStore::empty();
    roots
        .add(certificate_der)
        .map_err(unreadable_certificate)?;
    let Some(anchor) = roots.roots.first() else {
        return Err(CertificateProblem::Making(
            rcgen::Error::CouldNotParseCertificate,
        ));
    };
    let certificate_key: &[u8] = anchor.subject_public_key_info.as_ref();
    let key_bytes: Vec<u8> = key.subject_public_key_info();
    let key_contents: &[u8] = der_sequence_contents(&key_bytes);
    if certificate_key != key_contents {
        return Err(CertificateProblem::Foreign);
    }
    return Ok(());
}

/// What:
/// Turns a failure to read a certificate into the problem of an unreadable certificate.
/// Why:
/// Both certificate readers report the same sentence to a person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unreadableCertificate(_cause: unknown): CertificateProblem
/// ```
fn unreadable_certificate<Cause>(_cause: Cause) -> CertificateProblem {
    return CertificateProblem::Making(rcgen::Error::CouldNotParseCertificate);
}

/// What:
/// The bytes inside a DER sequence:
/// what follows its tag and length.
/// Why:
/// A trust anchor's public key is the sequence's contents,
/// while the key pair's is the whole sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function derSequenceContents(bytes: Uint8Array): Uint8Array
/// ```
fn der_sequence_contents(der: &[u8]) -> &[u8] {
    let first_length: u8 = der[1];
    let (content, length): (usize, usize) = if first_length < 0x80 {
        (2, usize::from(first_length))
    } else {
        let count: usize = usize::from(first_length & 0x7f);
        let mut length: usize = 0;
        for offset in 0..count {
            length = (length << 8) | usize::from(der[2 + offset]);
        }
        (2 + count, length)
    };
    return &der[content..content + length];
}

/// What:
/// Makes certificates for sites.
/// `dyn SigningKey` is any kind of key that can sign,
/// and which one it is shows only while the program runs.
/// Why:
/// All of them share one key that exists only in memory.
/// Making a key takes longer than signing with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SiteCertificates { #issuer; #siteKey; #signer; }
/// ```
pub struct SiteCertificates {
    /// The authority.
    issuer: Issuer<'static, KeyPair>,
    /// The key of every certificate for a site.
    site_key: KeyPair,
    /// The same key in the form that connections use.
    signer: Arc<dyn SigningKey>,
}

/// What:
/// Reading the authority and making certificates with it.
/// Why:
/// The service does the first once and the second for each connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SiteCertificates { /* ... */ }
/// ```
impl SiteCertificates {
    /// What:
    /// Reads the authority from the text of its two files.
    /// Why:
    /// A new key for the sites is made each time the service starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(certificate: string, key: string)
    /// ```
    pub fn from_text(
        certificate: &str,
        key: &str,
    ) -> Result<SiteCertificates, CertificateProblem> {
        let authority_key: KeyPair = KeyPair::from_pem(key)?;
        check_authority_certificate(certificate, &authority_key)?;
        let details: CertificateParams = authority_details()?;
        let issuer: Issuer<'static, KeyPair> = Issuer::new(details, authority_key);
        let site_key: KeyPair = KeyPair::generate()?;
        let as_bytes: PrivateKeyDer<'static> =
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(site_key.serialize_der()));
        return Ok(SiteCertificates {
            issuer,
            signer: aws_lc_rs::sign::any_supported_type(&as_bytes)?,
            site_key,
        });
    }

    /// What:
    /// Makes the certificate for one site.
    /// The name can also be a number such as `127.0.0.1`.
    /// Why:
    /// The caller has made sure that the rules name this site.
    /// No other site ever gets one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forSite(name: string): CertifiedKey
    /// ```
    pub fn for_site(
        &self,
        name: &str,
    ) -> Result<CertifiedKey, CertificateProblem> {
        let mut details: CertificateParams = CertificateParams::new(vec![name.to_owned()])?;
        let now: OffsetDateTime = OffsetDateTime::now_utc();
        details.not_before = now - BEFORE;
        details.not_after = now + AFTER;
        details.distinguished_name = DistinguishedName::new();
        details.key_usages = vec![KeyUsagePurpose::DigitalSignature];
        details.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        // Python refuses a certificate that does not name the key of its authority.
        details.use_authority_key_identifier_extension = true;
        let signed: rcgen::Certificate = details.signed_by(&self.site_key, &self.issuer)?;
        return Ok(CertifiedKey::new(
            vec![signed.der().clone()],
            Arc::clone(&self.signer),
        ));
    }

    /// What:
    /// Everything a connection needs to be this site.
    /// `versions` are the versions of HTTP that are offered,
    /// with the best one first.
    /// Why:
    /// The program picks one of them,
    /// and the service then speaks it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// settingsFor(name: string, versions: string[]): SecureContextOptions
    /// ```
    pub fn settings_for(
        &self,
        name: &str,
        versions: &[&[u8]],
    ) -> Result<ServerConfig, CertificateProblem> {
        let certificate: SingleCertAndKey = SingleCertAndKey::from(self.for_site(name)?);
        let mut settings: ServerConfig =
            ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
                .with_safe_default_protocol_versions()?
                .with_no_client_auth()
                .with_cert_resolver(Arc::new(certificate));
        for version in versions {
            settings.alpn_protocols.push(version.to_vec());
        }
        return Ok(settings);
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the_authority.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_authority_tests.rs"]
mod tests;
