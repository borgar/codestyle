// @ts-nocheck

// Nested conditional types are indented one level deeper than their parent.

type Describe<T> = T extends string
  ? 'string'
  : T extends number
    ? 'number'
    : T extends boolean
      ? 'boolean'
      : 'something else entirely, which makes this type too long for one line';
