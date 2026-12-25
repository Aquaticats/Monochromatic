/**
 Controls for the notes `planCloudOffers` writes when a container job leaves
 Beam's container sandbox out because the call names an image or a location.

 The price lists are fixtures and no provider is called.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  BACKENDS,
  imageExclusions,
  planCloudOffers,
} from '../../../dist/final/node/index.mjs';
import {
  fixtureBeamPriceListRead,
  fixtureCloudRunPriceListRead,
  fixtureGcloudPriceListRead,
} from '../price-lists/fixture.price-lists.ts';

//region Fixtures

/**
 The image a container call names, which Beam's container CLI cannot start from.
 */
const NAMED_IMAGE = 'docker.io/library/ubuntu:24.04';

/**
 The location a container call names, which Beam's container pool cannot take.
 */
const NAMED_LOCATION = 'us-central1';

/**
 Plans container or virtual-machine offers for one request.

 @param args - fields the request names

 @returns the offer plan
 */
async function plan({
  image,
  location,
  needs,
}: {
  readonly image?: string;
  readonly location?: string;
  readonly needs?: readonly 'own-kernel'[];
},): Promise<ReturnType<typeof planCloudOffers>> {
  return planCloudOffers({
    exclusions: imageExclusions({
      image: image ?? '',
      providers: {
        aws: await BACKENDS.aws.load(),
        beam: await BACKENDS.beam.load(),
        'beam-container': await BACKENDS['beam-container'].load(),
        gcloud: await BACKENDS.gcloud.load(),
        'gcloud-run': await BACKENDS['gcloud-run'].load(),
        libvirt: await BACKENDS.libvirt.load(),
        podman: await BACKENDS.podman.load(),
      },
    },),
    args: {
      name: 'dev-01',
      ...(image === undefined ? {} : { image, }),
      ...(location === undefined ? {} : { location, }),
      ...(needs === undefined ? {} : { needs, }),
    },
    beamPrices: await fixtureBeamPriceListRead(),
    cloudRunPrices: await fixtureCloudRunPriceListRead(),
    gcloudOffers: [],
    gcloudPrices: await fixtureGcloudPriceListRead(),
  },);
}

//endregion Fixtures

await describe({
  name: 'Beam container offer notes',
  children: [
    it({
      name: 'names the named image as why Beam container was left out',
      fn: async () => {
        const planned = await plan({ image: NAMED_IMAGE, },);
        expect(planned.offers.some(function isBeamContainer(offer,) {
          return offer.provider === 'beam-container';
        },),).toBe(false,);
        expect(planned.notes.join(' ',),).toContain('Beam (beam-container) was left out because the call names an image',);
        expect(planned.notes.join(' ',),).toContain('takes no image reference',);
      },
    },),
    it({
      name: 'names the named location as why Beam container was left out, with no image note',
      fn: async () => {
        const planned = await plan({ location: NAMED_LOCATION, },);
        expect(planned.offers.some(function isBeamContainer(offer,) {
          return offer.provider === 'beam-container';
        },),).toBe(false,);
        expect(planned.notes.join(' ',),).toContain('Beam was left out because the call names a location',);
        expect(planned.notes.join(' ',),).toContain('leaving --location out brings Beam back',);
        expect(planned.notes.join(' ',),).not.toContain('names an image',);
      },
    },),
    it({
      name: 'writes no Beam left-out note when Beam container is offered',
      fn: async () => {
        const planned = await plan({},);
        expect(planned.offers.some(function isBeamContainer(offer,) {
          return offer.provider === 'beam-container';
        },),).toBe(true,);
        expect(planned.notes.join(' ',),).not.toContain('Beam was left out',);
      },
    },),
    it({
      name: 'writes no Beam left-out note for a virtual-machine job naming an image or a location',
      fn: async () => {
        const withImage = await plan({
          image: NAMED_IMAGE,
          needs: ['own-kernel',],
        },);
        expect(withImage.notes.join(' ',),).not.toContain('Beam was left out',);
        expect(withImage.notes.join(' ',),).not.toContain('container sandbox',);
        const withLocation = await plan({
          location: NAMED_LOCATION,
          needs: ['own-kernel',],
        },);
        expect(withLocation.notes.join(' ',),).not.toContain('Beam was left out',);
        expect(withLocation.notes.join(' ',),).not.toContain('container sandbox',);
      },
    },),
    it({
      name: 'names both the image and the location when a container call names both',
      fn: async () => {
        const planned = await plan({
          image: NAMED_IMAGE,
          location: NAMED_LOCATION,
        },);
        expect(planned.notes.join(' ',),).toContain('names an image',);
        expect(planned.notes.join(' ',),).toContain('names a location',);
      },
    },),
  ],
},);
