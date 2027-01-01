// Recognising Android's refusal to start a foreground service from the background, which is thrown from both
// startForegroundService and startForeground on API 31 and later.

// What:     `package dev.monochromatic.musicplayer` places this helper beside the services that start in the
//           foreground.
// Why:      the sweep service, the media-button helper and the playback service all meet the same platform refusal
//           and must recognise it the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.app.ForegroundServiceStartNotAllowedException` is Android's refusal of a foreground
//           service start from a background app.
// Why:      it is the exact error both start calls throw on API 31 and later, which the app must catch and defer
//           instead of letting it end the process.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ForegroundServiceStartNotAllowedException } from "android/app";
// ```
import android.app.ForegroundServiceStartNotAllowedException

// What:     `import android.os.Build` gives the runtime API level, whose `VERSION_CODES.S` is API 31.
// Why:      the exception class exists only from API 31, and the app's minSdk is 26, so the class is only inspected
//           behind a runtime version check.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Build } from "android/os";
// ```
import android.os.Build

// What:     `internal fun isForegroundServiceStartNotAllowed(refusal)` answers whether an `IllegalStateException`
//           is Android's background refusal of a foreground service start.
// Why:      the services catch `IllegalStateException` because the refusal's own class is absent before API 31;
//           this helper is the one version-guarded test that separation depends on.
//
// In TS you'd write (pseudocode):
// ```ts
// function isForegroundServiceStartNotAllowed(refusal: IllegalStateException): boolean {
//   return Build.VERSION.SDK_INT >= 31 && refusal instanceof ForegroundServiceStartNotAllowedException;
// }
// ```
/**
 * Returns whether [refusal] is Android's `ForegroundServiceStartNotAllowedException`, its refusal to start a
 * foreground service from the background.
 *
 * @param refusal error caught from `startForegroundService` or `startForeground`
 * @return true only on API 31 and later when the error is that platform refusal
 */
internal fun isForegroundServiceStartNotAllowed(refusal: IllegalStateException): Boolean {
    // What:     `if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return false` stops before naming the exception
    //           class on releases where it does not exist.
    // Why:      minSdk 26 must not resolve a class added in API 31 on an older device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Build.VERSION.SDK_INT < 31) return false;
    // ```
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
        return false
    }
    // What:     `return refusal is ForegroundServiceStartNotAllowedException` checks the caught value against the
    //           platform refusal class.
    // Why:      only this refusal means "the background forbade the start", so other failures keep propagating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return refusal instanceof ForegroundServiceStartNotAllowedException;
    // ```
    return refusal is ForegroundServiceStartNotAllowedException
}
