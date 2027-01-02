//! What:
//!     The identity,
//!     cache key and delivery names of the programs the dev-tools recipe compiles (Git and OpenSSH).
//! Why:
//!     The key binds the target image base,
//!     the program name,
//!     its release,
//!     the source archive address and digest,
//!     the lines that build it and the build recipe version,
//!     so a change to any of them asks for another archive
//!     and an archive built for one base is never delivered to another.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-compiled-program-key.ts
//! ```

/// What:
///     The shared lower-case SHA-256 text helper.
/// Why:
///     The compiled-program key hashes its JSON text with the one helper the crate uses,
///     so the digest matches Node's `createHash('sha256')` and no second SHA-256-as-text writer exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use crate::sha256_text::sha256_hex_of_parts;

/// What:
///     The recipe systems,
///     Ubuntu and CachyOS.
/// Why:
///     The base word and the system word each come from the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DevToolsSystem } from './dev-tools-recipe-systems.ts';
/// ```
use super::systems_the_recipe_prepares::DevToolsSystem;

/// What:
///     The environment variable naming a JSON array command that builds one compiled program,
///     for tests.
/// Why:
///     The caller reads the variable and matches the name with this constant;
///     this folder reads no environment variable itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMPILED_PROGRAM_BUILDER_ENV = 'MVM_DEV_TOOLS_COMPILED_BUILDER';
/// ```
pub const COMPILED_PROGRAM_BUILDER_ENV: &str = "MVM_DEV_TOOLS_COMPILED_BUILDER";

/// What:
///     The version of the remote build recipe,
///     part of each cache key so a changed build recipe makes a fresh archive.
/// Why:
///     Both the key's JSON and the recipe manifest carry this version,
///     so one changed build asks for a new archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMPILED_PROGRAM_BUILD_VERSION = 1;
/// ```
pub const COMPILED_PROGRAM_BUILD_VERSION: u32 = 1;

/// What:
///     The folder inside a baked image where the recipe reads the finished archives.
/// Why:
///     The image copy lines and the recipe install lines name this one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMPILED_PROGRAM_GUEST_DIR = '/root/mvm-dev-tools-compiled';
/// ```
pub const COMPILED_PROGRAM_GUEST_DIR: &str = "/root/mvm-dev-tools-compiled";

/// What:
///     One program the dev-tools recipe compiles,
///     either Git or OpenSSH.
///     The sibling a reader might expect is a plain `&str`,
///     which would let a misspelt program reach the delivery names.
/// Why:
///     The archive path and delivery file names differ by program,
///     and an enum makes the compiler refuse a program none compiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type CompiledProgramName = 'git' | 'openssh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompiledProgramName {
    /// Git,
    /// compiled from its source release.
    Git,
    /// OpenSSH,
    /// compiled from its source release.
    OpenSsh,
}

/// The word and archive path of each compiled program,
/// decided in the one place the recipe's texts read them.
impl CompiledProgramName {
    // What:     The lower-case word the TypeScript program uses for this
    //           program, `git` or `openssh`.
    // Why:      Cache keys and delivery file lists spell the program name this
    //           way, so one method decides it.
    //
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// program; // 'git' | 'openssh'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            CompiledProgramName::Git => "git",
            CompiledProgramName::OpenSsh => "openssh",
        };
    }

    // What:     The guest path inside the build container for this program's
    //           finished archive.
    // Why:      The build script and the cached program record both need the
    //           archive path of the program being built.
    //
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// COMPILED_PROGRAMS[program].archivePath
    /// ```
    pub fn archive_path(self) -> &'static str {
        return match self {
            CompiledProgramName::Git => "/root/mvm-compiled-git.tar.gz",
            CompiledProgramName::OpenSsh => "/root/mvm-compiled-openssh.tar.gz",
        };
    }
}

/// What:
///     The names of the finished archive and its checksum for one program,
///     on this host,
///     inside a Podman build context and inside a cloud-init seed ISO.
/// Why:
///     The deliveries copy the files under these names,
///     and the guest reads them from the same mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeliveryFile = {
///   archiveName: string;
///   checksumName: string;
///   isoArchiveName: string;
///   isoChecksumName: string;
///   program: CompiledProgramName;
/// };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompiledProgramDeliveryFile {
    /// The archive name on this host and in the Podman build context.
    pub archive_name: &'static str,
    /// The checksum name on this host and in the Podman build context.
    pub checksum_name: &'static str,
    /// The archive name on a cloud-init seed ISO.
    pub iso_archive_name: &'static str,
    /// The checksum name on a cloud-init seed ISO.
    pub iso_checksum_name: &'static str,
    /// The program the archive carries.
    pub program: CompiledProgramName,
}

