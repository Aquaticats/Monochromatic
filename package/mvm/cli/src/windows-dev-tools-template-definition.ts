/**
 The definition and template names of the Windows dev-tools layer, shared by the
 bake and the create's template lookup.

 @module
 */

import { readdir, } from 'node:fs/promises';

import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { isHexDigit, } from './branch-scan-characters.ts';
import {
  IMAGES_DIR,
  VM_PREFIX,
} from './config.ts';
import { domainXml, } from './domain-xml.ts';
import { removeOldFixedImageTemplates, } from './fixed-image-template-removal.ts';
import {
  installedFixedImageTemplates,
  type InstalledFixedImageTemplate,
} from './fixed-image-templates.ts';
import { pathExists, } from './path-exists.ts';
import {
  type FixedImageSpec,
  IMAGES,
  type WindowsImageSpec,
  WINDOWS_PLAIN_IMAGES,
} from './registry.ts';
import { removeWindowsDevToolsReleaseRecord, } from './windows-dev-tools-release-record.ts';

//region Constants

/**
 Length of the hexadecimal digest in a dev-tools template name.
 */
const DIGEST_HEX_LENGTH = 32;

/**
 Template file extension every fixed image uses.
 */
const TEMPLATE_EXTENSION = '.qcow2';

/**
 Memory the dev-tools bake guest gets: the brief for the bake on 2026-12-23
 capped its guest at 6 GiB, and PowerShell with archive extraction completed in
 that size.
 */
export const WINDOWS_DEV_TOOLS_BAKE_MEMORY_MIB: number = 6_144;

/**
 Virtual CPUs the dev-tools bake guest gets: the brief capped it at 4, the same
 number a Windows guest gets by default.
 */
export const WINDOWS_DEV_TOOLS_BAKE_VCPUS: number = 4;

//endregion Constants

//region Definition

/**
 The definition the Windows dev-tools bake boots: the overlay disk on the VirtIO
 bus, with the user-mode network device the downloads need, at the capped size of
 the bake guest.

 @param diskPath - overlay disk the bake starts from the plain template

 @param name - the bake's own machine name, without the mvm- prefix

 @returns complete libvirt domain XML for the layer bake's machine

 @example
 ```ts
 const xml = windowsDevToolsTemplateDefinition({ diskPath, name: 'template-bake-windows-dev-tools-pid4321-1f2e3d4c' });
 ```
 */
export function windowsDevToolsTemplateDefinition({
  diskPath,
  name,
}: {
  readonly diskPath: string;
  readonly name: string;
},): string {
  return domainXml({
    diskPath,
    memoryMiB: WINDOWS_DEV_TOOLS_BAKE_MEMORY_MIB,
    name,
    osFamily: 'windows',
    vcpus: WINDOWS_DEV_TOOLS_BAKE_VCPUS,
  },);
}

//endregion Definition

//region Naming

/**
 Stable image key of a dev-tools layer, used in its background unit name and
 in the hidden bake command.

 @param spec - a dev-tools layer Windows image specification

 @returns `windows` for Server Core or `windows-desktop` for the desktop layer

 @example
 ```ts
 windowsDevToolsImageKeyOf({ spec: IMAGES.windows }); // 'windows'
 ```
 */
export function windowsDevToolsImageKeyOf({
  spec,
}: {
  readonly spec: WindowsImageSpec;
},): string {
  return (spec.desktopExperience === true) ? 'windows-desktop' : 'windows';
}

/**
 The fixed transient unit name of one dev-tools layer image, without `.service`.

 @param spec - a dev-tools layer Windows image specification

 @returns the systemd unit name one bake of this image runs in

 @example
 ```ts
 windowsDevToolsBakeUnitOf({ spec: IMAGES.windows }); // 'mvm-windows-dev-tools-bake-windows'
 ```
 */
export function windowsDevToolsBakeUnitOf({
  spec,
}: {
  readonly spec: WindowsImageSpec;
},): string {
  return `${VM_PREFIX}windows-dev-tools-bake-${windowsDevToolsImageKeyOf({ spec, },)}`;
}

