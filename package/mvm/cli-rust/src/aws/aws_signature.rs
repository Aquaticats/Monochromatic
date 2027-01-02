//! What:
//!     Signs one Amazon request with AWS Signature Version 4,
//!     with the headers and canonical request `aws4fetch` produces for today's program.
//! Why:
//!     The listing's direct HTTPS reads must carry the same signature Amazon accepts from today's program,
//!     and the published Amazon examples must still sign to their documented values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/aws-request-signed-fetch.ts and aws4fetch's AwsV4Signer
//! ```

/// Import HMAC-SHA256 for the signing key and the final signature.
use hmac::{
    Hmac,
    KeyInit as _,
    Mac,
};

/// Import one SHA-256 digest and the trait that starts one.
use sha2::{
    Digest,
    Sha256,
};

/// The algorithm name every SigV4 Authorization header begins with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALGORITHM = 'AWS4-HMAC-SHA256';
/// ```
const ALGORITHM: &str = "AWS4-HMAC-SHA256";

/// The end of a credential scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_KIND = 'aws4_request';
/// ```
const REQUEST_KIND: &str = "aws4_request";

/// Header name carrying the request moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATE_HEADER = 'x-amz-date';
/// ```
const DATE_HEADER: &str = "x-amz-date";

/// The host header's signing name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_HEADER = 'host';
/// ```
const HOST_HEADER: &str = "host";

/// Everything one signature is calculated over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SigningInput = { method: string; path: string; query: string; headers: [string, string][]; body: string; datetime: string; region: string; service: string; accessKeyId: string; secretAccessKey: string };
/// ```
pub(crate) struct SigningInput<'a> {
    /// Upper-case HTTP method,
    /// such as `POST`.
    pub(crate) method: &'a str,
    /// Request path as Amazon signs it.
    pub(crate) path: &'a str,
    /// Canonical query string without its leading question mark.
    pub(crate) query: &'a str,
    /// Header pairs that take part in the signature,
    /// without `x-amz-date`.
    pub(crate) headers: &'a [(String, String)],
    /// Request body text.
    pub(crate) body: &'a str,
    /// Moment in Amazon's `YYYYMMDDTHHMMSSZ` form.
    pub(crate) datetime: &'a str,
    /// Region of the credential scope.
    pub(crate) region: &'a str,
    /// Service of the credential scope.
    pub(crate) service: &'a str,
    /// Access key id in the Authorization header.
    pub(crate) access_key_id: &'a str,
    /// Secret access key that derives the signing key.
    pub(crate) secret_access_key: &'a str,
}

/// What one signature answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SignedRequest = { authorization: string; headers: [string, string][] };
/// ```
pub(crate) struct SignedRequest {
    /// Authorization header value Amazon verifies.
    pub(crate) authorization: String,
    /// Sorted lower-case headers covered by the signature,
    /// including `x-amz-date`.
    pub(crate) signed_headers: Vec<(String, String)>,
}

/// Lower-case a header name and collapse its value's whitespace runs as `aws4fetch` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const headerValue = (value: string) => value.trim().replace(/\s+/g, ' ');
/// ```
fn normalize_header_value(value: &str) -> String {
    let mut out: String = String::new();
    let mut pending_space: bool = false;
    for character in value.trim().chars() {
        if character.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() {
            out.push(' ');
        }
        pending_space = false;
        out.push(character);
    }
    return out;
}

/// Hex-encode one byte slice with lower-case digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hex = (bytes: Uint8Array) => [...bytes].map(b => b.toString(16).padStart(2, '0')).join('');
/// ```
fn hex_of(bytes: &[u8]) -> String {
    let mut out: String = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(format!("{byte:02x}").as_str());
    }
    return out;
}

/// Hash one text with SHA-256 and answer its lower-case hex digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sha256Hex = (text: string) => createHash('sha256').update(text).digest('hex');
/// ```
fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    return hex_of(digest.as_slice());
}

/// Calculate one HMAC-SHA256 and answer its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hmac = (key: Uint8Array | string, text: string) => crypto.subtle.sign('HMAC', key, text);
/// ```
fn hmac_sha256(
    key: &[u8],
    text: &str,
) -> Vec<u8> {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key).expect("HMAC accepts every key length for SHA-256");
    mac.update(text.as_bytes());
    return mac.finalize().into_bytes().to_vec();
}

