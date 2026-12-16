import { defineConfig } from 'oxlint';
import { lintRules } from './src/lintRules.ts';

export default defineConfig({
  ignorePatterns: [
    'tests/fixtures/**',
  ],
  plugins: [
    'typescript',
    'eslint',
    'unicorn',
    'oxc',
  ],
  categories: {
    correctness: 'warn',
  },
  rules: lintRules(),
  env: {
    node: true,
    es2025: true,
    builtin: true,
  },
});
