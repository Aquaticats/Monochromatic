import { hHtml as $, } from '@monochromatic-dev/hyperscript-core';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

await describe({
  name: 'camelToKebab via $ style serialization',
  children: [
    it({
      name: 'lowercases and dashes a single interior capital (flexDirection)',
      fn: async () => {
        expect($({ tag: 'div', style: { flexDirection: 'row', }, },),).toBe(
          '<div style="flex-direction:row"></div>',
        );
      },
    },),
    it({
      name: 'dashes backgroundColor',
      fn: async () => {
        expect($({ tag: 'div', style: { backgroundColor: 'red', }, },),).toBe(
          '<div style="background-color:red"></div>',
        );
      },
    },),
    it({
      name: 'leaves an all-lowercase property unchanged (display)',
      fn: async () => {
        expect($({ tag: 'div', style: { display: 'flex', }, },),).toBe(
          '<div style="display:flex"></div>',
        );
      },
    },),
    it({
      name: 'emits a leading dash for a leading capital',
      fn: async () => {
        expect($({ tag: 'div', style: { WebkitTransform: 'none', }, },),).toBe(
          '<div style="-webkit-transform:none"></div>',
        );
      },
    },),
    it({
      name: 'dashes a trailing capital',
      fn: async () => {
        expect($({ tag: 'div', style: { fooB: 'x', }, },),).toBe(
          '<div style="foo-b:x"></div>',
        );
      },
    },),
    it({
      name: 'dashes each of consecutive capitals',
      fn: async () => {
        expect($({ tag: 'div', style: { aBC: 'x', }, },),).toBe(
          '<div style="a-b-c:x"></div>',
        );
      },
    },),
    it({
      name: 'maps an empty property name to an empty kebab string',
      fn: async () => {
        expect($({ tag: 'div', style: { '': 'red', }, },),).toBe(
          '<div style=":red"></div>',
        );
      },
    },),
    it({
      name: 'leaves already-kebab input unchanged',
      fn: async () => {
        expect($({ tag: 'div', style: { 'flex-direction': 'row', }, },),).toBe(
          '<div style="flex-direction:row"></div>',
        );
      },
    },),
    it({
      name: 'converts a long all-uppercase run in a single linear pass',
      fn: async () => {
        const runLength = 50_000;
        const property = 'A'.repeat(runLength,);
        const expectedDecl = '-a'.repeat(runLength,);
        expect($({ tag: 'div', style: { [property]: 'x', }, },),).toBe(
          `<div style="${expectedDecl}:x"></div>`,
        );
      },
    },),
  ],
},);

await describe({
  name: 'hHtml void elements',
  children: [
    it({
      name: 'rejects text on a void element',
      fn: async () => {
        expect(() => $({ tag: 'br', text: 'hello', },),)
          .toThrow('Void HTML element cannot have content',);
      },
    },),
    it({
      name: 'rejects html on a void element',
      fn: async () => {
        expect(() => $({ tag: 'br', html: '<b>x</b>', },),)
          .toThrow('Void HTML element cannot have content',);
      },
    },),
    it({
      name: 'rejects children on a void element',
      fn: async () => {
        expect(() => $({ tag: 'br', children: ['<b>x</b>',], },),)
          .toThrow('Void HTML element cannot have content',);
      },
    },),
    it({
      name: 'still renders a void element with no content',
      fn: async () => {
        expect($({ tag: 'br', },),).toBe('<br>',);
      },
    },),
  ],
},);

await describe({
  name: 'hHtml name validation',
  children: [
    it({
      name: 'rejects a tag name that breaks out of the tag syntax',
      fn: async () => {
        expect(() => $({ tag: 'div onclick="alert(1)"', text: 'x', },),)
          .toThrow('Invalid HTML tag name',);
      },
    },),
    it({
      name: 'rejects an empty tag name',
      fn: async () => {
        expect(() => $({ tag: '', text: 'x', },),).toThrow('Invalid HTML tag name',);
      },
    },),
    it({
      name: 'rejects an attribute name that breaks out of the attribute syntax',
      fn: async () => {
        expect(() => $({ tag: 'div', attrs: { 'onclick="alert(1)"': 'x', }, },),)
          .toThrow('Invalid HTML attribute name',);
      },
    },),
    it({
      name: 'rejects an uppercase attribute name',
      fn: async () => {
        expect(() => $({ tag: 'div', attrs: { onClick: 'x', }, },),)
          .toThrow('Invalid HTML attribute name',);
      },
    },),
    it({
      name: 'accepts lowercase, digit, and hyphen names',
      fn: async () => {
        expect($({
          tag: 'top-nav',
          attrs: { 'data-kind': 'ripe', 'aria-label': 'Pick', },
        },),)
          .toBe('<top-nav data-kind="ripe" aria-label="Pick"></top-nav>',);
      },
    },),
  ],
},);

await describe({
  name: 'hHtml content modes',
  children: [
    it({
      name: 'rejects text and html together',
      fn: async () => {
        expect(() => $({ tag: 'div', text: 'A', html: '<span>B</span>', },),)
          .toThrow('choose text or html',);
      },
    },),
    it({
      name: 'rejects text and children together',
      fn: async () => {
        expect(() => $({ tag: 'div', text: 'A', children: ['B',], },),)
          .toThrow('choose text or children',);
      },
    },),
    it({
      name: 'rejects html and children together',
      fn: async () => {
        expect(() => $({ tag: 'div', html: '<span>B</span>', children: ['C',], },),)
          .toThrow('choose html or children',);
      },
    },),
  ],
},);
