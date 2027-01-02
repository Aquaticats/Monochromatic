//! What:
//!     Runs the `cargo-shadow` lines,
//!     the locked `cargo-shadow` release reading,
//!     the compiled-program key and every constant beside them of today's TypeScript program under Node
//!     and of this crate,
//!     and compares every line,
//!     word and key.
//! Why:
//!     The crate replaces `dev-tools-recipe-cargo-shadow.ts` and `dev-tools-compiled-program-key.ts`,
//!     so the lines that put `cargo-shadow` of `main` into an image,
//!     the key a stored compiled program is found by
//!     and every value beside them must hold the same value in both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-cargo-shadow.unit.test.ts and the key cases of dev-tools-compiled-program-build.unit.test.ts
//! ```

// Node is started as a child process, which this test writes through Unix pipes.
#![cfg(unix)]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the crate's functions and constants under test.
use monochromatic_mvm_run_commit::lines_that_install_the_dev_tools::{
    CARGO_SHADOW_ROW,
    CARGO_SHADOW_SOURCE_FOLDERS,
    COMPILED_PROGRAM_BUILD_VERSION,
    COMPILED_PROGRAM_BUILDER_ENV,
    COMPILED_PROGRAM_DELIVERY_FILES,
    COMPILED_PROGRAM_GUEST_DIR,
    CompiledProgramName,
    DevToolsCompiledProgramInput,
    DevToolsSystem,
    cargo_shadow_build_from_main_lines_of,
    cargo_shadow_install_lines_of,
    cargo_shadow_ready_lines_of,
    cargo_shadow_release_in_lock,
    cargo_shadow_use_main_lines_of,
    compiled_base_of_cachyos_file_name,
    compiled_base_of_cachyos_image,
    compiled_program_folder_of,
    compiled_program_key,
    compiled_programs_root,
    compiled_system_of_base,
    dev_tools_compiled_base_of,
};
/// Import the release shape the lock reading returns.
use monochromatic_mvm_run_commit::tool_releases_from_the_lock::DownloadedRelease;
/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// How many times a very long input repeats one character.
const LONG_REPETITIONS: usize = 5_000;

/// One locked release handed to both programs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct ReleaseIn {
    release: String,
    url: String,
    sha256: String,
}

/// One main-build query handed to both programs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct MainBuildIn {
    release_index: usize,
    rust_release: String,
    rust_target: String,
}

/// One lock text and architecture word handed to both programs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct LockQuery {
    text: String,
    architecture: String,
}

/// One compiled-program input handed to both programs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct ProgramIn {
    name: String,
    base: String,
    release: String,
    url: String,
    sha256: String,
    build_lines: Vec<String>,
}

/// One cache folder query handed to both programs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct FolderIn {
    base_dir: String,
    key: String,
}

/// One system and level query handed to both programs.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct BaseIn {
    system: String,
    level: String,
}

/// Every input one Node start answers.
#[derive(serde::Serialize)]
struct NodeRequest {
    releases: Vec<ReleaseIn>,
    main_builds: Vec<MainBuildIn>,
    lock_queries: Vec<LockQuery>,
    programs: Vec<ProgramIn>,
    roots: Vec<Option<String>>,
    folders: Vec<FolderIn>,
    bases: Vec<BaseIn>,
    system_bases: Vec<String>,
    cachyos_file_names: Vec<String>,
    cachyos_images: Vec<String>,
}

/// One compiled program's name and archive path as both programs print it.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
struct ProgramOut {
    name: String,
    archive_path: String,
}

/// One delivery file row as both programs print it.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
struct DeliveryOut {
    archive_name: String,
    checksum_name: String,
    iso_archive_name: String,
    iso_checksum_name: String,
    program: String,
}