/// What:
///     The delivery file names for Git and OpenSSH.
/// Why:
///     Every image delivery and seed ISO reads these two rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMPILED_PROGRAM_DELIVERY_FILES = [ /* git and openssh rows */ ];
/// ```
pub const COMPILED_PROGRAM_DELIVERY_FILES: &[CompiledProgramDeliveryFile] = &[
    CompiledProgramDeliveryFile {
        archive_name: "git.tar.gz",
        checksum_name: "git.tar.gz.sha256",
        iso_archive_name: "mvm_git_tar_gz",
        iso_checksum_name: "mvm_git_sha256",
        program: CompiledProgramName::Git,
    },
    CompiledProgramDeliveryFile {
        archive_name: "openssh.tar.gz",
        checksum_name: "openssh.tar.gz.sha256",
        iso_archive_name: "mvm_openssh_tar_gz",
        iso_checksum_name: "mvm_openssh_sha256",
        program: CompiledProgramName::OpenSsh,
    },
];

/// What:
///     What one compiled program is built from and on which base it is built.
/// Why:
///     The key and the cache folder are computed from these fields,
///     and the caller hands them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DevToolsCompiledProgramInput = {
///   name: string;
///   base: string;
///   release: string;
///   url: string;
///   sha256: string;
///   buildLines: readonly string[];
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DevToolsCompiledProgramInput<'a> {
    /// The program name word,
    /// such as `git` or `openssh`.
    pub name: &'a str,
    /// The base the target image and the rented build both use,
    /// bound into the key so an archive of one base is never delivered to another.
    pub base: &'a str,
    /// The release word the recipe pins.
    pub release: &'a str,
    /// The address of the source archive.
    pub url: &'a str,
    /// The sha256 of the source archive.
    pub sha256: &'a str,
    /// The shell lines that install the system packages and build the program inside a container of the target base,
    /// hashed into the cache key.
    pub build_lines: &'a [String],
}

/// What:
///     `fn append_json_string` appends one text as a JSON string literal,
///     spelled the way `JSON.stringify` spells it.
/// Why:
///     The key hashes the exact JSON text today's program produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// into += JSON.stringify(text);
/// ```
fn append_json_string(
    into: &mut String,
    text: &str,
) {
    // What:     `serde_json::Value::from(text).to_string()` quotes and escapes
    //           the text; the value is temporary and its JSON text is copied in.
    // Why:      `serde_json` escapes the same characters as `JSON.stringify`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // into += JSON.stringify(text);
    // ```
    into.push_str(serde_json::Value::from(text).to_string().as_str());
}

/// What:
///     `fn compiled_program_key` returns the key one compiled program's archive is kept under.
/// Why:
///     Stored archives are found by this key,
///     so base,
///     name,
///     release,
///     address,
///     digest,
///     build lines and version must hash to the same text as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compiledProgramKey(program): string {
///   const sourceDigest = createHash('sha256').update(JSON.stringify({...})).digest('hex');
///   return `${program.name}-${program.base}-${program.release}-${sourceDigest}`;
/// }
/// ```
pub fn compiled_program_key(program: &DevToolsCompiledProgramInput) -> String {
    // What:     The JSON text of every input the archive is made from,
    //           in the field order `JSON.stringify` used.
    // Why:      The key hashes this exact text,
    //           so field order is part of the identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.stringify({ base, buildLines, buildVersion, name, release, sha256, url })
    // ```
    let mut source_json = String::new();
    source_json.push_str("{\"base\":");
    append_json_string(&mut source_json, program.base);
    source_json.push_str(",\"buildLines\":[");
    let mut first_line = true;
    for build_line in program.build_lines.iter() {
        if !first_line {
            source_json.push(',');
        }
        first_line = false;
        append_json_string(&mut source_json, build_line.as_str());
    }
    source_json.push_str("],\"buildVersion\":");
    source_json.push_str(COMPILED_PROGRAM_BUILD_VERSION.to_string().as_str());
    source_json.push_str(",\"name\":");
    append_json_string(&mut source_json, program.name);
    source_json.push_str(",\"release\":");
    append_json_string(&mut source_json, program.release);
    source_json.push_str(",\"sha256\":");
    append_json_string(&mut source_json, program.sha256);
    source_json.push_str(",\"url\":");
    append_json_string(&mut source_json, program.url);
    source_json.push('}');
    // What:     The 64 lower-case hex digits of the sha256 of that JSON text.
    // Why:      Node's `digest('hex')` produced the same full digest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sourceDigest = createHash('sha256').update(sourceJson).digest('hex');
    // ```
    let source_digest = sha256_hex_of_parts(&[source_json.as_str()]);
    // What:     The final key text joining the program word,
    //           base, release and digest with hyphens.
    // Why:      The stored archive's folder and checksum are found by this one
    //           string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${program.name}-${program.base}-${program.release}-${sourceDigest}`;
    // ```
    return format!(
        "{}-{}-{}-{}",
        program.name, program.base, program.release, source_digest
    );
}

