/**
 The provider-neutral rule of what a finished, failed or interrupted dev-tools
 image bake removes.

 A bake that ends as it should keeps the image it made and removes only the
 temporary machine and its disk. A bake that fails or is interrupted removes
 everything it made: the image too, so no create finds a half-made or unwanted
 image, and the temporary machine and its disk. The backend turns each named
 resource into its own removal call.

 @module
 */

//region Shapes

/**
 One kind of cloud resource a bake creates and may remove.

 @example
 ```ts
 const resource: StoredImageBakeResource = 'image';
 ```
 */
export type StoredImageBakeResource = 'disk' | 'image' | 'machine';

//endregion Shapes

//region Removal rules

/**
 What one bake removes, in the order to attempt: on a failed or interrupted bake
 the image made as well as the temporary machine and its disk, and on a
 completed bake the temporary machine and its disk alone.

 @param completed - whether the bake made its image and finished every step

 @param imageCreated - whether this bake made an image

 @param machineCreated - whether this bake made, or may have left, a machine

 @returns the resources to remove, in attempt order

 @example
 ```ts
 storedImageBakeRemovals({ completed: false, imageCreated: true, machineCreated: true });
 // ['image', 'machine', 'disk']
 ```
 */
export function storedImageBakeRemovals({
  completed,
  imageCreated,
  machineCreated,
}: {
  readonly completed: boolean;
  readonly imageCreated: boolean;
  readonly machineCreated: boolean;
},): readonly StoredImageBakeResource[] {
  /**
   Resources collected so far, in the order they are removed.
   */
  const removals: StoredImageBakeResource[] = [];
  if ((!completed) && imageCreated)
    removals.push('image',);
  if (machineCreated)
    removals.push(
      'machine',
      'disk',
    );
  return removals;
}

//endregion Removal rules
