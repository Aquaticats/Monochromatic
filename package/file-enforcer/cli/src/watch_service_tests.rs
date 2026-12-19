//! What:
//!  Tests for the watch service unit and its install.
//! Why:
//!  The unit's paths,
//!  limits and measurement citation are the shipped behavior,
//! and writing it without enabling it must touch only the unit file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('watch_service', () => { it('writes the unit with measured limits', () => {}); });
//! ```

/// Imports the helpers under test.
use super::{
    CPU_QUOTA,
    MEMORY_MAX,
    SERVICE_NAME,
    absent_unit,
    install_watch_service,
    render_service,
    unit_directory_from,
    watch_binary,
};
/// Imports the scratch helper.
use crate::test_support::scratch_dir;

/// The service watches the checkout at login and cites the trial beside its limits.
#[test]
fn the_service_runs_watch_over_the_checkout_at_login_with_measured_limits() {
    let repository = std::path::Path::new("/repo");
    let binary = std::path::Path::new("/repo/.cache/chromapm-bin/file-enforcer");
    let unit = render_service(repository, binary);
    assert!(
        unit.contains("WorkingDirectory=/repo"),
        "the unit works in the checkout:\n{unit}"
    );
    assert!(
        unit.contains("ExecStart=/repo/.cache/chromapm-bin/file-enforcer watch"),
        "the unit runs watch with the checkout's installed link:\n{unit}"
    );
    assert!(
        unit.contains("WantedBy=default.target"),
        "the login target starts the service:\n{unit}"
    );
    assert!(
        unit.contains("Environment=PATH=") && unit.contains("/usr/bin"),
        "the unit finds notify-send:\n{unit}"
    );
    assert!(
        unit.contains(&format!("MemoryMax={MEMORY_MAX}")),
        "the memory ceiling is written:\n{unit}"
    );
    assert!(
        unit.contains(&format!("CPUQuota={CPU_QUOTA}")),
        "the CPU ceiling is written:\n{unit}"
    );
    assert!(
        unit.contains("memory.peak 56,868,864 bytes")
            && unit.contains("0.432 s")
            && unit.contains("45 periods"),
        "the whole-cgroup measurement is cited beside the limits:\n{unit}"
    );
    assert!(
        unit.contains("Restart=on-failure"),
        "a failed watch starts again rather than staying dead:\n{unit}"
    );
    assert!(
        !unit.contains("daemon-reload"),
        "the unit asks for no manager reload:\n{unit}"
    );
}

/// Writing the unit with enabling off leaves a manager alone and reports the file.
#[test]
fn installing_without_enabling_writes_the_unit() {
    let root = scratch_dir();
    let binary = root.path().join("file-enforcer");
    std::fs::write(&binary, b"").expect("binary file");
    let units = root.path().join("units");
    let lines = install_watch_service(root.path(), &binary, &units, false)
        .expect("write the unit");
    let service = units.join(SERVICE_NAME);
    let written = std::fs::read_to_string(&service).expect("the unit file exists");
    assert_eq!(written, render_service(root.path(), &binary));
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("not enabled")),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|line| {
            return line.contains(&service.display().to_string());
        }),
        "{lines:?}"
    );
}

/// A missing binary is refused before any unit is written.
#[test]
fn installing_refuses_a_missing_binary_without_writing() {
    let root = scratch_dir();
    let binary = root.path().join("missing-file-enforcer");
    let units = root.path().join("units");
    let error = install_watch_service(root.path(), &binary, &units, false)
        .expect_err("the missing binary is refused");
    assert!(error.contains("missing-file-enforcer"), "{error}");
    assert!(
        !units.join(SERVICE_NAME).exists(),
        "no unit is written for a missing binary"
    );
}

/// The unit directory follows an absolute XDG config home and otherwise the home folder.
#[test]
fn the_unit_directory_follows_xdg_then_home() {
    let root = scratch_dir();
    let home_dir = root.path().join("person-home");
    std::fs::create_dir_all(&home_dir).expect("the fixture home is made");
    let home = home_dir.as_path();
    assert_eq!(
        unit_directory_from(home, Some(std::path::Path::new("/config"))),
        std::path::PathBuf::from("/config/systemd/user")
    );
    assert_eq!(
        unit_directory_from(home, None),
        home.join(".config/systemd/user")
    );
    assert_eq!(
        unit_directory_from(home, Some(std::path::Path::new("relative"))),
        home.join(".config/systemd/user")
    );
}

/// The manager's absent-unit refusals are recognized and other refusals are not.
#[test]
fn absent_unit_matches_the_manager_refusal_phrases() {
    assert!(absent_unit("Unit x.service not loaded."));
    assert!(absent_unit("Unit x.service does not exist"));
    assert!(absent_unit("No such file or directory"));
    assert!(!absent_unit("Failed to start x.service: Permission denied"));
}

/// The watch binary is always the checkout's chromapm link,
/// present or not.
#[test]
fn the_watch_binary_is_the_chromapm_link_even_when_missing() {
    let root = scratch_dir();
    let chromapm = root
        .path()
        .join(".cache")
        .join("chromapm-bin")
        .join("file-enforcer");
    std::fs::create_dir_all(chromapm.parent().expect("parent")).expect("directories");
    std::fs::write(&chromapm, b"").expect("binary");
    assert_eq!(watch_binary(root.path()), chromapm);
    let without = scratch_dir();
    assert_eq!(
        watch_binary(without.path()),
        without
            .path()
            .join(".cache")
            .join("chromapm-bin")
            .join("file-enforcer")
    );
}
