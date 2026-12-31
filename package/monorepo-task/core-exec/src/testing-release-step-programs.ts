/**
 Built testing seam for the release step programs: the rules that decide a release, the reading of `objdump` reports, the
 quoting of a dry run's command, the IDE release notes, and the site publish's build id and wait for its origin, so the
 package's tests exercise the bundled code.

 A seam of its own rather than a block in `testing.ts`: that file is at its `eslint/max-lines` budget, as
 `testing-music-player-release.ts` records. Every name re-exported here is internal and carries no compatibility
 promise.

 @module
 */

export * from './browser-selector-release-install-text.ts';
export * from './elf-needs-from-objdump.ts';
export * from './ide-release-install-text.ts';
export * from './ide-release-layout.ts';
export * from './music-player-flatpak-repository-order.ts';
export * from './music-player-flatpak-repository-signing-key.ts';
export * from './ide-release-notes.ts';
export * from './product-release-layout.ts';
export * from './product-release-products.data.ts';
export * from './release-decision.ts';
export * from './shell-word-as-printf-q.ts';
export * from './site-publish-build-id.ts';
export * from './site-publish-origin-wait.ts';
export * from './system-monitor-release-install-text.ts';
