/**
 The shell-line helpers of the dev-tools recipe that install one archive or
 binary and that guard each component's install behind its manifest entry.

 Every component's manifest value names its release and a digest of its own
 install lines, so a machine from an older image installs that component again
 when only the way it is installed changed.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

//region Archives

/**
 Lines that install one archive under a destination folder after checking its
 recorded sha256.

 @param archivePath - temporary archive path

 @param compressFlag - tar compression flag, `--gzip` or `--xz`

 @param destination - folder to unpack into

 @param release - release name, address and sha256

 @param stripComponents - leading archive folders to strip

 @returns shell lines

 @example
 ```ts
 archiveInstallLinesOf({ archivePath: '/root/mvm-dev-tools-download', compressFlag: '--gzip', destination: '/opt/mvm-dev-tools/node', release: pins.node, stripComponents: 1 });
 ```
 */
export function archiveInstallLinesOf({
  archivePath,
  compressFlag,
  destination,
  release,
  stripComponents,
}: {
  readonly archivePath: string;
  readonly compressFlag: string;
  readonly destination: string;
  readonly release: {
    readonly release: string;
    readonly sha256: string;
    readonly url: string;
  };
  readonly stripComponents: number;
},): readonly string[] {
  return [
    `  echo ${shellQuote(`mvm dev tools: installing ${release.release}`,)}`,
    `  mkdir --parents ${destination}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${archivePath} ${release.url}`,
    String.raw`  printf '%s  %s\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
    `  tar --extract ${compressFlag} --file ${archivePath} --directory ${destination} --strip-components=${String(stripComponents,)}`,
    `  rm --force ${archivePath}`,
  ];
}

/**
 Lines that install one single binary release after checking its recorded
 sha256.

 @param archivePath - temporary download path

 @param destination - final binary path

 @param release - release name, address and sha256

 @returns shell lines

 @example
 ```ts
 binaryInstallLinesOf({ archivePath: '/root/mvm-dev-tools-download', destination: '/opt/mvm-dev-tools/pants/pants', release: pins.pants });
 ```
 */
export function binaryInstallLinesOf({
  archivePath,
  destination,
  release,
}: {
  readonly archivePath: string;
  readonly destination: string;
  readonly release: {
    readonly release: string;
    readonly sha256: string;
    readonly url: string;
  };
},): readonly string[] {
  return [
    `  echo ${shellQuote(`mvm dev tools: installing ${release.release}`,)}`,
    `  mkdir --parents ${destination.slice(
      0,
      destination.lastIndexOf('/',),
    )}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${archivePath} ${release.url}`,
    String.raw`  printf '%s  %s\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
    `  install --mode=0755 ${archivePath} ${destination}`,
    `  rm --force ${archivePath}`,
  ];
}

//endregion Archives

//region Components

/**
 Digest of one component's own install lines and removals.

 @param body - shell lines that install the component

 @param remove - folders or links that go before reinstalling it

 @returns short hexadecimal digest

 @example
 ```ts
 componentDigestOf({ body: ['echo hi'], remove: [] });
 ```
 */
export function componentDigestOf({
  body,
  remove,
}: {
  readonly body: readonly string[];
  readonly remove: readonly string[];
},): string {
  return createHash('sha256',)
    .update(JSON.stringify({
      body,
      remove,
    },),)
    .digest('hex',)
    .slice(
    0,
    16,
    );
}

/**
 One component's install block, skipped only when the manifest already holds
 every one of its entries with both the release and the digest of its install
 lines. Each entry's manifest value is written into `values` so the manifest
 writer records it.

 @param body - shell lines that install the component

 @param entries - base value of each manifest key the component records, release or package list

 @param remove - folders or links that go before reinstalling the component

 @param values - manifest values collected for this recipe

 @returns the guarded shell lines

 @example
 ```ts
 componentLinesOf({ body: ['echo hi'], entries: { node: pins.node.release }, remove: [], values: {} });
 ```
 */
export function componentLinesOf({
  body,
  entries,
  remove,
  values,
}: {
  readonly body: readonly string[];
  readonly entries: Readonly<Record<string, string>>;
  readonly remove: readonly string[];
  readonly values: Record<string, string>;
},): readonly string[] {
  /**
   Digest of this component's install lines and removals.
   */
  const digest = componentDigestOf({
    body,
    remove,
  },);
  /**
   Manifest keys this component records, in order.
   */
  const keys = Object.keys(entries,);
  for (const key of keys) {
    values[key] = `${entries[key] ?? ''}:${digest}`;
  }
  /**
   Guard condition over every manifest entry of this component.
   */
  const condition = keys
    .map(function hasEntry(key: string,): string {
      return `dev_tools_has ${shellQuote(key,)} ${
        shellQuote(`${entries[key] ?? ''}:${digest}`,)
      }`;
    },)
    .join(' && ',);
  return [
    `if ! { ${condition}; }; then`,
    ...remove.map(function removeLine(path,) {
      return `  rm --recursive --force ${path}`;
    },),
    ...body,
    'fi',
  ];
}

//endregion Components
