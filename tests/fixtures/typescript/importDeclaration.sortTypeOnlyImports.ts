// @ts-nocheck

// Type-only named imports sort with the others. With `sortNamedImports: "maintain"`, the written order stays.

import { readFile, type PathLike } from 'node:fs';

declare const path: PathLike;
readFile(path, () => {});
