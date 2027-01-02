/**
 The dev-tools recipe's guarded component blocks for the tools installed from a
 locked release: Node, pnpm, Pants, the linter, age with age-keygen,
 file-enforcer, slint-viewer, sops, ripgrep and `cargo-nextest`.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  DEV_TOOLS_AGE_DIR,
  DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
  DEV_TOOLS_CARGO_NDK_DIR,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_DYLINT_LINK_DIR,
  DEV_TOOLS_FILE_ENFORCER_DIR,
  DEV_TOOLS_GIT_POLICY_CLI_DIR,
  DEV_TOOLS_LINTER_DIR,
  DEV_TOOLS_NEXTEST_DIR,
  DEV_TOOLS_NODE_DIR,
  DEV_TOOLS_PANTS_DIR,
  DEV_TOOLS_PNPM_DIR,
  DEV_TOOLS_RIPGREP_DIR,
  DEV_TOOLS_SLINT_VIEWER_DIR,
  DEV_TOOLS_SOPS_DIR,
} from './dev-tools-recipe-paths.ts';
import {
  archiveInstallLinesOf,
  binaryInstallLinesOf,
  componentLinesOf,
} from './dev-tools-recipe-component-lines.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import type { DevToolsRecipeNeed, } from './dev-tools-recipe-systems.ts';

//region Script

/**
 Builds the guarded install blocks of the tools that come straight from a
 locked release, recording each component's manifest value.

 @param componentValues - manifest values collected for this recipe

 @param pins - releases and components the blocks install

 @returns shell lines, in the order the recipe installs them

 @example
 ```ts
 lockComponentLinesOf({ componentValues: {}, pins });
 ```
 */