/// What:
///     `fn compiled_programs_root` returns the folder compiled archives live under:
///     the caller's override when non-empty and the account cache folder otherwise.
/// Why:
///     A test overrides the cache folder without changing the program's constants,
///     and this folder reads no environment variable itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compiledProgramsRoot(): string {
///   const override = process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR ?? '';
///   return override === '' ? CACHE_DIR : override;
/// }
/// ```
///
/// Gotcha:
///     `environment_override` is `MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR`'s text read by the caller,
///     and `cache_dir` is the account cache folder the caller read.
pub fn compiled_programs_root(
    environment_override: &str,
    cache_dir: &str,
) -> String {
    // What:     An empty override falls back to the account cache folder.
    // Why:      Today's function treated unset and empty the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (override === '') return CACHE_DIR;
    // ```
    if environment_override.is_empty() {
        return cache_dir.to_string();
    }
    // What:     Otherwise the override itself is the root,
    //           copied into owned text.
    // Why:      The caller keeps the answer after its own text goes away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return override;
    // ```
    return environment_override.to_string();
}

/// What:
///     `fn joined_path_of_parts` joins path parts with the platform separator
///     and resolves `.` and `..` the way Node's `path.join` does.
/// Why:
///     Today's `compiledProgramFolderOf` used `node:path`'s `join`;
///     a stored archive must be found under the same folder text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(...parts);
/// ```
fn joined_path_of_parts(parts: &[&str]) -> String {
    // What:     The parts joined by the platform separator into one path text.
    // Why:      `Path` reads separators and components from this one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const combined = parts.join(sep);
    // ```
    let mut combined = String::new();
    for part in parts {
        if !combined.is_empty() {
            combined.push(std::path::MAIN_SEPARATOR);
        }
        combined.push_str(part);
    }
    // What:     The resolved normal components,
    //           each an `OsString` because a path piece is arbitrary bytes.
    // Why:      `..` pops the last normal piece and `.` is skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pieces: string[] = [];
    // ```
    let mut pieces: Vec<std::ffi::OsString> = Vec::new();
    // What:     The Windows drive prefix when there is one,
    //           or none on Unix and on relative paths.
    // Why:      A prefix must be rebuilt before the root and pieces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let prefix: string | undefined;
    // ```
    let mut prefix: Option<std::ffi::OsString> = None;
    // What:     Whether the path started at a root,
    //           in which case `..` cannot pop past it.
    // Why:      Node's `join('/..')` stays at `/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rooted = false;
    // ```
    let mut rooted = false;
    for component in std::path::Path::new(combined.as_str()).components() {
        match component {
            std::path::Component::Prefix(value) => {
                prefix = Some(value.as_os_str().to_os_string());
            }
            std::path::Component::RootDir => {
                rooted = true;
            }
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                // What:     One `..` pops the last normal piece when there is
                //           one, and otherwise stays only in a relative path.
                // Why:      That is Node's lexical normalization.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (pieces.length && pieces.at(-1) !== '..') pieces.pop();
                // else if (!rooted) pieces.push('..');
                // ```
                if let Some(last) = pieces.last()
                    && last.as_os_str() != ".."
                {
                    pieces.pop();
                } else if !rooted {
                    pieces.push(std::ffi::OsString::from(".."));
                }
            }
            std::path::Component::Normal(name) => {
                pieces.push(name.to_os_string());
            }
        }
    }
    // What:     The rebuilt path,
    //           prefix then root then normal pieces.
    // Why:      `PathBuf` writes it with the platform separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = new PathBuf();
    // ```
    let mut out = std::path::PathBuf::new();
    if let Some(value) = prefix {
        out.push(value);
    }
    if rooted {
        out.push(std::path::MAIN_SEPARATOR.to_string());
    }
    for piece in &pieces {
        out.push(piece);
    }
    // What:     The built path as text,
    //           copied into an owned `String`.
    // Why:      The caller compares and logs it as text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out.toString();
    // ```
    return out.to_string_lossy().into_owned();
}

