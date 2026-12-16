const isNested = (d: unknown) => d !== null && typeof d === 'object';

/**
 * Whether an array or object prints on a single line. Arrays and objects collapse when they are short and
 * hold no nested arrays or objects. An array with a single item may also collapse if that item does.
 */
function collapses (item: object): boolean {
  if (Array.isArray(item)) {
    const hasNesting = item.some(isNested);
    return (!hasNesting || (item.length === 1 && collapses(item[0]))) && JSON.stringify(item).length < 50;
  }
  const hasNesting = Object.values(item).some(isNested);
  return !hasNesting && JSON.stringify(item).length < 50;
}

/**
 * Serialize an item at a given nesting depth, which controls indentation.
 */
function serialize (item: unknown, depth: number): string {
  if (Array.isArray(item)) {
    if (!item.length) {
      return '[]';
    }
    const collapse = collapses(item);
    const indent = collapse ? '' : '  '.repeat(depth + 1);
    let output = collapse ? '[ ' : '[\n';
    for (let i = 0; i < item.length; i++) {
      if (i) {
        output += collapse ? ', ' : ',\n';
      }
      output += indent + serialize(item[i], depth + 1);
    }
    return output + (collapse ? ' ' : '\n' + '  '.repeat(depth)) + ']';
  }
  else if (item && typeof item === 'object') {
    if (!Object.values(item).length) {
      return '{}';
    }
    const collapse = collapses(item);
    const indent = collapse ? '' : '  '.repeat(depth + 1);
    const props = [];
    for (const [ key, val ] of Object.entries(item)) {
      if (val !== undefined) {
        props[props.length] = JSON.stringify(key) + ': ' + serialize(val, depth + 1);
      }
    }
    return (collapse ? '{ ' : '{\n') +
      indent + props.join(collapse ? ', ' : ',\n' + indent) +
      (collapse ? ' }' : '\n' + '  '.repeat(depth) + '}');
  }
  return JSON.stringify(item ?? null);
}

/**
 * Produce a more compact and hopefully more readable JSON serialization.
 *
 * @param item The target item to serialize.
 * @returns A stringification of the target item.
 */
export function printJson (item: unknown): string {
  return serialize(item, 0);
}
