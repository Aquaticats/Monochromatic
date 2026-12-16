/**
 OVHcloud's signed request and its resource calls, re-exported for a check that
 reads the built entry rather than the sources.

 These two export blocks lived in the package's own `src/index.ts` until that file
 reached its `eslint/max-lines` budget: the resource calls grew one name, the
 answer a check reads as OVHcloud sent it, and the budget has no room for another
 line. Splitting the two request-level groups into this module gives the package
 entry room again and leaves what each name is for in the block's own doc.

 @module
 */

/**
 OVHcloud request signing, masking and error type, exposed for built-artifact
 verification.

 @internal
 */
export {
  AUTH_TIME_PATH,
  forgetServerClockOffset,
  MASKED_PROJECT,
  maskProjectId,
  OvhApiError,
  ovhRequest,
  signRequest,
  signaturePayload,
} from './api.ts';
/**
 OVHcloud resource calls, exposed for built-artifact verification.

 @internal
 */
export {
  createInstance,
  createSnapshot,
  createSshKey,
  deleteInstance,
  deleteSnapshot,
  getImage,
  getInstance,
  getRegion,
  listFlavors,
  listImages,
  listInstances,
  listQuotas,
  listRegionNames,
  listSnapshots,
  listSshKeys,
  readInstanceAnswer,
} from './api-resources.ts';
