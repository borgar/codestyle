// @ts-nocheck

// Templates tagged `css`, `html`, `sql`, and so on are formatted by the matching dprint plugin.
// No such plugin is loaded, so these templates are left as written.

declare function sql (strings: TemplateStringsArray, ...values: unknown[]): string;

const query = sql`SELECT   *   FROM users`;