export function lockComponentLinesOf({
  componentValues,
  needs = [],
  pins,
}: {
  readonly componentValues: Record<string, string>;
  readonly needs?: readonly DevToolsRecipeNeed[];
  readonly pins: DevToolsRecipePins;
},): readonly string[] {
  /**
   Release word of slint-viewer.
   */
  const slintViewerRelease = pins.slintViewer
    .release;
  /**
   Release word of dylint-link.
   */
  const dylintLinkRelease = pins.dylintLink
    .release;
  /**
   Whether the android-ndk need adds cargo-ndk to the cargo-binstall install.
   */
  const needsCargoNdk = needs.includes('android-ndk',);
  return [
    ...componentLinesOf({
      body: [
        `echo ${shellQuote(`mvm dev tools: installing node ${pins.node
          .release}`,)}`,
        `mkdir --parents ${DEV_TOOLS_NODE_DIR}`,
        `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.node
          .url}`,
        String.raw`printf '%s  %s\n' ${pins.node
          .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
        `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${DEV_TOOLS_NODE_DIR} --strip-components=1`,
        `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
      ],
      entries: { node: pins.node
        .release, },
      remove: [DEV_TOOLS_NODE_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_PNPM_DIR,
          release: pins.pnpm,
          stripComponents: 0,
        },),
        `chmod 0755 ${DEV_TOOLS_PNPM_DIR}/pnpm`,
      ],
      entries: { pnpm: pins.pnpm
        .release, },
      remove: [DEV_TOOLS_PNPM_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: binaryInstallLinesOf({
        archivePath: DEV_TOOLS_DOWNLOAD_PATH,
        destination: `${DEV_TOOLS_PANTS_DIR}/pants`,
        release: pins.pants,
      },),
      entries: { pants: pins.pants
        .release, },
      remove: [DEV_TOOLS_PANTS_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_LINTER_DIR,
          release: pins.linter,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_LINTER_DIR}/monochromatic-lint`,
      ],
      entries: { 'monochromatic-lint': pins.linter
        .release, },
      remove: [DEV_TOOLS_LINTER_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_GIT_POLICY_CLI_DIR,
          release: pins.gitPolicyCli,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_GIT_POLICY_CLI_DIR}/monochromatic-git-policy-cli`,
      ],
      entries: { 'git-policy-cli': pins.gitPolicyCli
        .release, },
      remove: [DEV_TOOLS_GIT_POLICY_CLI_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_AGE_DIR,
          release: pins.age,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_AGE_DIR}/age ${DEV_TOOLS_AGE_DIR}/age-keygen`,
        `${DEV_TOOLS_AGE_DIR}/age --version >/dev/null`,
        `${DEV_TOOLS_AGE_DIR}/age-keygen --version >/dev/null`,
      ],
      entries: { 'age': pins.age
        .release, },
      remove: [DEV_TOOLS_AGE_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_FILE_ENFORCER_DIR,
          release: pins.fileEnforcer,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_FILE_ENFORCER_DIR}/file-enforcer`,
        `${DEV_TOOLS_FILE_ENFORCER_DIR}/file-enforcer --version >/dev/null`,
      ],
      entries: { 'file-enforcer': pins.fileEnforcer
        .release, },
      remove: [DEV_TOOLS_FILE_ENFORCER_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        `echo ${shellQuote(`mvm dev tools: installing slint-viewer ${slintViewerRelease}`,)}`,
        `echo ${shellQuote(`mvm dev tools: installing dylint-link ${dylintLinkRelease}`,)}`,
        ...(needsCargoNdk
          ? [`echo ${shellQuote(`mvm dev tools: installing cargo-ndk ${pins.cargoNdk
            .release}`,)}`,]
          : []),
        `mkdir --parents ${DEV_TOOLS_SLINT_VIEWER_DIR} ${DEV_TOOLS_DYLINT_LINK_DIR} ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}${needsCargoNdk ? ` ${DEV_TOOLS_CARGO_NDK_DIR}` : ''}`,
        `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.cargoBinstall
          .url}`,
        String.raw`printf '%s  %s\n' ${pins.cargoBinstall
          .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
        `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR} --strip-components=0`,
        `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
        `chmod 0755 ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-binstall`,
        `CARGO_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-home XDG_CACHE_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cache ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-binstall --no-confirm --disable-strategies compile,quick-install --version ${shellQuote(pins.slintViewer
          .release,)} --root ${DEV_TOOLS_SLINT_VIEWER_DIR} slint-viewer`,
        `CARGO_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-home XDG_CACHE_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cache ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-binstall --no-confirm --disable-strategies compile,quick-install --version ${shellQuote(pins.dylintLink
          .release,)} --root ${DEV_TOOLS_DYLINT_LINK_DIR} dylint-link`,
        ...(needsCargoNdk
          ? [
            `CARGO_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-home XDG_CACHE_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cache ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-binstall --no-confirm --disable-strategies compile,quick-install --version ${shellQuote(pins.cargoNdk
              .release,)} --root ${DEV_TOOLS_CARGO_NDK_DIR} cargo-ndk`,
            `chmod 0755 ${DEV_TOOLS_CARGO_NDK_DIR}/bin/cargo-ndk`,
            `test -x ${DEV_TOOLS_CARGO_NDK_DIR}/bin/cargo-ndk`,
            `link_tool ${DEV_TOOLS_CARGO_NDK_DIR}/bin/cargo-ndk /usr/local/bin/cargo-ndk`,
          ]
          : []),
        `rm --recursive --force ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}`,
        `chmod 0755 ${DEV_TOOLS_SLINT_VIEWER_DIR}/bin/slint-viewer ${DEV_TOOLS_DYLINT_LINK_DIR}/bin/dylint-link`,
        `${DEV_TOOLS_SLINT_VIEWER_DIR}/bin/slint-viewer --version >/dev/null`,
        `test -x ${DEV_TOOLS_DYLINT_LINK_DIR}/bin/dylint-link`,
      ],
      entries: {
        'slint-viewer': pins.slintViewer
          .release,
        'dylint-link': pins.dylintLink
          .release,
        ...(needsCargoNdk ? { 'cargo-ndk': pins.cargoNdk
          .release, } : {}),
      },
      remove: [
        DEV_TOOLS_SLINT_VIEWER_DIR,
        DEV_TOOLS_DYLINT_LINK_DIR,
        ...(needsCargoNdk ? [
          DEV_TOOLS_CARGO_NDK_DIR,
          '/usr/local/bin/cargo-ndk',
        ] : []),
        DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
      ],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...binaryInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          destination: `${DEV_TOOLS_SOPS_DIR}/sops`,
          release: pins.sops,
        },),
        `${DEV_TOOLS_SOPS_DIR}/sops --version >/dev/null`,
      ],
      entries: { 'sops': pins.sops
        .release, },
      remove: [DEV_TOOLS_SOPS_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_RIPGREP_DIR,
          release: pins.ripgrep,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_RIPGREP_DIR}/rg`,
        `${DEV_TOOLS_RIPGREP_DIR}/rg --version >/dev/null`,
      ],
      entries: { 'ripgrep': pins.ripgrep
        .release, },
      remove: [DEV_TOOLS_RIPGREP_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_NEXTEST_DIR,
          release: pins.nextest,
          stripComponents: 0,
        },),
        `chmod 0755 ${DEV_TOOLS_NEXTEST_DIR}/cargo-nextest`,
      ],
      entries: { 'cargo-nextest': pins.nextest
        .release, },
      remove: [DEV_TOOLS_NEXTEST_DIR,],
      values: componentValues,
    },),
  ];
}

//endregion Script