/// Every constant printed as one record.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
struct ConstantsOut {
    cargo_shadow_row: String,
    cargo_shadow_source_folders: Vec<String>,
    compiled_program_builder_env: String,
    compiled_program_build_version: u32,
    compiled_program_guest_dir: String,
    compiled_programs: Vec<ProgramOut>,
    compiled_program_delivery_files: Vec<DeliveryOut>,
}

/// One release answer:
/// a value or a refusal sentence.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
#[serde(tag = "kind")]
enum LockAnswer {
    Value {
        release: String,
        url: String,
        sha256: String,
    },
    Refused {
        message: String,
    },
}

/// Every answer one Node start returns.
#[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
struct NodeAnswer {
    cache_dir: String,
    constants: ConstantsOut,
    lock_answers: Vec<LockAnswer>,
    install_lines: Vec<Vec<String>>,
    ready_lines: Vec<String>,
    build_lines: Vec<Vec<String>>,
    use_main_lines: Vec<String>,
    keys: Vec<String>,
    roots: Vec<String>,
    folders: Vec<String>,
    bases: Vec<String>,
    systems: Vec<String>,
    cachyos_file_names: Vec<String>,
    cachyos_images: Vec<String>,
}

/// The node program that imports today's TypeScript readers and answers a list of inputs as JSON.
const NODE_READER: &str = r#"
import { CACHE_DIR } from './src/config.ts';
import * as key from './src/dev-tools-compiled-program-key.ts';
import * as shadow from './../dev-tools-recipe/src/dev-tools-recipe-cargo-shadow.ts';
let input = '';
for await (const chunk of process.stdin) input += chunk;
const request = JSON.parse(input);
const out = { cache_dir: CACHE_DIR };
out.constants = {
  cargo_shadow_row: shadow.CARGO_SHADOW_ROW,
  cargo_shadow_source_folders: [...shadow.CARGO_SHADOW_SOURCE_FOLDERS],
  compiled_program_builder_env: key.COMPILED_PROGRAM_BUILDER_ENV,
  compiled_program_build_version: key.COMPILED_PROGRAM_BUILD_VERSION,
  compiled_program_guest_dir: key.COMPILED_PROGRAM_GUEST_DIR,
  compiled_programs: Object.keys(key.COMPILED_PROGRAMS).map(function row(name) {
    return { name: name, archive_path: key.COMPILED_PROGRAMS[name].archivePath };
  }),
  compiled_program_delivery_files: key.COMPILED_PROGRAM_DELIVERY_FILES.map(function row(file) {
    return {
      archive_name: file.archiveName,
      checksum_name: file.checksumName,
      iso_archive_name: file.isoArchiveName,
      iso_checksum_name: file.isoChecksumName,
      program: file.program,
    };
  }),
};
out.lock_answers = [];
for (const query of request.lock_queries) {
  try {
    const value = await shadow.cargoShadowReleaseInLock({
      architecture: query.architecture,
      lockText: query.text,
      root: '.',
    });
    out.lock_answers.push({ kind: 'Value', release: value.release, url: value.url, sha256: value.sha256 });
  } catch (error) {
    out.lock_answers.push({ kind: 'Refused', message: error.message });
  }
}
out.install_lines = request.releases.map(function lines(release) {
  return shadow.cargoShadowInstallLinesOf({ release: release });
});
out.ready_lines = shadow.cargoShadowReadyLinesOf();
out.build_lines = request.main_builds.map(function lines(item) {
  return shadow.cargoShadowBuildFromMainLinesOf({
    release: request.releases[item.release_index],
    rustRelease: item.rust_release,
    rustTarget: item.rust_target,
  });
});
out.use_main_lines = shadow.cargoShadowUseMainLinesOf();
out.keys = request.programs.map(function oneKey(item) {
  return key.compiledProgramKey({
    base: item.base,
    buildLines: item.build_lines,
    name: item.name,
    release: item.release,
    sha256: item.sha256,
    url: item.url,
  });
});
out.roots = [];
for (const override of request.roots) {
  if (override === null) delete process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR;
  else process.env.MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR = override;
  out.roots.push(key.compiledProgramsRoot());
}
out.folders = request.folders.map(function folder(item) {
  return key.compiledProgramFolderOf({ baseDir: item.base_dir, key: item.key });
});
out.bases = request.bases.map(function base(item) {
  return key.devToolsCompiledBaseOf({ level: item.level, system: item.system });
});
out.systems = request.system_bases.map(function system(base) {
  return key.compiledSystemOfBase(base);
});
out.cachyos_file_names = request.cachyos_file_names.map(function name(fileName) {
  return key.compiledBaseOfCachyosFileName(fileName);
});
out.cachyos_images = request.cachyos_images.map(function image(image) {
  return key.compiledBaseOfCachyosImage(image);
});
process.stdout.write(JSON.stringify(out));
"#;

