// SPDX-License-Identifier: LGPL-3.0-or-later
//
// Report whether a QQmlApplicationEngine created at least one root object after
// loading a QML component. cxx-qt-lib 0.10.0 does not expose rootObjects(), so
// the Rust entry point asks this small C++ shim instead. Paired with src/main.rs.

#include <QQmlApplicationEngine>

// What:     check whether the engine holds a loaded root QML object.
// Why:      main exits with a failure status instead of running a windowless event loop.
// Gotcha:   the pointer arrives as void* so Rust does not need the opaque cxx-qt type.
//
// In TS you'd write (pseudocode):
// ```ts
// function engineHasRootObjects(engine: QQmlApplicationEngine | null): boolean {
//   return engine !== null && engine.rootObjects().length > 0;
// }
// ```
extern "C" int fmqt_qml_engine_has_root_objects(const void *engine_ptr)
{
    if (engine_ptr == nullptr) {
        return 0;
    }
    const auto *engine = static_cast<const QQmlApplicationEngine *>(engine_ptr);
    return engine->rootObjects().isEmpty() ? 0 : 1;
}
