//! Integration tests:
//! cargo commands for several crate roots of one worktree started together,
//! through the built shadow binary and a fake cargo on PATH,
//! keep every lockfile each command renewed,
//! and a refused change is taken back without taking back another command's renewal.

use monochromatic_empty_home as _;

mod paths_of_a_replayed_build;

/// What:
/// `use std::fs;` imports the standard library's file-system calls.
/// Why:
/// The test writes the fixture files and checks the lockfiles afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::{PermissionsExt, symlink};` imports the permission bits and the symbolic link call.
/// Why:
/// The shadow is started as `cargo` through a symlink and the fake cargo must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// The fixture folders are joined and stored as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// What:
/// `use std::process::{Child, Command, Output};` imports the child handle,
/// command builder and captured output.
/// Why:
/// The commands run together as children and the test reads each one's exit status and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Output,
};
/// What:
/// `use std::time::{Duration, Instant};` imports a time span and a clock reading.
/// Why:
/// Every wait on a marker file or a child ends at a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + duration;
/// ```
use std::time::{
    Duration,
    Instant,
};

use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The lock text a fresh crate root starts with.
const STALE: &str = "# stale\nversion = 4\n";

/// The lock text the fake cargo writes for a passing update.
const SATISFIED: &str = "# satisfied\nversion = 4\n";

/// How long one marker wait may take.
const MARKER_WAIT: Duration = Duration::from_secs(2);

/// How long one child may take to end.
const CHILD_WAIT: Duration = Duration::from_secs(20);

/// The fake real cargo.
/// `update --locked` passes on a satisfied lock and fails on a stale one.
/// A plain `update` waits for the `update-go` gate,
/// then writes a satisfied lock,
/// or one naming an unsupported registry when the manifest carries the `refused-registry` comment.
/// `metadata` with `--locked` fails on a stale lock;
/// without it,
/// a stale lock waits for the `metadata-go` gate and is rewritten satisfied.
const FAKE_CARGO: &str = "#!/bin/sh\n\
echo \"$PWD :: $@\" >> \"$FAKE_CARGO_LOG\"\n\
manifest=Cargo.toml\n\
lock=Cargo.lock\n\
previous=\n\
for argument in \"$@\"; do\n\
  if [ \"$previous\" = \"--manifest-path\" ]; then\n\
    manifest=\"$argument\"\n\
    lock=\"$(dirname \"$argument\")/Cargo.lock\"\n\
  fi\n\
  previous=\"$argument\"\n\
done\n\
first=$(head -n 1 \"$lock\" 2>/dev/null)\n\
wait_for_gate() {\n\
  count=0\n\
  while [ ! -e \"$1\" ] && [ \"$count\" -lt 1000 ]; do\n\
    sleep 0.01\n\
    count=$((count + 1))\n\
  done\n\
}\n\
case \"$1\" in\n\
update)\n\
  case \" $* \" in\n\
    *\" --locked \"*) case \"$first\" in \"# satisfied\"*) exit 0 ;; *) exit 1 ;; esac ;;\n\
  esac\n\
  crate=$(basename \"$PWD\")\n\
  : > \"$FAKE_GATE_DIR/update-started-$crate\"\n\
  wait_for_gate \"$FAKE_GATE_DIR/update-go\"\n\
  if grep -q \"refused-registry\" Cargo.toml; then\n\
    printf '# satisfied\\nversion = 4\\n\\n[[package]]\\nname = \"dep\"\\nversion = \"1.0.0\"\\nsource = \"registry+https://example.com/index\"\\n' > Cargo.lock\n\
  else\n\
    printf '# satisfied\\nversion = 4\\n' > Cargo.lock\n\
  fi\n\
  : > \"$FAKE_GATE_DIR/update-wrote-$crate\"\n\
  exit 0 ;;\n\
metadata)\n\
  case \" $* \" in\n\
    *\" --locked \"*|*\" --frozen \"*) case \"$first\" in \"# satisfied\"*) printf '{\"packages\":[]}'; exit 0 ;; *) exit 101 ;; esac ;;\n\
  esac\n\
  if [ \"$first\" != \"# satisfied\" ]; then\n\
    crate=$(basename \"$(dirname \"$manifest\")\")\n\
    : > \"$FAKE_GATE_DIR/metadata-started-$crate\"\n\
    wait_for_gate \"$FAKE_GATE_DIR/metadata-go\"\n\
    if grep -q \"refused-registry\" \"$(dirname \"$manifest\")/Cargo.toml\" 2>/dev/null; then\n\
      printf '# satisfied\\nversion = 4\\n\\n[[package]]\\nname = \"dep\"\\nversion = \"1.0.0\"\\nsource = \"registry+https://example.com/index\"\\n' > \"$lock\"\n\
    else\n\
      printf '# satisfied\\nversion = 4\\n' > \"$lock\"\n\
    fi\n\
    : > \"$FAKE_GATE_DIR/metadata-wrote-$crate\"\n\
  fi\n\
  printf '{\"packages\":[]}'\n\
  exit 0 ;;\n\
esac\n\
exit 0\n";