/// Quote one text as a JSON string literal.
fn json_quoted(text: &str) -> String {
    return serde_json::Value::from(text).to_string();
}

/// The hostile words every string input is also tried with:
/// empty,
/// a lone dash,
/// Unicode,
/// quotes and backslashes,
/// newlines,
/// shell script text,
/// a very long word,
/// a line separator and dots.
fn hostile_words() -> Vec<String> {
    return vec![
        String::from(""),
        String::from("-"),
        String::from("é🚀"),
        String::from("a \"quoted\" \\ word"),
        String::from("one\ntwo"),
        String::from("it's $(touch /tmp/x); `id`"),
        "x".repeat(LONG_REPETITIONS),
        String::from("\u{2028}"),
        String::from(".."),
    ];
}

/// One lock text holding the `cargo-shadow` row with the given texts.
fn made_lock(
    release: &str,
    url_x64: &str,
    sha_x64: &str,
    url_arm: &str,
    sha_arm: &str,
) -> String {
    let mut text = String::from("{\"tools\":{\"cargo:monochromatic-cargo-shadow\":{\"version\":");
    text.push_str(json_quoted(release).as_str());
    text.push_str(",\"artifacts\":{\"linux-x64\":{\"url\":");
    text.push_str(json_quoted(url_x64).as_str());
    text.push_str(",\"sha256\":");
    text.push_str(json_quoted(sha_x64).as_str());
    text.push_str("},\"linux-arm64\":{\"url\":");
    text.push_str(json_quoted(url_arm).as_str());
    text.push_str(",\"sha256\":");
    text.push_str(json_quoted(sha_arm).as_str());
    text.push_str("}}}}");
    return text;
}