/**
 The dev-tools layer specification named by a hidden bake command's image key.

 @param imageKey - image key written by the create that started the bake

 @returns the registry's dev-tools layer specification

 @throws Error when no such dev-tools layer registry entry exists

 @example
 ```ts
 const spec = windowsDevToolsLayerSpecOf('windows');
 ```
 */
export function windowsDevToolsLayerSpecOf(imageKey: string,): WindowsImageSpec {
  /**
   Registry entry the key names.
   */
  const spec = IMAGES[imageKey];
  if (spec === undefined)
    throw new Error(`the Windows dev tools bake names the unknown image ${imageKey}`,);
  if (spec.osFamily !== 'windows')
    throw new Error(`the Windows dev tools bake names the non-Windows image ${imageKey}`,);
  if (spec.devToolsLayer !== true)
    throw new Error(`the Windows dev tools bake names the image ${imageKey} without the dev tools layer`,);
  return spec;
}

/**
 The plain image specification a dev-tools layer stands on.

 @param spec - a dev-tools layer Windows image specification

 @returns the plain image specification without the layer fields

 @throws Error when the specification names no plain Windows image

 @example
 ```ts
 plainWindowsSpecOf({ spec: IMAGES.windows });
 ```
 */
export function plainWindowsSpecOf({ spec, }: { readonly spec: WindowsImageSpec; },): WindowsImageSpec {
  /**
   Registry name of the plain image, absent on an image that is not a layer.
   */
  const plainName = spec.plainImageName;
  if (plainName === undefined)
    throw new Error('the dev-tools layer spec names no plain Windows image',);
  /**
   Plain specification the layer stands on.
   */
  const plain = WINDOWS_PLAIN_IMAGES[plainName];
  if (plain === undefined)
    throw new Error(`the Windows dev-tools layer names the unknown plain image ${plainName}`,);
  return plain;
}

/**
 The template specification of one recipe digest: its undated base name carries
 the digest, so the dated names a bake writes are sorted and recognised by digest.

 @param spec - the dev-tools layer image specification

 @param digest - recipe digest

 @returns a fixed image spec whose template name carries the digest

 @example
 ```ts
 layerSpecOf({ digest: '0123456789abcdef0123456789abcdef', spec: IMAGES.windows });
 ```
 */
export function layerSpecOf({
  digest,
  spec,
}: {
  readonly digest: string;
  readonly spec: WindowsImageSpec;
},): FixedImageSpec {
  /**
   The undated template name without its extension.
   */
  const stem = spec.templateFileName
    .slice(
    0,
    -TEMPLATE_EXTENSION.length,
    );
  return {
    ...spec,
    templateFileName: `${stem}-${digest}${TEMPLATE_EXTENSION}`,
  };
}

/**
 Every digest that has a dev-tools template of one image in the images folder.

 @param spec - the dev-tools layer image specification

 @returns digests standing in template names, in no particular order

 @example
 ```ts
 const digests = await devToolsTemplateDigestsOf({ spec: IMAGES.windows });
 ```
 */
export async function devToolsTemplateDigestsOf({
  spec,
}: {
  readonly spec: WindowsImageSpec;
},): Promise<readonly string[]> {
  /**
   Undated stem shared by every digest's template name.
   */
  const stem = spec.templateFileName
    .slice(
    0,
    -TEMPLATE_EXTENSION.length,
    );
  /**
   Prefix before a digest in a template name.
   */
  const prefix = `${stem}-`;
  /**
   Entry names in the images folder, none when the folder is absent.
   */
  const names = await namesInImagesFolder();
  /**
   Digests found in names of this image's dev-tools templates.
   */
  const digests = new Set<string>();
  for (const name of names) {
    if ((!name.startsWith(prefix,)) || (!name.endsWith(TEMPLATE_EXTENSION,)))
      continue;
    /**
     Text between the prefix and the extension: digest, dash, bake stamp.
     */
    const rest = name.slice(
      prefix.length,
      -TEMPLATE_EXTENSION.length,
    );
    /**
     Candidate digest at the start of the rest.
     */
    const digest = rest.slice(
      0,
      DIGEST_HEX_LENGTH,
    );
    /**
     Whether the candidate is thirty-two hexadecimal characters followed by a dash.
     */
    const hasDigestShape = (digest.length === DIGEST_HEX_LENGTH)
      && (rest[DIGEST_HEX_LENGTH] === '-')
      && Array.from(digest,)
        .every(function isHex(character,) {
          return isHexDigit(character,);
        },);
    if (hasDigestShape)
      digests.add(digest,);
  }
  return [...digests,];
}

