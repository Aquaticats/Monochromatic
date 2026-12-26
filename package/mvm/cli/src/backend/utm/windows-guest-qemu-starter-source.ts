/**
 Source of the small C program that drives UTM's own QEMU for a Windows for
 Arm bundle on the Mac: the identity part rewrites a copied bundle and the run
 part starts QEMU, watches its deadline and stops the guest.

 @module
 */

import { WINDOWS_GUEST_QEMU_STARTER_IDENTITY_C_SOURCE, } from './windows-guest-qemu-starter-identity-source.ts';
import { WINDOWS_GUEST_QEMU_STARTER_RUN_C_SOURCE, } from './windows-guest-qemu-starter-run-source.ts';

//region Starter source

/**
 C source of the Windows guest starter. It loads UTM's `qemu-aarch64-softmmu`
 framework and calls `qemu_init`, `qemu_main_loop` and `qemu_cleanup`. It is
 built and ad hoc signed with the hypervisor entitlement on the Mac.
 */
export const WINDOWS_GUEST_QEMU_STARTER_C_SOURCE: string = WINDOWS_GUEST_QEMU_STARTER_IDENTITY_C_SOURCE + WINDOWS_GUEST_QEMU_STARTER_RUN_C_SOURCE;

/**
 Entitlement the ad-hoc signature of the Windows guest starter carries:
 hypervisor access for UTM's QEMU with Apple's hvf acceleration.
 */
export const WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS: string = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>com.apple.security.hypervisor</key><true/>
</dict>
</plist>
`;

//endregion Starter source
