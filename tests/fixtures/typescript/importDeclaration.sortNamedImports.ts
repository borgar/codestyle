// @ts-nocheck

// Named imports keep their written order.

import { writeFile, readFile, mkdir } from 'node:fs/promises';

await mkdir('out');
await writeFile('out/a.txt', await readFile('a.txt'));
