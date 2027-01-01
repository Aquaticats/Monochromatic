/**
 The names mvm itself writes under an images folder: the file every fixed image
 downloads and the template it bakes, plus the installers mvm caches beside
 them. A migration reads these to tell mvm's files from a person's.

 @module
 */

import {
  CACHYOS_DEV_TOOLS_IMAGES,
  CACHYOS_PLAIN_IMAGES,
} from './cachyos-server-edition.ts';
import {
  type FixedImageSpec,
  IMAGES,
  type ImageSpec,
  VIRTIO_WIN_FILENAME,
  WINDOWS_PLAIN_IMAGES,
  WINFSP_FILENAME,
} from './registry.ts';

//region Names

/**
 The file names one registry image brings: the image mvm downloads, and the
 template it bakes from it.

 @param spec - one entry of {@link IMAGES}

 @returns the downloaded file's name and the baked template's name

 @example
 ```ts
 imageFileNamesOf(IMAGES['ubuntu']);
 // => ['resolute-server-cloudimg-amd64.img', 'template-ubuntu.qcow2']
 ```
 */
function imageFileNamesOf(spec: ImageSpec,): readonly string[] {
  if (spec.osFamily === 'reactos')
    return [];
  return [
    spec.fileName,
    spec.templateFileName,
  ];
}

/**
 The name of the template mvm bakes from one registry image.

 @param spec - one entry of {@link IMAGES}

 @returns the baked template's file name, or none for the ReactOS image, whose
 templates are named by build

 @example
 ```ts
 templateFileNameOf(IMAGES['ubuntu']); // ['template-ubuntu.qcow2']
 ```
 */
function templateFileNameOf(spec: ImageSpec,): readonly string[] {
  if (spec.osFamily === 'reactos')
    return [];
  return [spec.templateFileName,];
}

/**
 Names of every file mvm downloads or bakes into an images folder: the cloud
 images and installer ISOs of the registry, the undated template each registry
 image had before dated names, and the installers it caches beside them.

 Files outside this set can be templates a person made or artifacts that mvm
 no longer downloads. The migration leaves those files in place (`move-images-into-the-cache-folder.ts`).

 The ReactOS image adds no name here: its files are named by build, and the files
 `reactos-templates.ts` removes from the cache folder are only those whose names
 begin with the prefixes that module writes. No earlier mvm kept a ReactOS file
 in the data folder this set is read against.
 */
export const IMAGE_FILE_NAMES_MVM_MADE: ReadonlySet<string> = new Set([
  ...allFixedImages()
    .flatMap(imageFileNamesOf),
  VIRTIO_WIN_FILENAME,
  WINFSP_FILENAME,
],);

/**
 Names of the undated templates mvm baked before dated names, which a guest's disk
 may record as the file it was made from.

 They are the only files a move leaves a link behind for: a downloaded image is
 the backing file of nothing, and a bake's own disk is temporary
 (`move-images-into-the-cache-folder.ts`). Dated templates are baked directly in
 the cache folder and are never moved from the data folder.
 */
export const TEMPLATE_FILE_NAMES_MVM_BAKES: ReadonlySet<string> = new Set(
  allFixedImages()
    .flatMap(templateFileNameOf),
);

/**
 Every fixed image of this package: the registry entries, the plain Windows
 entries, which stay out of {@link IMAGES} so an update renews the dev-tools
 layer without installing Windows again, and the CachyOS plain and dev-tools
 entries for every x86-64 level.

 @returns every fixed image specification

 @example
 ```ts
 allFixedImages(); // [alpine, fedora, ubuntu, windows, windows-desktop, windows-plain, windows-desktop-plain, ...]
 ```
 */
function allFixedImages(): readonly FixedImageSpec[] {
  return [
    ...Object.values(IMAGES,),
    ...Object.values(WINDOWS_PLAIN_IMAGES,),
    ...Object.values(CACHYOS_PLAIN_IMAGES,),
    ...Object.values(CACHYOS_DEV_TOOLS_IMAGES,),
  ].filter(function isFixed(spec,): spec is FixedImageSpec {
    return spec.osFamily !== 'reactos';
  },);
}

//endregion Names
