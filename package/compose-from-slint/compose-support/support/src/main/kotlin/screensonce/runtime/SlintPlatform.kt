// What: holds the host's answers about the platform a generated screen runs on.
// Why: a shared screen asks what the device offers instead of assuming a system, and Slint's `Platform.os`
// reaches that answer through this object.
package screensonce.runtime

// What: `androidx.compose.runtime.getValue` and `setValue` bring Kotlin property delegation for Compose state.
// Why: changing the host answer must recompose a screen that reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
// What: `androidx.compose.runtime.mutableStateOf` stores the host's answer as Compose state.
// Why: a host answer set before composition is read by bindings and a changed answer redraws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `androidx.compose.runtime.setValue` brings the write delegate for Compose state.
// Why: assigning `SlintPlatform.os` from the host updates readers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.setValue

// What: `enum class OperatingSystemType` is Slint's own operating system value set.
// Why: the `.slint` files compare `Platform.os` with `OperatingSystemType.linux` and the other names.
//
// In TS you'd write (pseudocode):
// ```ts
// enum OperatingSystemType { Android, Ios, Macos, Linux, Windows, Other }
// ```
enum class OperatingSystemType {
    // A phone, tablet or embedded Android device.
    Android,
    // An iPhone or iPad.
    Ios,
    // A Mac computer.
    Macos,
    // Linux other than Android.
    Linux,
    // Microsoft Windows.
    Windows,
    // Any other host.
    Other,
}

// What: `object SlintPlatform` is the host's platform answer for generated screens.
// Why: a generated screen reads `Platform.os` here while the Android host answers `Android` by default.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintPlatform = { os: OperatingSystemType.Android };
// ```
object SlintPlatform {
    // What: `var os` is the operating system the host reports, Android by default.
    // Why: an app on another system can set its answer once and screens that test `Platform.os` see it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // os: OperatingSystemType = OperatingSystemType.Android;
    // ```
    var os: OperatingSystemType by mutableStateOf(OperatingSystemType.Android)

    // What: `var systemDark` is true while the platform's system appearance is dark.
    // Why: Slint's standard Palette global's color-scheme reads this host answer in generated bindings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // systemDark: boolean = false;
    // ```
    var systemDark: Boolean by mutableStateOf(false)
}
