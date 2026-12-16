// @ts-nocheck

// When a ternary breaks, the condition and each branch go on separate lines.

declare const isEnabled: boolean;

const label = isEnabled
  ? 'The feature is enabled for every user in this workspace'
  : 'The feature is disabled for every user in this workspace';
