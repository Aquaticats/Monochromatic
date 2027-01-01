// The tag and the repository of the gate image this package builds and runs its merge checks in.
//
// What:  one place for the image reference `build-gate-image.ts` builds and the control of the package's tooling checks
//        starts, so neither types it a second time.
// Why apart from the builder: `build-gate-image.ts` does the build as it loads, so a check that imported it for the tag
//        would build an image instead of reading a constant.

//region The image

/**
 The repository the gate image is built into; never the wrapper's base image's repository.
 */
export const GATE_IMAGE_REPOSITORY = 'localhost/zfs-request-to-openzfs-kernel-device-gate';

/**
 The tag of the image this package's step 2 gate runs in.

 It names the round that ran the gate live arms, never the plain `development`, so a rebuilt image is told from one an
 earlier round left.
 */
export const GATE_IMAGE_TAG: string = `${GATE_IMAGE_REPOSITORY}:zfs-step-2-live-requests-2026-11-19`;

//endregion The image
