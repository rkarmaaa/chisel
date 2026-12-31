// Prettier, for CSS only. The editor loads it the first time it formats.
import { format } from 'prettier/standalone';
import * as postcss from 'prettier/plugins/postcss';

export const formatCss = (text, options) => format(text, { ...options, parser: 'css', plugins: [postcss] });
