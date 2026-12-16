// @ts-nocheck

// Named imports written over several lines stay that way.

import {
  readFile,
  writeFile,
} from 'node:fs/promises';

await writeFile('b.txt', await readFile('a.txt'));
