// @ts-nocheck

// Multi-line content in a ternary branch is not indented an extra level.

declare const isWide: boolean;

const layout = isWide
  ? {
    columns: 3,
    gap: 16,
  }
  : {
    columns: 1,
    gap: 8,
  };