/// Derive the signing key and answer the final signature's hex digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signature = (secret, date, region, service, stringToSign) => hex(hmac(signingKey(secret, date, region, service), stringToSign));
/// ```
fn signature_of(
    secret_access_key: &str,
    date: &str,
    region: &str,
    service: &str,
    string_to_sign: &str,
) -> String {
    let secret_prefix: String = format!("AWS4{secret_access_key}");
    let date_key: Vec<u8> = hmac_sha256(secret_prefix.as_bytes(), date);
    let region_key: Vec<u8> = hmac_sha256(date_key.as_slice(), region);
    let service_key: Vec<u8> = hmac_sha256(region_key.as_slice(), service);
    let signing_key: Vec<u8> = hmac_sha256(service_key.as_slice(), REQUEST_KIND);
    let signature: Vec<u8> = hmac_sha256(signing_key.as_slice(), string_to_sign);
    return hex_of(signature.as_slice());
}

/// Sign one request and answer its Authorization header and signed headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signRequest(input: SigningInput): SignedRequest { ... }
/// ```
pub(crate) fn sign_request(input: &SigningInput<'_>) -> SignedRequest {
    // What: the lower-case headers that take part, with `x-amz-date` added.
    // Why:  Amazon signs a sorted set of headers and requires the date header in it.
    let mut headers: Vec<(String, String)> = Vec::with_capacity(input.headers.len() + 1);
    headers.push((String::from(DATE_HEADER), input.datetime.to_owned()));
    for (name, value) in input.headers {
        headers.push((
            name.to_ascii_lowercase(),
            normalize_header_value(value.as_str()),
        ));
    }
    headers.sort_by(|left, right| {
        return left.0.cmp(&right.0);
    });
    // What: the sorted header names joined by semicolons.
    // Why:  both the canonical request and the Authorization header name this list.
    let signed_names: Vec<String> = headers
        .iter()
        .map(|header| {
            return header.0.clone();
        })
        .collect();
    let signed_headers_text: String = signed_names.join(";");
    // What: one `name:value` line per signed header.
    // Why:  the canonical headers block is those lines in the same sorted order.
    let canonical_headers: String = headers
        .iter()
        .map(|header| {
            return format!("{}:{}", header.0, header.1);
        })
        .collect::<Vec<String>>()
        .join("\n");
    // What: the request body's SHA-256 hex digest.
    // Why:  Amazon includes the payload hash in the canonical request.
    let body_hash: String = sha256_hex(input.body);
    // What: the canonical request text.
    // Why:  its digest is the last line of the string to sign.
    let canonical_request: String = format!(
        "{}\n{}\n{}\n{canonical_headers}\n\n{signed_headers_text}\n{body_hash}",
        input.method.to_ascii_uppercase(),
        input.path,
        input.query
    );
    // What: the date part used to derive the signing key.
    // Why:  the scope's first field is the first eight digits of the request moment.
    let date: &str = input.datetime.get(..8).unwrap_or(input.datetime);
    // What: the credential scope text.
    // Why:  it appears in both the string to sign and the Credential field.
    let credential_scope: String =
        format!("{date}/{}/{}/{REQUEST_KIND}", input.region, input.service);
    // What: the string to sign.
    // Why:  the signing key HMAC covers this text.
    let string_to_sign: String = format!(
        "{ALGORITHM}\n{}\n{credential_scope}\n{}",
        input.datetime,
        sha256_hex(canonical_request.as_str())
    );
    // What: the final signature hex digest.
    // Why:  Amazon checks it against the key derived from the secret access key.
    let signature: String = signature_of(
        input.secret_access_key,
        date,
        input.region,
        input.service,
        string_to_sign.as_str(),
    );
    // What: the Authorization header value.
    // Why:  it names the credential scope, the signed headers and the signature.
    let authorization: String = format!(
        "{ALGORITHM} Credential={}/{credential_scope}, SignedHeaders={signed_headers_text}, Signature={signature}",
        input.access_key_id
    );
    return SignedRequest {
        authorization,
        signed_headers: headers,
    };
}

/// Remove host from a signed header list before sending it as request headers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentHeaders = (signed: [string, string][]) => signed.filter(([name]) => name !== 'host');
/// ```
pub(crate) fn headers_to_send(signed_headers: &[(String, String)]) -> Vec<(String, String)> {
    let mut kept: Vec<(String, String)> = Vec::new();
    for (name, value) in signed_headers {
        if name == HOST_HEADER {
            continue;
        }
        kept.push((name.clone(), value.clone()));
    }
    return kept;
}

/// Unit tests of the signer against Amazon's published example and `aws4fetch`.
#[cfg(test)]
#[path = "aws_signature_tests.rs"]
mod tests;