/**
 Entry names in the images folder, or none when the folder does not exist yet.

 @returns entry names

 @example
 ```ts
 const names = await namesInImagesFolder();
 ```
 */
async function namesInImagesFolder(): Promise<readonly string[]> {
  try {
    return await readdir(IMAGES_DIR,);
  }
  catch (error) {
    if (hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      return [];
    throw error;
  }
}

/**
 Every dev-tools template of one image that is in the images folder, newest name
 first.

 @param spec - the dev-tools layer image specification

 @returns the installed templates across every digest

 @example
 ```ts
 const templates = await installedWindowsDevToolsTemplates({ spec: IMAGES.windows });
 ```
 */
export async function installedWindowsDevToolsTemplates({
  spec,
}: {
  readonly spec: WindowsImageSpec;
},): Promise<readonly InstalledFixedImageTemplate[]> {
  /**
   Digests of templates of this image found in the images folder.
   */
  const digests = await devToolsTemplateDigestsOf({ spec, },);
  /**
   Templates of every digest found in the images folder.
   */
  const all = await Promise.all(digests
    .map(async function templatesOf(digest,) {
      return await installedFixedImageTemplates(layerSpecOf({
        digest,
        spec,
      },),);
    },),);
  /**
   Undated stem shared by every digest's template name.
   */
  const stem = spec.templateFileName
    .slice(
    0,
    -TEMPLATE_EXTENSION.length,
    );
  /**
   Prefix before a digest in a template name.
   */
  const prefix = `${stem}-`;
  return all
    .flat()
    .toSorted(function newestBakeFirst(
      a,
      b,
    ) {
      /**
       Bake stamp of the first template.
       */
      const aStamp = a.name
        .slice(
        prefix.length
          + DIGEST_HEX_LENGTH
          + 1,
        -TEMPLATE_EXTENSION.length,
        );
      /**
       Bake stamp of the second template.
       */
      const bStamp = b.name
        .slice(
        prefix.length
          + DIGEST_HEX_LENGTH
          + 1,
        -TEMPLATE_EXTENSION.length,
        );
      if (aStamp === bStamp)
        return (a.name < b.name) ? -1 : ((a.name > b.name) ? 1 : 0);
      return (aStamp > bStamp) ? -1 : 1;
    },);
}

/**
 Removes every older dev-tools template of one image that no guest's disk names,
 across the digests present in the images folder, using the rule
 {@link removeOldFixedImageTemplates} applies.

 @param keepPath - the template just baked, which stays

 @param spec - the dev-tools layer image specification

 @param digest - digest of the template just baked

 @example
 ```ts
 await removeOlderWindowsDevToolsTemplates({ digest, keepPath, spec });
 ```
 */
export async function removeOlderWindowsDevToolsTemplates({
  digest,
  keepPath,
  spec,
}: {
  readonly digest: string;
  readonly keepPath: string;
  readonly spec: WindowsImageSpec;
},): Promise<void> {
  /**
   Templates this update may remove, whose release records go with them.
   */
  const older = (await installedWindowsDevToolsTemplates({ spec, },))
    .filter(function isNotKept(template,) {
      return template.path !== keepPath;
    },);
  /**
   Digests of this image's templates in the images folder, including the kept one.
   */
  const digests = new Set([
    digest,
    ...await devToolsTemplateDigestsOf({ spec, },),
  ],);
  for (const one of digests) {
    // oxlint-disable-next-line no-await-in-loop -- each digest's removal reads the machine disks once
    await removeOldFixedImageTemplates({
      keepPath,
      spec: layerSpecOf({
        digest: one,
        spec,
      },),
    },);
  }
  for (const template of older) {
    // oxlint-disable-next-line no-await-in-loop -- one record per removed template
    if (await pathExists(template.path,))
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one record per removed template
    await removeWindowsDevToolsReleaseRecord(template.path,);
  }
}

//endregion Naming
