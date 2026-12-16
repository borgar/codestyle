// @ts-nocheck

// Would sort type-only imports separately. With `sortImportDeclarations: "maintain"`, the written order stays.

import type { Apple } from './apple.ts';
import { mango } from './mango.ts';
import type { Zebra } from './zebra.ts';

export const all: [ Apple, Zebra ] = mango();
