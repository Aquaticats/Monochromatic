// What:     `package dev.probe.files` groups this file with the test document provider.
// Why:      the provider in the same package makes one of these for each write it takes while full.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files;

// What:     `ProxyFileDescriptorCallback` is Android's way for an app to answer the file calls
//           (read, write, size, sync) made on a file handle it gave to another app. There is no
//           real file behind such a handle; these methods are the file.
// Why:      a write can then fail with the exact error a full drive gives, which a thrown
//           exception from `openDocument` cannot say and a real file cannot be made to do.
//
// In TS you'd write (pseudocode):
// ```ts
// // Like the handlers object of a virtual file system: { read, write, fsync }.
// ```
import android.os.ProxyFileDescriptorCallback;

// What:     `ErrnoException` is a failure carrying a Linux error number.
// Why:      throwing it from a handler makes the caller's system call fail with that number.
//
// In TS you'd write (pseudocode):
// ```ts
// // Node's system errors: Object.assign(new Error("write"), { code: "ENOSPC" });
// ```
import android.system.ErrnoException;

// What:     `OsConstants` holds the numbers Linux gives its errors.
// Why:      `OsConstants.ENOSPC` is the number for "no space left on device".
//
// In TS you'd write (pseudocode):
// ```ts
// import { constants } from "node:os";
// ```
import android.system.OsConstants;

// What:     `ProbeFullFile` is a file that takes no byte: every write fails with "no space left".
//           `extends` is the same word as in TS. `final` means nothing extends this class.
// Why:      the player's full-drive path can be tried without filling a real drive, which on an
//           emulator gets the app killed for want of memory.
//
// In TS you'd write (pseudocode):
// ```ts
// class ProbeFullFile extends ProxyFileDescriptorCallback {
//   onGetSize(): number { return 0; }
//   onWrite(): never { throw errno("ENOSPC"); }
//   onFsync(): void {}
//   onRelease(): void {}
// }
// ```
final class ProbeFullFile extends ProxyFileDescriptorCallback {
    // What:     `@Override` states that the method replaces one of the class being extended.
    //           `long` is a 64-bit integer (not the 32-bit `int`).
    // Why:      the system asks for the size before reading; the file is always empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onGetSize(): number { return 0; }
    // ```
    @Override
    public long onGetSize() {
        return 0L;
    }

    // What:     `byte[]` is an array of bytes, like `Uint8Array`. `throws ErrnoException` in the
    //           signature declares which failure the method may raise.
    // Why:      this is the refusal the mode exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onWrite(offset: number, size: number, data: Uint8Array): never { throw errno("ENOSPC"); }
    // ```
    @Override
    public int onWrite(long offset, int size, byte[] data) throws ErrnoException {
        // Fail as a write to a full drive fails.
        throw new ErrnoException("write", OsConstants.ENOSPC);
    }

    // What:     the same override, for the call that asks for written bytes to reach storage.
    //           `void` means it returns nothing.
    // Why:      the base class fails this call with another error; a full drive with nothing
    //           written has nothing to fail at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onFsync(): void {}
    // ```
    @Override
    public void onFsync() {
    }

    // What:     the override Android calls when the other app closes its handle.
    // Why:      the base class requires it; there is nothing to free.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onRelease(): void {}
    // ```
    @Override
    public void onRelease() {
    }
}
