/** Actual-browser acceptance of the text contrast reader that browser tests share. @module */
import { expect, test, } from '@playwright/test';

import { textContrastAgainstItsBackground, } from './text-contrast-fixture-for-browser-tests.ts';

/**
 Contrast ratio of black text on white, the highest WCAG 2 knows.
 */
const BLACK_ON_WHITE = 21;

test('reads black on white and white on black, and says which side is darker', async ({ page, },) => {
  await page.setContent(
    '<!doctype html><body style="background:#fff;color:#000"><p id="day">day</p>'
      + '<p id="night" style="background:#000;color:#fff">night</p>',
  );
  const day = await page.locator('#day',).evaluate(textContrastAgainstItsBackground,);
  const night = await page.locator('#night',).evaluate(textContrastAgainstItsBackground,);
  expect(day.ratio,).toBeCloseTo(BLACK_ON_WHITE, 1,);
  expect(day.backgroundIsDarker,).toBe(false,);
  expect(night.ratio,).toBeCloseTo(BLACK_ON_WHITE, 1,);
  expect(night.backgroundIsDarker,).toBe(true,);
},);

test('finds the background outside a shadow root and behind a slot, and mixes a translucent layer', async ({ page, },) => {
  await page.setContent(
    '<!doctype html><body style="background:#000;color:#000"><div id="host"><em id="slotted">light</em></div>'
      + '<div style="background:rgb(255 255 255 / 50%)"><p id="veiled">veiled</p></div>',
  );
  await page.locator('#host',).evaluate(function addShadowTree(host,) {
    host.attachShadow({ mode: 'open', },).innerHTML =
      '<div style="background:#fff"><slot></slot><span id="inside">inside</span></div>';
  },);
  const inside = await page.locator('#inside',).evaluate(textContrastAgainstItsBackground,);
  const slotted = await page.locator('#slotted',).evaluate(textContrastAgainstItsBackground,);
  const veiled = await page.locator('#veiled',).evaluate(textContrastAgainstItsBackground,);
  expect(inside.ratio,).toBeCloseTo(BLACK_ON_WHITE, 1,);
  // Slotted text is painted inside the slot's white box, not straight on the black body.
  expect(slotted.ratio,).toBeCloseTo(BLACK_ON_WHITE, 1,);
  // Half white over black is a middle gray, far from both ends.
  expect(veiled.ratio,).toBeGreaterThan(4,);
  expect(veiled.ratio,).toBeLessThan(7,);
},);

test('refuses to judge text with nothing opaque behind it', async ({ page, },) => {
  await page.setContent('<!doctype html><body><p>unpainted</p>',);
  let refusal = '';
  try {
    await page.locator('p',).evaluate(textContrastAgainstItsBackground,);
  }
  catch (error) {
    refusal = String(error,);
  }
  expect(refusal,).toContain('nothing opaque is painted behind the text',);
},);