/// Every query the comparison covers.
fn request() -> NodeRequest {
    let hostile = hostile_words();
    let mut releases: Vec<ReleaseIn> = vec![
        ReleaseIn {
            release: String::from("0.1.5-alpha.66"),
            url: String::from("https://example.invalid/cargo-shadow.tar.gz"),
            sha256: "a".repeat(64),
        },
        ReleaseIn {
            release: String::from("0.1.5-alpha.66"),
            url: String::from("https://example.invalid/cargo-shadow.tar.gz"),
            sha256: "b".repeat(64),
        },
    ];
    for word in hostile.iter() {
        releases.push(ReleaseIn {
            release: word.clone(),
            url: format!("https://example.invalid/{word}"),
            sha256: word.clone(),
        });
    }
    let mut main_builds: Vec<MainBuildIn> = vec![MainBuildIn {
        release_index: 0,
        rust_release: String::from("nightly-test"),
        rust_target: String::from("x86_64-test"),
    }];
    for word in hostile.iter() {
        main_builds.push(MainBuildIn {
            release_index: 0,
            rust_release: word.clone(),
            rust_target: word.clone(),
        });
    }
    let valid_lock = made_lock(
        "0.1.5-alpha.66",
        "https://example.invalid/cargo-shadow.tar.gz",
        &"a".repeat(64),
        "https://example.invalid/cargo-shadow-arm64.tar.gz",
        &"b".repeat(64),
    );
    let mut lock_queries: Vec<LockQuery> = vec![
        LockQuery {
            text: valid_lock,
            architecture: String::from("x64"),
        },
        LockQuery {
            text: made_lock(
                "0.1.5-alpha.66",
                "https://example.invalid/a",
                "aa",
                "https://example.invalid/b",
                "bb",
            ),
            architecture: String::from("arm64"),
        },
        LockQuery {
            text: String::from("{\"tools\":{}}"),
            architecture: String::from("x64"),
        },
        LockQuery {
            text: String::from("{\"tools\":7}"),
            architecture: String::from("x64"),
        },
        LockQuery {
            text: String::from(
                "{\"tools\":{\"cargo:monochromatic-cargo-shadow\":{\"version\":\"1\",\"artifacts\":{\"linux-x64\":{\"sha256\":\"aa\"}}}}}",
            ),
            architecture: String::from("x64"),
        },
        LockQuery {
            text: String::from(""),
            architecture: String::from("x64"),
        },
        LockQuery {
            text: String::from("-"),
            architecture: String::from("x64"),
        },
        LockQuery {
            text: String::from("no json"),
            architecture: String::from("x64"),
        },
        LockQuery {
            text: String::from("{\"tools\":"),
            architecture: String::from("x64"),
        },
    ];
    for word in hostile.iter() {
        lock_queries.push(LockQuery {
            text: made_lock(word, word, word, word, word),
            architecture: String::from("x64"),
        });
    }
    let mut programs: Vec<ProgramIn> = vec![
        ProgramIn {
            name: String::from("git"),
            base: String::from("ubuntu-26.04"),
            release: String::from("2.56.1"),
            url: String::from("https://example/git.tar.xz"),
            sha256: String::from("aa"),
            build_lines: vec![String::from("echo build")],
        },
        ProgramIn {
            name: String::from("git"),
            base: String::from("cachyos-v4"),
            release: String::from("2.56.1"),
            url: String::from("https://example/git.tar.xz"),
            sha256: String::from("aa"),
            build_lines: vec![String::from("echo build")],
        },
        ProgramIn {
            name: String::from("git"),
            base: String::from("ubuntu-26.04"),
            release: String::from("9.9.9"),
            url: String::from("https://example/git.tar.xz"),
            sha256: String::from("aa"),
            build_lines: vec![String::from("echo build")],
        },
        ProgramIn {
            name: String::from("git"),
            base: String::from("ubuntu-26.04"),
            release: String::from("2.56.1"),
            url: String::from("https://example/git.tar.xz"),
            sha256: String::from("aa"),
            build_lines: vec![String::from("echo other")],
        },
        ProgramIn {
            name: String::from("openssh"),
            base: String::from("cachyos-v4"),
            release: String::from("10.0"),
            url: String::from("https://example/openssh.tar.gz"),
            sha256: String::from("bb"),
            build_lines: vec![String::from("echo build openssh")],
        },
        ProgramIn {
            name: String::from("git"),
            base: String::from("ubuntu-26.04"),
            release: String::from("2.56.1"),
            url: String::from("https://example/git.tar.xz"),
            sha256: String::from("aa"),
            build_lines: Vec::new(),
        },
    ];
    for word in hostile.iter() {
        programs.push(ProgramIn {
            name: word.clone(),
            base: word.clone(),
            release: word.clone(),
            url: word.clone(),
            sha256: word.clone(),
            build_lines: vec![word.clone(), format!("second {word}")],
        });
    }
    let mut folders: Vec<FolderIn> = vec![
        FolderIn {
            base_dir: String::from("/cache"),
            key: String::from("git-ubuntu-26.04-2.56.1-abc"),
        },
        FolderIn {
            base_dir: String::from("/cache/"),
            key: String::from("key"),
        },
        FolderIn {
            base_dir: String::from(""),
            key: String::from("key"),
        },
        FolderIn {
            base_dir: String::from("/cache"),
            key: String::from("/key"),
        },
        FolderIn {
            base_dir: String::from("/cache"),
            key: String::from("../key"),
        },
        FolderIn {
            base_dir: String::from(".."),
            key: String::from("key"),
        },
        FolderIn {
            base_dir: String::from("/cache"),
            key: String::from("a/../../key"),
        },
        FolderIn {
            base_dir: String::from("/cache"),
            key: String::from(""),
        },
    ];
    for word in hostile.iter() {
        folders.push(FolderIn {
            base_dir: word.clone(),
            key: word.clone(),
        });
        folders.push(FolderIn {
            base_dir: String::from("/cache"),
            key: word.clone(),
        });
    }
    let mut bases: Vec<BaseIn> = vec![
        BaseIn {
            system: String::from("ubuntu"),
            level: String::from("plain"),
        },
        BaseIn {
            system: String::from("cachyos"),
            level: String::from("plain"),
        },
        BaseIn {
            system: String::from("cachyos"),
            level: String::from("v4"),
        },
        BaseIn {
            system: String::from("cachyos"),
            level: String::from("v3"),
        },
        BaseIn {
            system: String::from("ubuntu"),
            level: String::from("v4"),
        },
    ];
    for word in hostile.iter() {
        bases.push(BaseIn {
            system: word.clone(),
            level: word.clone(),
        });
        bases.push(BaseIn {
            system: String::from("cachyos"),
            level: word.clone(),
        });
    }
    let mut system_bases: Vec<String> = vec![
        String::from("cachyos"),
        String::from("cachyos-v4"),
        String::from("cachyos-plain"),
        String::from("Cachyos"),
        String::from("xcachyos"),
        String::from("ubuntu-26.04"),
    ];
    system_bases.extend(hostile.iter().cloned());
    let mut cachyos_file_names: Vec<String> = vec![
        String::from("cachyos-server-x86-64-v4.qcow2"),
        String::from("cachyos-server-x86-64-v3.qcow2"),
        String::from("cachyos-server-x86-64.qcow2"),
        String::from("plain"),
    ];
    let mut cachyos_images: Vec<String> = vec![
        String::from("docker.io/cachyos/cachyos-v4:latest"),
        String::from("docker.io/cachyos/cachyos-v3:latest"),
        String::from("docker.io/cachyos/cachyos:latest"),
        String::from("plain"),
    ];
    for word in hostile.iter() {
        cachyos_file_names.push(word.clone());
        cachyos_images.push(word.clone());
        cachyos_file_names.push(format!("x86-64-v4 {word}"));
        cachyos_images.push(format!("cachyos-v3 {word}"));
    }
    let roots: Vec<Option<String>> = vec![
        None,
        Some(String::from("")),
        Some(String::from("/override")),
        Some(String::from("a\nb")),
        Some(String::from("é🚀")),
    ];
    return NodeRequest {
        releases,
        main_builds,
        lock_queries,
        programs,
        roots,
        folders,
        bases,
        system_bases,
        cachyos_file_names,
        cachyos_images,
    };
}

