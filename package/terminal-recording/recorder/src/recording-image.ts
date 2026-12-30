/**
 Content-addressed reference and build inputs of the recording container image.

 The tag hashes this checkout's Containerfile text and the build arguments the
 image build receives, so two checkouts with different Containerfiles or lock
 values never overwrite each other's image. The image build and the recorder
 both read the same plan from here.
 */

import {
  createHash,
} from 'node:crypto';
import {
  access,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  recordingImageBuildArguments,
} from './recording-image-build-arguments.ts';
import {
  readTextFile,
} from './recording-image-locked-inputs.ts';

/**
 Image repository the recording image is tagged in.
 */
export const RECORDING_IMAGE_REPOSITORY =
  'localhost/monochromatic/terminal-recording';

/**
 Package folder whose Containerfile builds the recording image.
 */
const RECORDER_PACKAGE_PATH = 'package/terminal-recording/recorder';

/**
 File name of the recording image's Containerfile.
 */
const RECORDING_CONTAINERFILE_NAME = 'Containerfile';

/**
 Marker file naming a checkout root.
 */
const CHECKOUT_MARKER = 'pants.toml';

/**
 Build inputs and reference of one checkout's recording image.
 */
export type RecordingImageBuildPlan = {
  /**
   Absolute path of the checkout's recording Containerfile.
   */
  readonly containerfilePath: string;
  /**
   Absolute path of the folder the image build uses as its context.
   */
  readonly contextDirectory: string;
  /**
   Text of the recording Containerfile.
   */
  readonly containerfileText: string;
  /**
   Podman build arguments carrying every locked input the image installs.
   */
  readonly buildArguments: readonly string[];
  /**
   Content-addressed image reference including the digest tag.
   */
  readonly reference: string;
};

/**
 Names the recording image after the Containerfile text and build arguments.

 @param containerfileText - text of the checkout's Containerfile

 @param buildArguments - build arguments the image build receives

 @returns `<repository>:<sha256 digest of both inputs>`

 @example
 ```ts
 const reference = recordingImageReferenceOfInputs({
   containerfileText: 'FROM scratch\n',
   buildArguments: ['--build-arg', 'X=1'],
 });
 ```
 */
export function recordingImageReferenceOfInputs({
  containerfileText,
  buildArguments,
}: {
  readonly containerfileText: string;
  readonly buildArguments: readonly string[];
},): string {
  /**
   SHA-256 of the canonical build input document.
   */
  const digest = createHash('sha256',)
    .update(JSON.stringify({
      containerfileText,
      buildArguments,
    },),)
    .digest('hex',);
  return `${RECORDING_IMAGE_REPOSITORY}:${digest}`;
}

/**
 Computes one checkout's recording image build plan.

 @param repositoryRoot - checkout root holding the Containerfile and lock files

 @returns paths, Containerfile text, build arguments and content-addressed reference

 @example
 ```ts
 const plan = await recordingImageBuildPlan({ repositoryRoot: process.cwd() });
 ```
 */
export async function recordingImageBuildPlan({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): Promise<RecordingImageBuildPlan> {
  /**
   Recorder package folder that serves as the build context.
   */
  const contextDirectory = join(
    repositoryRoot,
    RECORDER_PACKAGE_PATH,
  );
  /**
   Absolute path of the recording Containerfile.
   */
  const containerfilePath = join(
    contextDirectory,
    RECORDING_CONTAINERFILE_NAME,
  );
  /**
   Text of the recording Containerfile.
   */
  const containerfileText = await readTextFile(containerfilePath,);
  /**
   Podman build arguments read from this checkout's lock files.
   */
  const buildArguments = await recordingImageBuildArguments({ repositoryRoot, },);
  return {
    containerfilePath,
    contextDirectory,
    containerfileText,
    buildArguments,
    reference: recordingImageReferenceOfInputs({
      containerfileText,
      buildArguments,
    },),
  };
}

/**
 Builds the shared image builder's command-line arguments for one plan.

 @param plan - one checkout's recording image build plan

 @param boundingFlags - memory and CPU flags the shared builder passes to `podman build`

 @returns arguments after the shared image builder program name

 @example
 ```ts
 const args = recordingImageBuilderArguments({ plan, boundingFlags: ['--bounding-flag=--memory=2g'] });
 ```
 */
export function recordingImageBuilderArguments({
  plan,
  boundingFlags,
}: {
  readonly plan: RecordingImageBuildPlan;
  readonly boundingFlags: readonly string[];
},): readonly string[] {
  return [
    '--image',
    plan.reference,
    '--containerfile',
    plan.containerfilePath,
    '--context',
    plan.contextDirectory,
    ...boundingFlags,
    '--',
    ...plan.buildArguments,
  ];
}

/**
 Checks whether a file exists at a path.

 @param path - file path to check

 @returns whether the path can be accessed

 @example
 ```ts
 const present = await fileExists('/repo/pants.toml');
 ```
 */
async function fileExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (((typeof error) === 'object')
      && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Finds the checkout root holding `pants.toml` at or above a starting folder.

 @param startDirectory - folder to start walking upward from

 @returns checkout root

 @example
 ```ts
 const root = await findRecordingCheckoutRoot('/repo/package/terminal-recording/recorder');
 ```
 */
async function findRecordingCheckoutRoot(startDirectory: string,): Promise<string> {
  /**
   Starting folder in absolute form.
   */
  const start = resolve(startDirectory,);
  /**
   Current folder while walking upward.
   */
  for (let current = start; current.length > 0; current = dirname(current,)) {
    /**
     Marker file path in the current folder.
     */
    const marker = join(
      current,
      CHECKOUT_MARKER,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- the parent is checked only after its child.
    if (await fileExists(marker,))
      return current;
    /**
     Parent folder of the current one.
     */
    const parent = dirname(current,);
    if (parent === current)
      break;
  }
  throw new RecordingEnvironmentError(
    `cannot find a checkout root holding ${CHECKOUT_MARKER} above ${start}`,
  );
}

/**
 Resolves the default recording image reference from one checkout's build inputs.

 @param checkoutRoot - checkout root, or absent to find the root of this recorder copy

 @returns `<repository>:<digest tag>` built from this checkout's Containerfile and build arguments

 @example
 ```ts
 const image = await defaultRecordingImage();
 ```
 */
export async function defaultRecordingImage({
  checkoutRoot,
}: {
  readonly checkoutRoot?: string;
} = {},): Promise<string> {
  /**
   Checkout root whose inputs decide the image reference.
   */
  const root = checkoutRoot
    ?? await findRecordingCheckoutRoot(import.meta.dirname,);
  /**
   Build plan of that checkout.
   */
  const plan = await recordingImageBuildPlan({ repositoryRoot: root, },);
  return plan.reference;
}
