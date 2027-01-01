// The parts of CodeMirror the editor uses. After a change: npm ci && npm run build
export { acceptCompletion, autocompletion, closeBrackets, closeBracketsKeymap, completionKeymap, completionStatus, startCompletion } from '@codemirror/autocomplete';
export { defaultKeymap, indentLess, indentMore, toggleComment } from '@codemirror/commands';
export { css } from '@codemirror/lang-css';
export { bracketMatching, HighlightStyle, indentOnInput, indentUnit, syntaxHighlighting, syntaxTree } from '@codemirror/language';
export { closeSearchPanel, findNext, findPrevious, getSearchQuery, highlightSelectionMatches, replaceAll, replaceNext, search, searchKeymap, SearchQuery, setSearchQuery } from '@codemirror/search';
export { Compartment, EditorState, Prec } from '@codemirror/state';
export { drawSelection, EditorView, highlightActiveLine, highlightActiveLineGutter, keymap, lineNumbers, runScopeHandlers } from '@codemirror/view';
export { tags } from '@lezer/highlight';
