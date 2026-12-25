//! What:
//!  cxx-qt build script;
//!  registers the QML module and compiles the Rust bridge.
//! Why:
//!  pure-Cargo cxx-qt build (no CMake).
//!  `QmlModule` embeds qml/main.qml as a qrc resource and registers the module URI;
//!  `.files` lists the Rust sources holding `#[cxx_qt::bridge]` blocks so their C++ shims are generated and linked.
//!  build.rs is exempt from the require-rustdoc / max-lines linters.

use cxx_qt_build::{
    CxxQtBuilder,
    QmlModule,
};

/// What:
///  the QML module URI shared by module registration and the entry-file URL.
/// Why:
///  changing it here keeps the compiled URL in step with the registered module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QML_MODULE_URI = 'dev.monochromatic.file_manager';
/// ```
const QML_MODULE_URI: &str = "dev.monochromatic.file_manager";

/// What:
///  the QML entry file relative to the package root and the module's qrc directory.
/// Why:
///  both the QML module registration and the runtime URL derive from this one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QML_ENTRY_FILE = 'qml/main.qml';
/// ```
const QML_ENTRY_FILE: &str = "qml/main.qml";

fn main() {
    // What:     convert the dotted module URI into the qrc directory path.
    // Why:      Qt stores a module at /qt/qml/<uri with dots as slashes>/.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const moduleDirectories = QML_MODULE_URI.replaceAll('.', '/');
    // ```
    let module_directories = QML_MODULE_URI.replace('.', "/");
    // What:     expose the entry URL to the crate as a compile-time environment value.
    // Why:      main.rs loads exactly the resource path this module registration embeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entryUrl = `qrc:/qt/qml/${moduleDirectories}/${QML_ENTRY_FILE}`;
    // ```
    let entry_url = format!("qrc:/qt/qml/{module_directories}/{QML_ENTRY_FILE}");
    println!("cargo:rustc-env=FMQT_QML_ENTRY_URL={entry_url}");
    CxxQtBuilder::new_qml_module(QmlModule::new(QML_MODULE_URI).qml_file(QML_ENTRY_FILE))
        // Qt Core is always linked; Qt Gui/Qml come from cxx-qt-lib's `full` feature. Qt Qml
        // requires linking Qt Network on macOS, so declare it here for cross-platform builds.
        .qt_module("Network")
        .files(["src/cxxqt_object.rs"])
        // Hand-written C++ shim installing the Qt -> tracing message handler (src/qt_log.cpp).
        .cpp_file("src/qt_log.cpp")
        // Hand-written C++ shim reading whether a QML engine has any root objects (src/qt_boot.cpp).
        .cpp_file("src/qt_boot.cpp")
        .build();
}
