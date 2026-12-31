// Formats a style with Prettier, which is only loaded when there is something to format.

// Prettier writes property names in lowercase, but XAML's own, such as `HorizontalAlignment`,
// only work as they are. Written as variables, they are left alone.
const MARK = '--xaml-';
const inCode = (text, change) =>
  text.replace(/\/\*[\s\S]*?\*\/|"[^"\n]*"|'[^'\n]*'|[^/"']+|[\s\S]/g, (part) => (/^(\/\*|["'])/.test(part) ? part : change(part)));

/** Rejects if the style can't be read, for example because a bracket is missing. */
export async function formatStyle(text, indent) {
  const { formatCss } = await import('./prettier.js');
  // The start of a declaration: after a bracket, a semicolon or a comment.
  const marked = inCode(text, (code) => code.replace(/(^|[{;])(\s*)([A-Z]\w*)(\s*:(?![^{};]*\{))/g, `$1$2${MARK}$3$4`));
  const out = await formatCss(marked, { useTabs: indent === '\t', tabWidth: indent === '\t' ? 4 : indent.length, printWidth: 120 });
  return out.replaceAll(MARK, '');
}
