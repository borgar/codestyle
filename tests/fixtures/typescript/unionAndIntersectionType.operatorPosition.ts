// @ts-nocheck

// When a union breaks over lines, `|` stays at the end of the line.

type Status =
  'pending-approval-from-the-administrator' |
  'approved-by-the-administrator' |
  'rejected-by-the-administrator';
