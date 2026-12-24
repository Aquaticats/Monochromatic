// What:     `package dev.probe.files` groups the test document provider and its control receiver.
// Why:      Android looks providers up by authority and class name declared in the manifest.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files;

// What:     `BroadcastReceiver` receives the test run's mode and log-clear broadcasts.
// Why:      adb shell am broadcast can switch a root's behavior between test steps.
//
// In TS you'd write (pseudocode):
// ```ts
// const receiver = { onReceive(context, intent) { ... } };
// ```
import android.content.BroadcastReceiver;

// What:     `Context` gives access to the shared preferences the provider reads.
// Why:      the receiver and provider must share the same mode store.
//
// In TS you'd write (pseudocode):
// ```ts
// // environment object
// ```
import android.content.Context;

// What:     `Intent` carries the root, mode and clear extras.
// Why:      adb sends these extra strings with the broadcast.
//
// In TS you'd write (pseudocode):
// ```ts
// // message with fields
// ```
import android.content.Intent;

// What:     `ProbeConfigReceiver` changes provider modes and clears the call log.
// Why:      the run can rearm refuse, allow and hang modes without reinstalling anything.
//
// In TS you'd write (pseudocode):
// ```ts
// class ProbeConfigReceiver {
//   onReceive(context, intent) {
//     if (intent.extras.clear) ProbeSupport.clearLog(context);
//     if (intent.extras.root) ProbeSupport.setMode(root, mode);
//   }
// }
// ```
public class ProbeConfigReceiver extends BroadcastReceiver {
    // What:     `onReceive` applies the clear and mode extras of one broadcast.
    // Why:      adb broadcasts arrive here while the app's process may be alive or restarted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function onReceive(context: Context, intent: Intent): void { ... }
    // ```
    @Override
    public void onReceive(Context context, Intent intent) {
        ProbeSupport.init(context);
        // What:     `clear` asks to truncate the call log file.
        // Why:      each measured phase counts calls from an empty file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (intent.getStringExtra("clear") !== null) ProbeSupport.clearLog(context);
        // ```
        String clear = intent.getStringExtra("clear");
        if (clear != null) {
            ProbeSupport.clearLog(context);
        }
        // What:     `root` names the root whose mode changes.
        // Why:      each case toggles only its own root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = intent.getStringExtra("root");
        // ```
        String root = intent.getStringExtra("root");
        // What:     `mode` is the new mode such as allow, refuse, list, size or open.
        // Why:      the provider reads it before each call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mode = intent.getStringExtra("mode") ?? "allow";
        // ```
        String mode = intent.getStringExtra("mode");
        if (root != null && mode != null) {
            ProbeSupport.setMode(root, mode);
        }
    }
}
