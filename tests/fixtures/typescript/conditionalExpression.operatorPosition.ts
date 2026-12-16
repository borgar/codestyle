// @ts-nocheck

// When a ternary breaks over lines, `?` and `:` start the new lines.

declare const isEnabled: boolean;

const label = isEnabled
  ? 'The feature is enabled for every user in this workspace'
  : 'The feature is disabled for every user in this workspace';
