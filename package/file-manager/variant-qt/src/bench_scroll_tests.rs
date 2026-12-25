//! Verifies the scroll-repro scenes actually scroll offscreen.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    thread,
    time::{
        Duration,
        Instant,
    },
};

/// What:
///  a QML probe that loads one bench window,
///  inspects its ListViews,
///  and prints max offsets.
/// Why:
///  the bench files are crash repros,
///  so the test observes scrolling without relying on exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_QML = `...`;
/// ```
const PROBE_QML: &str = r#"import QtQuick
import QtQuick.Window

Item {
    id: probe
    width: 1
    height: 1
    property var benchWindow: null
    property var lists: []
    property string mode: "either"

    function collect(item) {
        if (!item)
            return;
        if (item.hasOwnProperty("contentY") && item.hasOwnProperty("contentX") && item.hasOwnProperty("contentHeight") && item.hasOwnProperty("contentWidth"))
            lists.push(item);
        var kids = item.children;
        if (kids) {
            for (var i = 0; i < kids.length; ++i)
                collect(kids[i]);
        }
    }

    Component.onCompleted: {
        var args = Qt.application.arguments;
        var url = args[args.length - 2];
        mode = args[args.length - 1];
        var component = Qt.createComponent(url);
        if (component.status === Component.Error) {
            Qt.exit(2);
            return;
        }
        benchWindow = component.createObject(null);
        if (!benchWindow) {
            Qt.exit(3);
            return;
        }
    }

    Timer {
        interval: 700
        running: true
        onTriggered: {
            collect(benchWindow.contentItem);
            var maxX = 0;
            var maxY = 0;
            for (var i = 0; i < lists.length; ++i) {
                if (lists[i].contentX > maxX) maxX = lists[i].contentX;
                if (lists[i].contentY > maxY) maxY = lists[i].contentY;
            }
            var ok = false;
            if (mode === "y") ok = maxY > 0;
            else if (mode === "xy") ok = maxX > 0 && maxY > 0;
            else ok = maxX > 0 || maxY > 0;
            console.log("PROBE_RESULT lists=" + lists.length + " maxX=" + maxX + " maxY=" + maxY + " ok=" + ok);
            Qt.exit(ok ? 0 : 1);
        }
    }
}
"#;

/// What:
///  locate the Qt6 qml runtime beside qmake's host executables directory.
/// Why:
///  the host's `/usr/bin/qml` may be Qt5,
///  while build.rs uses qmake6's Qt6 installation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qt6QmlRuntime(): string;
/// ```
fn qt6_qml_runtime() -> PathBuf {
    let qmake = std::env::var("QMAKE").unwrap_or_else(|_| return String::from("qmake6"));
    let output = Command::new(qmake)
        .arg("-query")
        .arg("QT_HOST_BINS")
        .output()
        .expect("query qmake for QT_HOST_BINS");
    assert!(output.status.success(), "qmake query failed: {output:?}");
    let directory = String::from_utf8(output.stdout)
        .expect("qmake path is UTF-8")
        .trim()
        .to_string();
    let runtime = Path::new(&directory).join("qml");
    assert!(runtime.is_file(), "qml runtime missing at {runtime:?}");
    return runtime;
}

