# @borgar/codestyle

I have opinions on how my code should look. This is a capture of those.

- TS [dprint](https://dprint.dev/) settings
- TS [oxlint](https://oxc.rs/docs/guide/usage/linter) settings
- JSON dprint formatter plugin
- JSON printer for TS

Look at the `example.ts` to get a feel for what the code looks like.


## Install & use the dprint TS formatter

```sh
npm install --save-dev @borgar/codestyle dprint
```

Create a `dprint.json` in your project that extends the shared config:

```json
{
  "extends": "./node_modules/@borgar/codestyle/dprint.json",
  "includes": [ "src/**/*.ts" ]
}
```

You may then want to override settings:

```jsonc
{
  "extends": "./node_modules/@borgar/codestyle/dprint.json",
  "includes": [ "src/**/*.ts" ],
  "typescript": {
    // allow single line blocks
    "singleBodyPosition": "sameLine",
    // disallow trailing commas in multiline blocks
    "trailingCommas": "never"
  }
}
```

The config automatically excludes `node_modules`, `dist`, and `package-lock.json`.


## Install & use the dprint JSON formatter

```sh
npm install --save-dev @borgar/codestyle dprint
```

Create a `dprint.json` in your project that extends the shared config:

```json
{
  "extends": "./node_modules/@borgar/codestyle/dprint/json.json",
  "includes": [ "**/*.json" ]
}
```

The config automatically excludes `node_modules`, `dist`, and `package-lock.json`.




## Install & use the oxlint settings

```sh
npm install --save-dev @borgar/codestyle oxlint
```

Create a `oxlint.config.ts` in your project that extends the shared config:

```ts
import { defineConfig } from 'oxlint';
import { lintRules } from './src/lintRules.ts';

export default defineConfig({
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
```

The `lintRules` function can accept the following settings:

```
lintRules({
  // turn on/off the bulk of the rules
  eslint: true,
  // turn on/off rules for imports
  import: true,
  // turn on/off consistent-type-imports
  typescript: true,
})
```



## TS utility `printJson`

`printJson` serializes a value with the same layout rules as the nice JSON plugin:

```ts
import { printJson } from '@borgar/codestyle';

printJson({ a: 1, b: [ 1, null ] });
// {
//   "a": 1,
//   "b": [ 1, null ]
// }
```

The output is optimized to be readable but compact so this is mainly useful when you have a project that has a lot of JSON fixtures. Not necessarily what you want for your config files.



## Development

Building the plugin requires Rust and the Wasm target:

```sh
rustup target add wasm32-unknown-unknown
npm run build
npm run build:plugin
npm test
```

`npm run build` compiles `src` to `dist`. `npm test` runs the vitest tests in `src`, the Rust unit tests in
`plugins/nice-json/tests`, and checks the files in `tests/fixtures` with the shared config.