/// One fixture repository with the shadow linked as `cargo`.
struct World {
    _guard: tempfile::TempDir,
    shadow_directory: PathBuf,
    fake_directory: PathBuf,
    repository: PathBuf,
    log: PathBuf,
    gates: PathBuf,
}

fn make_world(crate_names: &[&str]) -> World {
    let guard: tempfile::TempDir =
        tempfile::tempdir_in(scratch_root()).expect("make a scratch directory");
    let shadow_directory: PathBuf = guard.path().join("shadow");
    let fake_directory: PathBuf = guard.path().join("fake");
    let repository: PathBuf = guard.path().join("repository");
    let gates: PathBuf = guard.path().join("gates");
    for directory in [&shadow_directory, &fake_directory, &gates] {
        fs::create_dir_all(directory).expect("make a directory");
    }
    symlink(built_executable(), shadow_directory.join("cargo")).expect("link the shadow as cargo");
    let fake: PathBuf = fake_directory.join("cargo");
    fs::write(&fake, FAKE_CARGO).expect("write the fake cargo");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755))
        .expect("make the fake cargo executable");
    fs::create_dir_all(&repository).expect("make the repository directory");
    fs::write(
        repository.join("rust-catalog.toml"),
        "trustPolicy = \"no-downgrade\"\nminimumReleaseAge = 0\n\n[catalog]\n",
    )
    .expect("catalog");
    for name in crate_names {
        let crate_root: PathBuf = repository.join("package/x").join(name);
        fs::create_dir_all(&crate_root).expect("make a crate directory");
        let marker: &str = if *name == "refused" {
            "# refused-registry\n"
        } else {
            ""
        };
        fs::write(
            crate_root.join("Cargo.toml"),
            format!(
                "{marker}[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n\n[workspace]\n"
            ),
        )
        .expect("manifest");
        fs::write(crate_root.join("Cargo.lock"), STALE).expect("lockfile");
    }
    let log: PathBuf = guard.path().join("fake-cargo.log");
    return World {
        _guard: guard,
        shadow_directory,
        fake_directory,
        repository,
        log,
        gates,
    };
}

fn crate_root(world: &World, name: &str) -> PathBuf {
    return world.repository.join("package/x").join(name);
}

fn read_lock(world: &World, name: &str) -> String {
    return fs::read_to_string(crate_root(world, name).join("Cargo.lock")).expect("read the lock");
}

fn start_metadata(world: &World, name: &str) -> Child {
    let path: String = format!(
        "{}:{}:/usr/bin:/bin",
        world.shadow_directory.display(),
        world.fake_directory.display()
    );
    let manifest: PathBuf = crate_root(world, name).join("Cargo.toml");
    return Command::new(world.shadow_directory.join("cargo"))
        .args([
            "metadata",
            "--manifest-path",
            manifest.to_string_lossy().as_ref(),
            "--offline",
            "--format-version",
            "1",
        ])
        .current_dir(&world.repository)
        .env("PATH", path)
        .env("CARGO_HOME", world.shadow_directory.join("cargo-home"))
        .env("CI", "")
        .env("FAKE_CARGO_LOG", &world.log)
        .env("FAKE_GATE_DIR", &world.gates)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("start the shadow");
}