/// What:
///  run the probe against one bench file and return its PROBE_RESULT line.
/// Why:
///  parses offsets directly so a known teardown segfault after logging cannot hide a pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProbe(benchPath: string, mode: string): string;
/// ```
fn run_probe(
    probe_path: &Path,
    bench_path: &Path,
    mode: &str,
) -> String {
    let mut child = Command::new(qt6_qml_runtime())
        .arg(probe_path)
        .arg("--")
        .arg(bench_path)
        .arg(mode)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QT_QUICK_BACKEND", "software")
        .env("QT_ASSUME_STDERR_HAS_CONSOLE", "1")
        .spawn()
        .expect("spawn qml probe");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match child.try_wait().expect("poll qml probe") {
            Some(_) => break,
            None => {
                if Instant::now() >= deadline {
                    // What:     stop the probe this test started after its deadline.
                    // Why:      a hanging QML scene must not keep the suite waiting forever.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // child.kill();
                    // ```
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("qml probe for {bench_path:?} did not exit within 5s");
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
    }
    let output = child.wait_with_output().expect("collect qml probe output");
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stderr.lines() {
        if let Some(index) = line.find("PROBE_RESULT ") {
            return String::from(line[index..].to_string());
        }
    }
    panic!("no PROBE_RESULT for {bench_path:?}; stderr was: {stderr}");
}

/// What:
///  write the probe next to the build output and return its path.
/// Why:
///  the qml runtime needs a file URL and target/ is already ignored scratch space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeProbe(): string;
/// ```
fn write_probe() -> PathBuf {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target).expect("create target directory");
    let path = target.join(format!("bench_scroll_probe_{}.qml", std::process::id()));
    fs::write(&path, PROBE_QML).expect("write probe qml");
    return path;
}

/// What:
///  read a numeric field from the PROBE_RESULT line.
/// Why:
///  keeps the assertions on measured offsets instead of a formatted string literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(result: string, name: string): number;
/// ```
fn field(
    result: &str,
    name: &str,
) -> f64 {
    let prefix = format!("{name}=");
    for token in result.split_whitespace() {
        if let Some(value) = token.strip_prefix(&prefix) {
            return value.parse::<f64>().expect("numeric probe field");
        }
    }
    panic!("field {name} missing from {result}");
}

#[test]
fn bench_min1_scrolls_vertically() {
    let probe = write_probe();
    let bench = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("bench")
        .join("min1.qml");
    let result = run_probe(&probe, &bench, "y");
    let _ = fs::remove_file(&probe);
    assert!(
        field(&result, "maxY") > 0.0,
        "min1 did not scroll: {result}"
    );
}

#[test]
fn bench_min2_scrolls_horizontally_and_vertically() {
    let probe = write_probe();
    let bench = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("bench")
        .join("min2.qml");
    let result = run_probe(&probe, &bench, "xy");
    let _ = fs::remove_file(&probe);
    assert!(
        field(&result, "maxX") > 0.0,
        "min2 did not scroll horizontally: {result}"
    );
    assert!(
        field(&result, "maxY") > 0.0,
        "min2 did not scroll vertically: {result}"
    );
}

/// What:
///  a QML probe that loads the strip bench,
///  counts preview Loaders whose status is Ready,
///  and reports that count beside the bench's `alivePreviews` property.
/// Why:
///  the bench HUD and log are supposed to report the live preview population;
///  a counter that drifts above the real ready Loader count is a wrong result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREVIEW_COUNT_PROBE_QML = `...`;
/// ```
const PREVIEW_COUNT_PROBE_QML: &str = r#"import QtQuick

Item {
    id: probe
    width: 1
    height: 1
    property var benchWindow: null
    property var loaders: []

    function collect(item) {
        if (!item)
            return;
        if (item.objectName === "previewLoader")
            loaders.push(item);
        var kids = item.children;
        if (kids) {
            for (var i = 0; i < kids.length; ++i)
                collect(kids[i]);
        }
    }

    Component.onCompleted: {
        var args = Qt.application.arguments;
        var url = args[args.length - 2];
        var component = Qt.createComponent(url);
        if (component.status === Component.Error) {
            console.log("PROBE_RESULT error=component");
            Qt.exit(2);
            return;
        }
        benchWindow = component.createObject(null);
        if (!benchWindow) {
            Qt.exit(3);
            return;
        }
    }

    Timer {
        interval: 2000
        running: true
        onTriggered: {
            collect(benchWindow.contentItem);
            var ready = 0;
            for (var i = 0; i < loaders.length; ++i) {
                if (loaders[i].status === Loader.Ready)
                    ready++;
            }
            console.log("PROBE_RESULT alivePreviews=" + benchWindow.alivePreviews + " readyLoaders=" + ready);
            Qt.exit(0);
        }
    }
}
"#;

/// What:
///  write the preview-count probe next to the build output and return its path.
/// Why:
///  the qml runtime needs a file URL and target/ is already ignored scratch space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write_preview_count_probe(): string;
/// ```
fn write_preview_count_probe() -> PathBuf {
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target).expect("create target directory");
    let path = target.join(format!(
        "bench_scroll_preview_probe_{}.qml",
        std::process::id()
    ));
    fs::write(&path, PREVIEW_COUNT_PROBE_QML).expect("write preview probe qml");
    return path;
}

/// What:
///  write a reduced-column copy of the strip bench under target/ and return its path.
/// Why:
///  the full 1200-column scene is slow under the offscreen software renderer,
///  while its preview Loader reuse needs only a few scrolling columns to appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function write_reduced_strip_bench(): string;
/// ```
fn write_reduced_strip_bench() -> PathBuf {
    let source_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("bench")
        .join("strip-virtualization.qml");
    let source = fs::read_to_string(&source_path).expect("read strip bench source");
    let reduced = source.replace(
        "readonly property int columnCount: 1200",
        "readonly property int columnCount: 12",
    );
    assert_ne!(
        reduced, source,
        "strip bench columnCount declaration changed"
    );
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target).expect("create target directory");
    let path = target.join(format!("bench_strip_reduced_{}.qml", std::process::id()));
    fs::write(&path, reduced).expect("write reduced strip bench");
    return path;
}

#[test]
fn bench_strip_preview_counter_matches_ready_preview_loaders() {
    let probe = write_preview_count_probe();
    let bench = write_reduced_strip_bench();
    let result = run_probe(&probe, &bench, "either");
    let _ = fs::remove_file(&probe);
    let _ = fs::remove_file(&bench);
    let ready = field(&result, "readyLoaders");
    let alive = field(&result, "alivePreviews");
    assert!(
        ready > 0.0,
        "no preview Loader became ready in the reduced bench: {result}"
    );
    assert_eq!(
        alive, ready,
        "alivePreviews drifted from the ready preview Loaders: {result}"
    );
}
