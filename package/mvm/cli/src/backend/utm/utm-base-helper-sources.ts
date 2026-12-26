/**
 Sources of the two small programs the Mac builds once for the UTM base: the
 Swift tool that creates an EFI variable store and the C helper that calls
 UTM's own `qemu-img` through `dlopen`. The hash of each source is kept beside
 the built binary on the Mac, so a changed source rebuilds its program.

 @module
 */

//region Sources the Mac builds once

/**
 Source of the Swift program that makes an EFI variable store with
 `VZEFIVariableStore(creatingVariableStoreAt:)`, as the trial ran it.
 */
export const EFI_STORE_SWIFT_SOURCE = `import Foundation
import Virtualization

let path = CommandLine.arguments[1]
let url = URL(fileURLWithPath: path)
do {
    let store = try VZEFIVariableStore(creatingVariableStoreAt: url)
    print("created \\(type(of: store))")
} catch {
    fputs("error: \\(error)\\n", stderr)
    exit(1)
}
`;

/**
 Entitlements the ad-hoc signature of the EFI helper carries, as the trial signed
 it.
 */
export const EFI_ENTITLEMENTS = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>com.apple.security.virtualization</key><true/>
  <key>com.apple.security.cs.disable-library-validation</key><true/>
</dict>
</plist>
`;

/**
 Source of the small dlopen helper that calls UTM's own `qemu-img` in its
 frameworks, as the trial compiled it.
 */
export const QEMU_IMG_HELPER_C_SOURCE = `#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    void *h = dlopen("/Applications/UTM.app/Contents/Frameworks/qemu-img.framework/qemu-img", RTLD_NOW | RTLD_LOCAL);
    if (!h) {
        fprintf(stderr, "dlopen: %s\\n", dlerror());
        return 111;
    }
    int (*m)(int, char **) = (int (*)(int, char **))dlsym(h, "main");
    if (!m) {
        fprintf(stderr, "dlsym main: %s\\n", dlerror());
        return 112;
    }
    return m(argc, argv);
}
`;

//endregion Sources the Mac builds once
