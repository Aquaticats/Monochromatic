//! What:
//! Variables whose values lead a connection to another place or change who it trusts.
//! Why:
//! A downloaded project could have a key or a certificate check sent to itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const LISTED: ListedName[] = [];
//! ```

/// Import the entry type and its makers.
use crate::names_with_extra_power::{
    Door,
    ListedName,
    exact,
    prefix,
    suffix,
};

/// What a proxy variable does.
const PROXY: &str = "programs send their connections through the address named by it";
/// What a certificate list does.
const CERTIFICATE: &str = "programs trust the certificates in the file named by it";
/// What a registry or index does.
const REGISTRY: &str = "a package manager fetches packages from the registry or index named by it";
/// What git configuration does.
const GIT_CONFIG: &str = "git reads configuration that can change its server, proxy or certificate";
/// What a cloud endpoint does.
const ENDPOINT: &str = "a cloud tool sends its requests to the address named by it";
/// What an emulator host does.
const EMULATOR: &str = "a cloud tool sends its requests to the emulator named by it";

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
    exact("NPM_CONFIG_REGISTRY", REGISTRY, Door::Connection),
    exact("npm_config_registry", REGISTRY, Door::Connection),
    prefix(
        "NPM_CONFIG_",
        "npm reads configuration that can change its registry, proxy or certificate",
        Door::Connection,
    ),
    prefix(
        "npm_config_",
        "npm reads configuration that can change its registry, proxy or certificate",
        Door::Connection,
    ),
    exact("PIP_INDEX_URL", REGISTRY, Door::Connection),
    exact("PIP_EXTRA_INDEX_URL", REGISTRY, Door::Connection),
    exact(
        "PIP_CONFIG_FILE",
        "pip reads configuration from it that can change its registry or proxy",
        Door::Connection,
    ),
    exact("PIP_PROXY", PROXY, Door::Connection),
    exact("CARGO_REGISTRY_DEFAULT", REGISTRY, Door::Connection),
    exact("CARGO_REGISTRY_INDEX", REGISTRY, Door::Connection),
    exact("CARGO_HTTP_PROXY", PROXY, Door::Connection),
    prefix(
        "CARGO_REGISTRIES_",
        "Cargo fetches the registry named by it from the place it configures",
        Door::Connection,
    ),
    prefix(
        "CARGO_SOURCE_",
        "Cargo replaces a source with the one it names",
        Door::Connection,
    ),
    exact(
        "RUSTUP_DIST_SERVER",
        "rustup downloads toolchains from the server named by it",
        Door::Connection,
    ),
    exact(
        "RUSTUP_UPDATE_ROOT",
        "rustup downloads updates from the address named by it",
        Door::Connection,
    ),
    exact(
        "GOPROXY",
        "Go fetches modules from the proxy named by it",
        Door::Connection,
    ),
    exact(
        "GOSUMDB",
        "Go checks module sums with the server named by it",
        Door::Connection,
    ),
    exact(
        "GONOPROXY",
        "Go fetches the modules named by it without its proxy",
        Door::Connection,
    ),
    exact(
        "GONOSUMDB",
        "Go skips the sum server for the modules named by it",
        Door::Connection,
    ),
    exact("GIT_CONFIG_GLOBAL", GIT_CONFIG, Door::Connection),
    exact("GIT_CONFIG_SYSTEM", GIT_CONFIG, Door::Connection),
    exact("GIT_CONFIG_NOSYSTEM", GIT_CONFIG, Door::Connection),
    exact("GIT_CONFIG_COUNT", GIT_CONFIG, Door::Connection),
    exact("GIT_CONFIG_PARAMETERS", GIT_CONFIG, Door::Connection),
    prefix("GIT_CONFIG_", GIT_CONFIG, Door::Connection),
    exact("AWS_ENDPOINT_URL", ENDPOINT, Door::Connection),
    prefix("AWS_ENDPOINT_URL_", ENDPOINT, Door::Connection),
    exact(
        "AWS_CONFIG_FILE",
        "AWS tools read configuration from it that can change endpoints",
        Door::Connection,
    ),
    exact(
        "AWS_SHARED_CREDENTIALS_FILE",
        "AWS tools read credentials from it",
        Door::Connection,
    ),
    exact(
        "AWS_METADATA_SERVICE_ENDPOINT",
        "AWS tools ask this address for instance credentials",
        Door::Connection,
    ),
    exact(
        "AWS_EC2_METADATA_SERVICE_ENDPOINT",
        "AWS tools ask this address for instance credentials",
        Door::Connection,
    ),
    exact(
        "AWS_CONTAINER_CREDENTIALS_FULL_URI",
        "AWS tools ask this address for container credentials",
        Door::Connection,
    ),
    exact(
        "AWS_CONTAINER_CREDENTIALS_RELATIVE_URI",
        "AWS tools ask the container service for credentials",
        Door::Connection,
    ),
    exact(
        "AWS_WEB_IDENTITY_TOKEN_FILE",
        "AWS tools read a token from this file",
        Door::Connection,
    ),
    prefix(
        "CLOUDSDK_API_ENDPOINT_OVERRIDES_",
        ENDPOINT,
        Door::Connection,
    ),
    exact(
        "CLOUDSDK_CORE_UNIVERSE_DOMAIN",
        "Google Cloud tools send requests to the domain named by it",
        Door::Connection,
    ),
    exact(
        "GCE_METADATA_HOST",
        "Google Cloud tools ask this host for instance credentials",
        Door::Connection,
    ),
    exact(
        "GCE_METADATA_IP",
        "Google Cloud tools ask this address for instance credentials",
        Door::Connection,
    ),
    exact("STORAGE_EMULATOR_HOST", EMULATOR, Door::Connection),
    exact("PUBSUB_EMULATOR_HOST", EMULATOR, Door::Connection),
    exact("BIGTABLE_EMULATOR_HOST", EMULATOR, Door::Connection),
    exact("FIRESTORE_EMULATOR_HOST", EMULATOR, Door::Connection),
    exact("DATASTORE_EMULATOR_HOST", EMULATOR, Door::Connection),
    exact("SPANNER_EMULATOR_HOST", EMULATOR, Door::Connection),
    exact(
        "AZURE_AUTHORITY_HOST",
        "Azure tools ask this host for sign-in",
        Door::Connection,
    ),
    exact(
        "DOCKER_HOST",
        "the Docker client connects to the address named by it",
        Door::Connection,
    ),
    exact(
        "DOCKER_CONTEXT",
        "the Docker client uses the context named by it",
        Door::Connection,
    ),
    exact(
        "DOCKER_CONFIG",
        "the Docker client reads configuration from this folder",
        Door::Connection,
    ),
    exact(
        "CONTAINER_HOST",
        "Podman connects to the address named by it",
        Door::Connection,
    ),
    exact(
        "CONTAINERS_CONF",
        "Podman reads configuration from it that can change hosts",
        Door::Connection,
    ),
    exact(
        "CONTAINERS_REGISTRIES_CONF",
        "Podman reads registries from it",
        Door::Connection,
    ),
    exact(
        "REGISTRY_AUTH_FILE",
        "Podman reads registry credentials from it",
        Door::Connection,
    ),
    exact(
        "SSH_AUTH_SOCK",
        "ssh asks the agent at this socket to sign in",
        Door::Connection,
    ),
    exact(
        "WGETRC",
        "wget reads configuration from it that can change its proxy or certificate",
        Door::Connection,
    ),
    exact(
        "GH_HOST",
        "the GitHub CLI sends its requests to the host named by it",
        Door::Connection,
    ),
    suffix("_ENDPOINT_URL", ENDPOINT, Door::Connection),
    suffix(
        "_BASE_URL",
        "a program sends its requests to the address named by it",
        Door::Connection,
    ),
    suffix(
        "_API_URL",
        "a program sends its requests to the address named by it",
        Door::Connection,
    ),
    suffix(
        "_HOST",
        "a program sends its requests to the host named by it",
        Door::Connection,
    ),
    suffix(
        "_PROXY",
        "programs send their connections through the address named by it",
        Door::Connection,
    ),
    suffix(
        "_CA_BUNDLE",
        "programs trust the certificates in the file named by it",
        Door::Connection,
    ),
];
