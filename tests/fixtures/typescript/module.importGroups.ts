// @ts-nocheck

// Imports are not split into groups.

import { readFile } from 'node:fs/promises';
import { apple } from './apple.ts';
import { join } from 'node:path';

await readFile(join('a', apple));
