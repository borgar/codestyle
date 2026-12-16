// @ts-nocheck

// Syntax errors inside embedded templates are reported.
// No plugin for the embedded language is loaded, so this template is not checked.

declare function css (strings: TemplateStringsArray, ...values: unknown[]): string;

const style = css`color: red; {{ not valid css`;
