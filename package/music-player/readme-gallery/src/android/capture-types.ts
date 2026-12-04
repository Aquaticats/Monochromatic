/**
 The request one Android capture takes and the PNG one of its shots produced, kept apart from the run so the session
 driver can name them without importing the run.

 @example
 ```ts
 import type { CapturedAndroidPng, } from './capture-types.ts';
 ```

 @packageDocumentation
 */

/**
 What an Android capture needs: the app, the two libraries, and where its files go.
 */
export type AndroidCaptureRequest = {
  /**
   The debug APK the capture installs, which `//package/music-player/android-app:build` writes.
   */
  readonly apkPath: string;
  /**
   Directory the gallery library was written into by the `library` task.
   */
  readonly galleryLibrary: string;
  /**
   Directory the loose-only library was written into by the `library` task.
   */
  readonly looseLibrary: string;
  /**
   Session label to run alone, or the empty string to run every session.
   */
  readonly only: string;
  /**
   Directory every artifact of the capture goes below.
   */
  readonly outRoot: string;
  /**
   Directory the emulators, their AVDs and their logs go below.
   */
  readonly scratchRoot: string;
};

/**
 One PNG the Android capture produced, with the rectangle it kept.
 */
export type CapturedAndroidPng = {
  /**
   The crop geometry the file was cut with, `<width>x<height>+<x>+<y>`.
   */
  readonly crop: string;
  /**
   The PNG file the shot was written to.
   */
  readonly file: string;
  /**
   The image's name without an extension, which the table finds it by.
   */
  readonly name: string;
  /**
   The width the README must show the file at, in CSS pixels.
   */
  readonly displayWidthCss: number;
  /**
   The file's height in pixels, which the crop decides.
   */
  readonly pixelHeight: number;
  /**
   The file's width in pixels, which the crop decides.
   */
  readonly pixelWidth: number;
};