fn wait_for_marker(world: &World, prefix: &str) -> bool {
    let deadline: Instant = Instant::now() + MARKER_WAIT;
    while Instant::now() < deadline {
        let found: bool = fs::read_dir(&world.gates)
            .expect("list gates")
            .filter_map(Result::ok)
            .any(|entry| {
                return entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(prefix);
            });
        if found {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    return false;
}

fn finish_child(world: &World, mut child: Child) -> Output {
    let pid: u32 = child.id();
    let deadline: Instant = Instant::now() + CHILD_WAIT;
    while Instant::now() < deadline {
        if child.try_wait().expect("ask the child").is_some() {
            return child.wait_with_output().expect("collect the output");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _ignored: std::io::Result<()> = child.kill();
    let output: Output = child.wait_with_output().expect("collect the killed output");
    let log: String = fs::read_to_string(&world.log).unwrap_or_default();
    let gates: Vec<String> = fs::read_dir(&world.gates)
        .expect("list gates")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect();
    panic!(
        "a command started together did not end within {CHILD_WAIT:?}: pid {} stdout {} stderr {} log {log} gates {gates:?}",
        pid,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Runs the named crates' metadata commands together,
/// lets the first update write before the fallback metadata runs,
/// and answers each child's output in the order given.
fn run_together(world: &World, names: &[&str]) -> Vec<Output> {
    let mut children: Vec<Child> = Vec::new();
    for name in names {
        children.push(start_metadata(world, name));
    }
    assert!(
        wait_for_marker(world, "update-started-"),
        "no command reached the fake cargo update"
    );
    // A command that failed the install step because another held the workspace lock runs metadata as typed before this gate.
    let _saw_fallback: bool = wait_for_marker(world, "metadata-started-");
    let _wrote_gate: std::io::Result<()> =
        fs::write(world.gates.join("update-go"), "go");
    assert!(
        wait_for_marker(world, "update-wrote-"),
        "the first update never wrote its lockfile"
    );
    let _metadata_gate: std::io::Result<()> =
        fs::write(world.gates.join("metadata-go"), "go");
    return children.into_iter().map(|child| return finish_child(world, child)).collect();
}

#[test]
fn simultaneous_commands_for_different_crates_keep_every_renewed_lockfile() {
    let world = make_world(&["one", "two", "three"]);
    let outputs: Vec<Output> = run_together(&world, &["one", "two", "three"]);
    for (name, output) in ["one", "two", "three"].iter().zip(outputs.iter()) {
        assert_eq!(
            output.status.code(),
            Some(0),
            "{name}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(read_lock(&world, name), SATISFIED, "{name}");
    }
}

#[test]
fn simultaneous_commands_for_the_same_crate_keep_its_renewed_lockfile() {
    let world = make_world(&["same", "same", "same"]);
    let outputs: Vec<Output> = run_together(&world, &["same", "same", "same"]);
    for output in &outputs {
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    assert_eq!(read_lock(&world, "same"), SATISFIED);
}

#[test]
fn a_refused_change_is_taken_back_and_leaves_another_commands_renewal_alone() {
    let world = make_world(&["refused", "passing"]);
    let outputs: Vec<Output> = run_together(&world, &["refused", "passing"]);
    assert_ne!(
        outputs[0].status.code(),
        Some(0),
        "the refused command must stop: {}",
        String::from_utf8_lossy(&outputs[0].stderr)
    );
    assert_eq!(read_lock(&world, "refused"), STALE);
    assert_eq!(
        outputs[1].status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&outputs[1].stderr)
    );
    assert_eq!(read_lock(&world, "passing"), SATISFIED);
}