/// What:
///     `fn compiled_program_folder_of` returns the folder holding one compiled
///     program's archive and its recorded sha256.
/// Why:
///     The cache writes and reads the archive under this folder,
///     so it must name the same folder as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compiledProgramFolderOf({ baseDir, key }): string {
///   return join(baseDir, 'compiled-programs', key);
/// }
/// ```
///
/// Gotcha:
///     `base_dir` is the root folder the caller read,
///     from `compiled_programs_root` or a test's folder.
pub fn compiled_program_folder_of(
    base_dir: &str,
    key: &str,
) -> String {
    // What:     The joined folder text with the key under `compiled-programs`.
    // Why:      The cache layout has every program under this one subfolder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(baseDir, 'compiled-programs', key);
    // ```
    return joined_path_of_parts(&[base_dir, "compiled-programs", key]);
}

/// What:
///     `fn dev_tools_compiled_base_of` returns the base word a local image system builds against.
/// Why:
///     For CachyOS the x86-64 processor level is part of the base,
///     so an archive built on one level is never delivered to an image
///     whose processor level may not run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function devToolsCompiledBaseOf({ level = 'plain', system }): string {
///   return system === 'cachyos' ? `cachyos-${level}` : 'ubuntu-26.04';
/// }
/// ```
///
/// Gotcha:
///     `level` is the CachyOS x86-64 level word,
///     `plain` when the caller has none.
pub fn dev_tools_compiled_base_of(
    system: DevToolsSystem,
    level: &str,
) -> String {
    // What:     CachyOS joins the level to its base; Ubuntu has one base.
    // Why:      The choice is the whole function today's program made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return system === 'cachyos' ? `cachyos-${level}` : 'ubuntu-26.04';
    // ```
    return match system {
        DevToolsSystem::Cachyos => format!("cachyos-{level}"),
        DevToolsSystem::Ubuntu => String::from("ubuntu-26.04"),
    };
}

/// What:
///     `fn compiled_system_of_base` returns the dev-tools system a compiled program's base belongs to.
/// Why:
///     A cached archive's base word decides which system's recipe builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compiledSystemOfBase(base: string): DevToolsSystem {
///   return base.startsWith('cachyos') ? 'cachyos' : 'ubuntu';
/// }
/// ```
pub fn compiled_system_of_base(base: &str) -> DevToolsSystem {
    // What:     A base starting `cachyos` is CachyOS; everything else Ubuntu.
    // Why:      The prefix is the base word's own system marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return base.startsWith('cachyos') ? 'cachyos' : 'ubuntu';
    // ```
    if base.starts_with("cachyos") {
        return DevToolsSystem::Cachyos;
    }
    // What:     The Ubuntu arm for every base not starting `cachyos`.
    // Why:      Today's ternary returned `ubuntu` there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // 'ubuntu'
    // ```
    return DevToolsSystem::Ubuntu;
}

/// What:
///     `fn compiled_base_of_cachyos_file_name` returns the base word for a CachyOS image file name,
///     keeping its x86-64 processor level.
/// Why:
///     An archive built for one processor level never reaches another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compiledBaseOfCachyosFileName(fileName: string): string
/// ```
pub fn compiled_base_of_cachyos_file_name(file_name: &str) -> &'static str {
    // What:     The v4 file name marker gives `cachyos-v4`.
    // Why:      The first matching level in today's program was v4.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileName.includes('x86-64-v4')) return 'cachyos-v4';
    // ```
    if file_name.contains("x86-64-v4") {
        return "cachyos-v4";
    }
    // What:     The v3 file name marker gives `cachyos-v3`.
    // Why:      It is checked only when v4 did not match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileName.includes('x86-64-v3')) return 'cachyos-v3';
    // ```
    if file_name.contains("x86-64-v3") {
        return "cachyos-v3";
    }
    // What:     Every other CachyOS file name gives the plain base.
    // Why:      Today's fallback was `cachyos-plain`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'cachyos-plain';
    // ```
    return "cachyos-plain";
}

/// What:
///     `fn compiled_base_of_cachyos_image` returns the base word for a CachyOS container image reference,
///     keeping its x86-64 processor level.
/// Why:
///     An archive built for one processor level never reaches another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function compiledBaseOfCachyosImage(image: string): string
/// ```
pub fn compiled_base_of_cachyos_image(image: &str) -> &'static str {
    // What:     The v4 image marker gives `cachyos-v4`.
    // Why:      The first matching level in today's program was v4.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (image.includes('cachyos-v4')) return 'cachyos-v4';
    // ```
    if image.contains("cachyos-v4") {
        return "cachyos-v4";
    }
    // What:     The v3 image marker gives `cachyos-v3`.
    // Why:      It is checked only when v4 did not match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (image.includes('cachyos-v3')) return 'cachyos-v3';
    // ```
    if image.contains("cachyos-v3") {
        return "cachyos-v3";
    }
    // What:     Every other CachyOS image reference gives the plain base.
    // Why:      Today's fallback was `cachyos-plain`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'cachyos-plain';
    // ```
    return "cachyos-plain";
}
