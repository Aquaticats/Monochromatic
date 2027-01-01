//! What:
//! Writing certificates as text.
//! Why:
//! A program that cannot read the list trusts nobody at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('certificates on disk', () => {});
//! ```

/// What:
/// Certificates as bytes and reading them from text.
/// Why:
/// What was written is read again by another library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new X509Certificate(text)`.
/// ```
use rustls::pki_types::{
    CertificateDer,
    pem::PemObject,
};

/// What:
/// The function under test.
/// Why:
/// The test writes a certificate with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asText } from './certificates_on_disk.ts';
/// ```
use super::as_text;

/// A certificate of any length comes out of the text as it went in.
#[test]
fn a_certificate_survives_as_text() {
    for length in [1, 47, 48, 49, 96, 1000] {
        let bytes: Vec<u8> = (0..length)
            .map(|number: usize| return number.to_le_bytes()[0])
            .collect();
        let text: String = as_text(&CertificateDer::from(bytes.clone()));
        let read = CertificateDer::from_pem_slice(text.as_bytes()).expect("can be read");
        assert_eq!(read.as_ref(), bytes.as_slice(), "{length}");
    }
}
