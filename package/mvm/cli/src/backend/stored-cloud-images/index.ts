/**
 The provider-neutral rules keeping a cloud backend's dev-tools image: which
 stored image a create may use, which images are expired, one bake per backend
 at a time, and what a failed or interrupted bake removes.

 Every rule takes time as an argument, names no provider, and leaves provider
 calls to the backend that uses it.

 @module
 */

export * from './expired-images-that-stayed.ts';
export * from './stored-image-bake-cleanup.ts';
export * from './stored-image-bake-lock.ts';
export * from './stored-image-lifetime.ts';
export * from './stored-image-recipe-choice.ts';
