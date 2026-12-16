// @ts-nocheck

// There is no space between a tag and its template.

declare function tag (strings: TemplateStringsArray, ...values: unknown[]): string;

const text = tag`hello`;
