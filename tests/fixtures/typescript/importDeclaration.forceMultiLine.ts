// @ts-nocheck

// Named imports are not forced onto several lines.

import { readFile, writeFile, mkdir } from 'node:fs/promises';

await mkdir('out');
await writeFile('out/a.txt', await readFile('a.txt'));
