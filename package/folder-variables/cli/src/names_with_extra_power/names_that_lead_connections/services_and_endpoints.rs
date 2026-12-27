//! What:
//! Names whose values change a package registry,
//! git configuration,
//! cloud endpoint or emulator host.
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
/// `ListedName`,
/// `exact`,
/// `prefix` and `suffix` build the rows of the list.
/// Why:
/// Every row states what the variable does and which door it opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Door, ListedName, exact, prefix, suffix } from './mod';
/// ```
use crate::names_with_extra_power::{
    Door,
    ListedName,
    exact,
    prefix,
    suffix,
};
/// What a proxy variable does.
const PROXY: &str = "programs send their connections through the address named by it";
/// What a registry or index does.
const REGISTRY: &str = "a package manager fetches packages from the registry or index named by it";
/// What git configuration does.
const GIT_CONFIG: &str = "git reads configuration that can change its server, proxy or certificate";
/// What a cloud endpoint does.
const ENDPOINT: &str = "a cloud tool sends its requests to the address named by it";
/// What an emulator host does.
const EMULATOR: &str = "a cloud tool sends its requests to the emulator named by it";

/// What:
/// Every name that can change a registry,
/// git configuration,
/// cloud endpoint or emulator host,
/// with what each does.
/// Why:
/// The list comes from the manuals of pip,
/// npm,
/// Cargo,
/// git,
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