/// Run the TypeScript values under Node in one start and answer them as JSON.
fn node_answers(request: &NodeRequest) -> NodeAnswer {
    let request_text = serde_json::to_string(request).expect("request JSON");
    let mut child = Command::new("node")
        .args(["--input-type=module", "-e", NODE_READER])
        .current_dir("../cli")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start node");
    child
        .stdin
        .take()
        .expect("take node stdin")
        .write_all(request_text.as_bytes())
        .expect("write node stdin");
    let output = child.wait_with_output().expect("wait for node");
    assert!(
        output.status.success(),
        "node failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return serde_json::from_slice(output.stdout.as_slice()).expect("node JSON");
}

/// The release one `ReleaseIn` names.
fn release_of(item: &ReleaseIn) -> DownloadedRelease {
    return DownloadedRelease {
        release: item.release.clone(),
        url: item.url.clone(),
        sha256: item.sha256.clone(),
    };
}

/// The system one word means,
/// as the TypeScript comparison reads it.
fn system_of(word: &str) -> DevToolsSystem {
    return match word {
        "cachyos" => DevToolsSystem::Cachyos,
        _other => DevToolsSystem::Ubuntu,
    };
}

/// The recipe architecture one word means.
fn dev_tools_architecture_of(
    word: &str
) -> monochromatic_mvm_run_commit::lines_that_install_the_dev_tools::DevToolsArchitecture {
    use monochromatic_mvm_run_commit::lines_that_install_the_dev_tools::DevToolsArchitecture;
    return match word {
        "arm64" => DevToolsArchitecture::Arm64,
        _other => DevToolsArchitecture::X64,
    };
}

/// The crate's answer built with the same `cache_dir` Node answered.
fn rust_answer(
    request: &NodeRequest,
    cache_dir: &str,
) -> NodeAnswer {
    let constants = ConstantsOut {
        cargo_shadow_row: String::from(CARGO_SHADOW_ROW),
        cargo_shadow_source_folders: CARGO_SHADOW_SOURCE_FOLDERS
            .iter()
            .map(|folder| return String::from(*folder))
            .collect(),
        compiled_program_builder_env: String::from(COMPILED_PROGRAM_BUILDER_ENV),
        compiled_program_build_version: COMPILED_PROGRAM_BUILD_VERSION,
        compiled_program_guest_dir: String::from(COMPILED_PROGRAM_GUEST_DIR),
        compiled_programs: [CompiledProgramName::Git, CompiledProgramName::OpenSsh]
            .iter()
            .map(|program| {
                return ProgramOut {
                    name: String::from(program.word()),
                    archive_path: String::from(program.archive_path()),
                };
            })
            .collect(),
        compiled_program_delivery_files: COMPILED_PROGRAM_DELIVERY_FILES
            .iter()
            .map(|file| {
                return DeliveryOut {
                    archive_name: String::from(file.archive_name),
                    checksum_name: String::from(file.checksum_name),
                    iso_archive_name: String::from(file.iso_archive_name),
                    iso_checksum_name: String::from(file.iso_checksum_name),
                    program: String::from(file.program.word()),
                };
            })
            .collect(),
    };
    let lock_answers: Vec<LockAnswer> = request
        .lock_queries
        .iter()
        .map(|query| {
            return match cargo_shadow_release_in_lock(
                query.text.as_str(),
                dev_tools_architecture_of(query.architecture.as_str()),
            ) {
                Ok(release) => LockAnswer::Value {
                    release: release.release,
                    url: release.url,
                    sha256: release.sha256,
                },
                Err(message) => LockAnswer::Refused {
                    message,
                },
            };
        })
        .collect();
    let releases: Vec<DownloadedRelease> = request
        .releases
        .iter()
        .map(|item| return release_of(item))
        .collect();
    let install_lines: Vec<Vec<String>> = releases
        .iter()
        .map(|release| return cargo_shadow_install_lines_of(release))
        .collect();
    let build_lines: Vec<Vec<String>> = request
        .main_builds
        .iter()
        .map(|item| {
            return cargo_shadow_build_from_main_lines_of(
                &releases[item.release_index],
                item.rust_release.as_str(),
                item.rust_target.as_str(),
            );
        })
        .collect();
    let keys: Vec<String> = request
        .programs
        .iter()
        .map(|program| {
            let input = DevToolsCompiledProgramInput {
                name: program.name.as_str(),
                base: program.base.as_str(),
                release: program.release.as_str(),
                url: program.url.as_str(),
                sha256: program.sha256.as_str(),
                build_lines: program.build_lines.as_slice(),
            };
            return compiled_program_key(&input);
        })
        .collect();
    let roots: Vec<String> = request
        .roots
        .iter()
        .map(|value| {
            return compiled_programs_root(value.clone().unwrap_or_default().as_str(), cache_dir);
        })
        .collect();
    let folders: Vec<String> = request
        .folders
        .iter()
        .map(|folder| {
            return compiled_program_folder_of(folder.base_dir.as_str(), folder.key.as_str());
        })
        .collect();
    let bases: Vec<String> = request
        .bases
        .iter()
        .map(|base| {
            return dev_tools_compiled_base_of(
                system_of(base.system.as_str()),
                base.level.as_str(),
            );
        })
        .collect();
    let systems: Vec<String> = request
        .system_bases
        .iter()
        .map(|base| {
            return String::from(compiled_system_of_base(base.as_str()).word());
        })
        .collect();
    let cachyos_file_names: Vec<String> = request
        .cachyos_file_names
        .iter()
        .map(|name| return String::from(compiled_base_of_cachyos_file_name(name.as_str())))
        .collect();
    let cachyos_images: Vec<String> = request
        .cachyos_images
        .iter()
        .map(|image| return String::from(compiled_base_of_cachyos_image(image.as_str())))
        .collect();
    return NodeAnswer {
        cache_dir: String::from(cache_dir),
        constants,
        lock_answers,
        install_lines,
        ready_lines: cargo_shadow_ready_lines_of(),
        build_lines,
        use_main_lines: cargo_shadow_use_main_lines_of(),
        keys,
        roots,
        folders,
        bases,
        systems,
        cachyos_file_names,
        cachyos_images,
    };
}

/// What:
///     Every line of the cargo-shadow functions,
///     the compiled-program key and every constant beside them matches the
///     TypeScript program for the unit-test inputs,
///     generated inputs and hostile inputs alike.
/// Why:
///     The recipe script and stored program archives are found by these exact texts,
///     so one changed word or byte must fail here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('matches the TypeScript cargo-shadow and compiled-program-key values', () => { ... });
/// ```
#[test]
fn every_line_and_key_matches_the_typescript_program() {
    let request = request();
    let theirs = node_answers(&request);
    let mut mine = rust_answer(&request, theirs.cache_dir.as_str());
    assert_eq!(mine.cache_dir, theirs.cache_dir);
    assert_eq!(mine.constants, theirs.constants);
    assert_eq!(mine.install_lines, theirs.install_lines);
    assert_eq!(mine.ready_lines, theirs.ready_lines);
    assert_eq!(mine.build_lines, theirs.build_lines);
    assert_eq!(mine.use_main_lines, theirs.use_main_lines);
    assert_eq!(mine.keys, theirs.keys);
    assert_eq!(mine.roots, theirs.roots);
    assert_eq!(mine.folders, theirs.folders);
    assert_eq!(mine.bases, theirs.bases);
    assert_eq!(mine.systems, theirs.systems);
    assert_eq!(mine.cachyos_file_names, theirs.cachyos_file_names);
    assert_eq!(mine.cachyos_images, theirs.cachyos_images);
    // Both refuse a text that is no JSON; the parsers' own messages differ and
    // are not this crate's words.
    for (at, (ours, theirs_lock)) in mine
        .lock_answers
        .iter()
        .zip(theirs.lock_answers.iter())
        .enumerate()
    {
        if let (
            LockAnswer::Refused {
                message: our_message,
            },
            LockAnswer::Refused {
                message: their_message,
            },
        ) = (ours, theirs_lock)
            && !our_message.contains("chromapm.lock.json")
            && !their_message.contains("chromapm.lock.json")
        {
            continue;
        }
        assert_eq!(ours, theirs_lock, "lock query at {at}");
    }
    mine.lock_answers = theirs.lock_answers;
    // The unit test beside the key file says base, release and build steps each
    // change the key.
    let original_key = &mine.keys[0];
    for changed in [1usize, 2, 3] {
        assert_ne!(
            original_key, &mine.keys[changed],
            "a changed field must change the key at {changed}"
        );
    }
}
