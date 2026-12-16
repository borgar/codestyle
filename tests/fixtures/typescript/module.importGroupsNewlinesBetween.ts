// @ts-nocheck

// Would put a blank line between import groups. No groups are set, so this has no effect.

import { readFile } from 'node:fs/promises';
import { apple } from './apple.ts';

await readFile(apple);
