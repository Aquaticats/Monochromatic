// Holds the Ubuntu guest's kernel-header, OpenZFS and BTF preparation without a guest.
//
// What:  runs the two preparation phases' shell lines in `sh` against stand-in programs and temp trees, once per
//        state the recipe can meet: an Ubuntu image with its headers package and kernel BTF, Beam's image without
//        either, a module directory the image mounted read-only, a digest mismatch, a missing digest line, a
//        configuration that forbids module loading, and a repeat preparation over the synthetic BTF files.
// Why stand-ins: the phases download, mount tmpfs, build a kernel module and load it, so only a guest can show them
//        against a real kernel. What a host can hold is the decisions each line makes from the trees, programs and
//        digests it reads; the stand-ins stand for those and every claim here is about this recipe's shell, not
//        about a real kernel. The record that measured the workaround is
//        [`../doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`](../../../../doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md).

import { holdsInstallPhaseClaims, } from './ubuntu-guest-install-phase-check-claims.ts';
import { holdsKernelOrgBuildClaims, } from './ubuntu-guest-build-phase-kernel-org-check-claims.ts';
import { holdsDigestAndConfigClaims, } from './ubuntu-guest-build-phase-digest-and-config-check-claims.ts';
import { holdsPackageClaims, } from './ubuntu-guest-packages-check-claims.ts';
import { holdsRustToolClaims, } from './ubuntu-guest-rust-tools-check-claims.ts';
import { holdsRustAccountClaims, } from './ubuntu-guest-rust-accounts-check-claims.ts';
import { holdsZedProfileClaims, } from './ubuntu-guest-zed-profile-check-claims.ts';

await holdsInstallPhaseClaims();
await holdsKernelOrgBuildClaims();
await holdsDigestAndConfigClaims();
await holdsPackageClaims();
await holdsRustToolClaims();
await holdsRustAccountClaims();
holdsZedProfileClaims();
