import { describe, expect, test } from 'vitest';
import { printJson } from './printJson.ts';

describe('printJson', () => {
  describe('primitives', () => {
    test('strings are quoted', () => {
      expect(printJson('hello')).toBe('"hello"');
    });

    test('strings escape special characters', () => {
      expect(printJson('a "b" c')).toBe('"a \\"b\\" c"');
      expect(printJson('line\nbreak')).toBe('"line\\nbreak"');
    });

    test('numbers are stringified', () => {
      expect(printJson(42)).toBe('42');
      expect(printJson(-1.5)).toBe('-1.5');
      expect(printJson(0)).toBe('0');
    });

    test('booleans are stringified', () => {
      expect(printJson(true)).toBe('true');
      expect(printJson(false)).toBe('false');
    });

    test('null is stringified', () => {
      expect(printJson(null)).toBe('null');
    });
  });

  describe('arrays', () => {
    test('empty array', () => {
      expect(printJson([])).toBe('[]');
    });

    test('short flat array collapses to one line', () => {
      expect(printJson([ 1, 2, 3 ])).toBe('[ 1, 2, 3 ]');
    });

    test('single-element array with object collapses if short', () => {
      expect(printJson([ { a: 1 } ])).toBe('[ { "a": 1 } ]');
    });

    test('single-element array expands if its item does', () => {
      expect(printJson([ { a: [ 1 ] } ])).toBe('[\n  {\n    "a": [ 1 ]\n  }\n]');
    });

    test('nested empty array collapses', () => {
      expect(printJson([ [] ])).toBe('[ [] ]');
    });

    test('null is a scalar', () => {
      expect(printJson([ 1, null ])).toBe('[ 1, null ]');
    });

    test('multi-element array of objects expands', () => {
      expect(printJson([ { a: 1 }, { b: 2 } ])).toBe(
        '[\n  { "a": 1 },\n  { "b": 2 }\n]',
      );
    });

    test('long flat array expands', () => {
      const arr = [ 'aaaaaaaaaa', 'bbbbbbbbbb', 'cccccccccc', 'dddddddddd' ];
      expect(printJson(arr)).toBe(
        '[\n  "aaaaaaaaaa",\n  "bbbbbbbbbb",\n  "cccccccccc",\n  "dddddddddd"\n]',
      );
    });

    test('correctly deals with sparse arrays', () => {
      // eslint-disable-next-line no-sparse-arrays
      expect(printJson([ 1, , 1, 1, , ])).toBe(
        '[ 1, null, 1, 1, null ]',
      );
    });
  });

  describe('objects', () => {
    test('empty object', () => {
      expect(printJson({})).toBe('{}');
    });

    test('short flat object collapses to one line', () => {
      expect(printJson({ a: 1, b: 2 })).toBe('{ "a": 1, "b": 2 }');
    });

    test('null values are scalars', () => {
      expect(printJson({ a: 1, c: null })).toBe('{ "a": 1, "c": null }');
    });

    test('object with nested empty array expands', () => {
      expect(printJson({ a: [] })).toBe('{\n  "a": []\n}');
    });

    test('object with nested object expands', () => {
      expect(printJson({ a: { b: 1 } })).toBe('{\n  "a": { "b": 1 }\n}');
    });

    test('undefined property values are omitted', () => {
      expect(printJson({ a: 1, b: undefined, c: 2 })).toBe('{ "a": 1, "c": 2 }');
    });

    test('long flat object expands', () => {
      const obj = {
        longKeyOne: 'longValueOne',
        longKeyTwo: 'longValueTwo',
        longKeyThree: 'longValueThree',
      };
      expect(printJson(obj)).toBe(
        '{\n  "longKeyOne": "longValueOne",\n  "longKeyTwo": "longValueTwo",\n  "longKeyThree": "longValueThree"\n}',
      );
    });
  });

  describe('nesting and indentation', () => {
    test('nested structure uses 2-space indentation per level', () => {
      const input = { outer: { inner: [ 'aaaaaaaaaaaaaaaaaaaa', 'bbbbbbbbbbbbbbbbbbbb', 'cccccccccccccccccccc' ] } };
      expect(printJson(input)).toBe(
        '{\n  "outer": {\n    "inner": [\n      "aaaaaaaaaaaaaaaaaaaa",\n      "bbbbbbbbbbbbbbbbbbbb",\n      "cccccccccccccccccccc"\n    ]\n  }\n}',
      );
    });
  });
});
