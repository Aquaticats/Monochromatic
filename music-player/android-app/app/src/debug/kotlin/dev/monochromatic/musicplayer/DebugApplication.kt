package dev.monochromatic.musicplayer

// What:     `import android.os.StrictMode` loads Android's logging detector for main-thread disk reads and leaked
//           resources. Its sibling `android.os.StrictMode.VmPolicy` is the process-wide half, used just below.
// Why:      Debug builds log main-thread I/O so a capture run can see what blocked the first frame.
//
// In TS you'd write (pseudocode):
// ```ts
// // No browser equivalent; Node has `perf_hooks` for its own warnings.
// ```
import android.os.StrictMode

// What:     `import android.util.Log` loads Android's logcat writer. `println` also reaches logcat on Android but
//           carries no tag or level, so `Log` is the only one with a filterable tag.
// Why:      The removed-provider marker and the StrictMode note are read back from logcat by a capture run.
//
// In TS you'd write (pseudocode):
// ```ts
// console.info("DebugApplication: ...");
// ```
import android.util.Log

// What:     `import java.io.File` loads the JVM's path value. Its sibling `java.nio.file.Path` is the newer API,
//           which Android exposes only from API 26 through desugaring; `File` needs no desugaring.
// Why:      The debug launch checks one marker file under the app's files folder before the warm-up starts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { existsSync } from 'node:fs';
// ```
import java.io.File

// What:     `import java.security.Security` loads the JVM-wide registry of security providers. `java.security.Provider`
//           is the entry type it holds; only the removal call is used here.
// Why:      Removing the AndroidKeyStore provider for one debug launch simulates a device whose keystore answers
//           `Unreachable`, a state the production wrapper otherwise cannot produce.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in, so there is nothing to import.
// ```
import java.security.Security

/** Application class of debug builds: turns on StrictMode logging for the main thread and for leaked closables. */
class DebugApplication : MusicPlayerApplication() {
    /** Installs the StrictMode policies before any activity or service starts, then starts the warm-up. */
    override fun onCreate() {
        StrictMode.setThreadPolicy(StrictMode.ThreadPolicy.Builder().detectAll().penaltyLog().build())
        StrictMode.setVmPolicy(StrictMode.VmPolicy.Builder().detectLeakedClosableObjects().penaltyLog().build())
        // What:     `File(filesDir, "debug-remove-android-keystore-provider")` names a marker file under this app's
        //           private files folder, and `.exists()` asks whether a test placed it there. `filesDir` is the
        //           Context property that returns the app-private files directory.
        // Why:      A capture needs the Settings no-keystore line, whose only source is a KeyStoreException from
        //           `KeyStore.getInstance("AndroidKeyStore")`. Removing the provider is the debug-only way to make
        //           that exception happen without touching release code.
        // Gotcha:   `File(...).exists()` is a disk read on the main thread; this one check runs once at process start
        //           before StrictMode logging matters, and the file is absent in every normal launch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removeProviderMarker = new File(filesDir, "debug-remove-android-keystore-provider");
        // if (removeProviderMarker.exists()) { /* remove the provider */ }
        // ```
        if (File(filesDir, "debug-remove-android-keystore-provider").exists()) {
            // What:     `Security.removeProvider("AndroidKeyStore")` deletes the provider registered under that
            //           name from this process's provider list. `Security` is the static JCA registry, and
            //           `removeProvider` returns the removed provider or null.
            // Why:      With the provider absent, `KeyStore.getInstance("AndroidKeyStore")` in PeakCacheKeystore
            //           throws the `KeyStoreException` that its catch maps to `PeakCacheKeystore.Unreachable`.
            // Gotcha:   This changes only this app process's copy of the JCA registry, and the class still counts as
            //           the AndroidKeyStore provider for every other process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Security.removeProvider("AndroidKeyStore");
            // ```
            Security.removeProvider("AndroidKeyStore")
            // What:     `Log.i("DebugApplication", "...")` writes one informational line tagged DebugApplication.
            // Why:      The capture run confirms from logcat that the debug hook ran for this launch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info("removed the AndroidKeyStore provider for this debug launch");
            // ```
            Log.i("DebugApplication", "removed the AndroidKeyStore provider for this debug launch")
        }
        super.onCreate()
        Log.i("DebugApplication", "StrictMode logging is on")
    }
}
