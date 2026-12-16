// @ts-nocheck

// Nested ternaries are indented one level deeper than their parent.

declare const size: number;

const label = size < 10
  ? 'small'
  : size < 100
    ? 'medium'
    : 'large';
