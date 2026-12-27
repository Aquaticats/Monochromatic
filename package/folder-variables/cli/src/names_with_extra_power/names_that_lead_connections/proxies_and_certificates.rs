//! What:
//! Names whose values send connections through a proxy or change the certificate list.
//! Why:
//! The list is split in two files so each stays under the line limit,
//! and each name carries what it does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const LISTED: ListedName[] = [];
//! ```

/// Import the entry type and its makers.
/// What:
/// `Door`,
/// `ListedName` and `exact` build the rows of the list.
/// Why:
/// Every row states what the variable does and which door it opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Door, ListedName, exact } from './mod';
/// ```
use crate::names_with_extra_power::{
    Door,
    ListedName,
    exact,
};

/// What a proxy variable does.
const PROXY: &str = "programs send their connections through the address named by it";
/// What a certificate list does.
const CERTIFICATE: &str = "programs trust the certificates in the file named by it";

/// What:
/// Every name that can lead a connection elsewhere,
/// with what each does.
/// Why:
/// The list comes from the manuals of common tools and clouds:
/// curl,
/// OpenSSL,
/// Node.js,
/// Python,
/// pip,
/// npm,
/// Cargo,
/// Git,
/// AWS,
/// Google Cloud,
/// Azure,
/// Docker and Podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LISTED: ListedName[] = [];
/// ```
pub const LISTED: &[ListedName] = &[
    exact("HTTP_PROXY", PROXY, Door::Connection),
    exact("HTTPS_PROXY", PROXY, Door::Connection),
    exact("ALL_PROXY", PROXY, Door::Connection),
    exact("FTP_PROXY", PROXY, Door::Connection),
    exact(
        "NO_PROXY",
        "programs skip the proxy for the sites named by it",
        Door::Connection,
    ),
    exact("http_proxy", PROXY, Door::Connection),
    exact("https_proxy", PROXY, Door::Connection),
    exact("all_proxy", PROXY, Door::Connection),
    exact("ftp_proxy", PROXY, Door::Connection),
    exact(
        "no_proxy",
        "programs skip the proxy for the sites named by it",
        Door::Connection,
    ),
    exact("SSL_CERT_FILE", CERTIFICATE, Door::Connection),
    exact(
        "SSL_CERT_DIR",
        "programs trust the certificate folders named by it",
        Door::Connection,
    ),
    exact("CURL_CA_BUNDLE", CERTIFICATE, Door::Connection),
    exact(
        "CURL_CA_PATH",
        "curl trusts the certificate folders named by it",
        Door::Connection,
    ),
    exact(
        "CURL_HOME",
        "curl reads its configuration from this folder",
        Door::Connection,
    ),
    exact("REQUESTS_CA_BUNDLE", CERTIFICATE, Door::Connection),
    exact("GIT_SSL_CAINFO", CERTIFICATE, Door::Connection),
    exact(
        "GIT_SSL_CAPATH",
        "git trusts the certificate folders named by it",
        Door::Connection,
    ),
    exact(
        "GIT_SSL_NO_VERIFY",
        "git stops checking certificates",
        Door::Connection,
    ),
    exact("AWS_CA_BUNDLE", CERTIFICATE, Door::Connection),
    exact("CARGO_HTTP_CAINFO", CERTIFICATE, Door::Connection),
    exact(
        "CARGO_HTTP_CHECK_REVOKE",
        "Cargo changes whether it checks certificate revocation",
        Door::Connection,
    ),
    exact("NODE_EXTRA_CA_CERTS", CERTIFICATE, Door::Connection),
    exact(
        "NODE_TLS_REJECT_UNAUTHORIZED",
        "Node.js stops checking certificates",
        Door::Connection,
    ),
    exact(
        "NODE_USE_ENV_PROXY",
        "Node.js reads the proxy variables of this list",
        Door::Connection,
    ),
    exact("NPM_CONFIG_CAFILE", CERTIFICATE, Door::Connection),
    exact(
        "NPM_CONFIG_STRICT_SSL",
        "npm changes whether it checks certificates",
        Door::Connection,
    ),
    exact("PIP_CERT", CERTIFICATE, Door::Connection),
    exact(
        "PIP_CLIENT_CERT",
        "pip sends the client certificate named by it",
        Door::Connection,
    ),
    exact(
        "PIP_TRUSTED_HOST",
        "pip trusts the host named by it without certificates",
        Door::Connection,
    ),
    exact(
        "CLOUDSDK_CORE_CUSTOM_CA_CERTS_FILE",
        CERTIFICATE,
        Door::Connection,
    ),
    exact("DENO_CERT", CERTIFICATE, Door::Connection),
    exact(
        "DENO_TLS_CA_STORE",
        "Deno chooses which certificate store it trusts",
        Door::Connection,
    ),
    exact(
        "SSLKEYLOGFILE",
        "a TLS program writes its session keys to this file",
        Door::Connection,
    ),
];
