/**
 Screenshots as pixels: loading a PNG through ImageMagick and comparing two screenshots.
 
 @example
 ```ts
 import { diffBox, loadImage, } from './image.ts';
 
 const delta = diffBox({ a: await loadImage(first,), b: await loadImage(second,), },);
 ```
 
 @packageDocumentation
 */

export * from './image-pixels.ts';
export * from './image-compare.ts';
