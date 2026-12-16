// @ts-nocheck

// Expressions in JSX braces have no spaces inside the braces.

declare const name: string;

export const Greeting = () => <span>Hello, {name}</span>;
