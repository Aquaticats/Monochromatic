// Holds the prebuilt ZFS add test build against stand-in programs, without a guest or a container.
//
// What:
//  drives the recipe's `zfs-add-build` step with a stand-in `podman`, `rustc` and `cargo-nextest`,
//  then drives `zfs-add-arm`, `zfs-add-arm-account`, `zfs-add-boot-before`, `zfs-add-power-before` and
//  `zfs-sweep-arm` through the stand-in `mvm`, on two guest names with the same build folder, and reads every command
//  the recipe asked for; it also drives `zfs-sweep-pool` and reads the pool layout it makes.
// Why stand-ins:
//  the build image, the compiler and the VM provider are expensive or unavailable here; the recipe's own commands,
//  pushes and guest shell lines are what this holds, and no claim about real `podman`, `rustc` or `mvm` rests on the
//  stand-ins.
// Why the old route too:
//  a run that names no build must still start the in-guest build-command, so the same check drives `zfs-add-arm`
//  without `--add-tests-build-dir` and requires the `pants` call and the in-guest `cargo nextest run` command.
//
// Usage: node e2e/the-zfs-add-tests-build.check.ts

import { rm, } from 'node:fs/promises';

import { holdTheAddSuiteClaims, } from './holding-the-add-suite-across-guests-claims.ts';
import {
  THE_ZFS_ADD_TESTS_BUILD_CHECK_FOLDER,
  WORK,
} from './the-zfs-add-tests-build-check-stands.ts';
import { holdTheBuildStepClaims, } from './the-zfs-add-tests-build-check-build-step-claims.ts';
import { holdTheModuleCommandShapeClaims, } from './the-zfs-add-tests-build-check-module-claims.ts';
import { holdTheOldRouteAndIncompleteClaims, } from './the-zfs-add-tests-build-check-old-route-claims.ts';
import { holdThePrebuiltArmClaims, } from './the-zfs-add-tests-build-check-arm-claims.ts';
import { claimsHeld, } from './the-claims-a-check-holds.ts';

await holdTheModuleCommandShapeClaims();
await holdTheBuildStepClaims();
await holdThePrebuiltArmClaims();
await holdTheOldRouteAndIncompleteClaims();
await holdTheAddSuiteClaims({ folder: THE_ZFS_ADD_TESTS_BUILD_CHECK_FOLDER, },);
await rm(
  WORK,
  {
    recursive: true,
    force: true,
  },
);
console.log(`the prebuilt ZFS add test build holds ${String(claimsHeld.length,)} claims, and no guest or container was needed`,);
