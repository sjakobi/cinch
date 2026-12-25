// Lightweight display highlighting for Cinch source on the landing page.
// It splits text into spans for colour only; the text itself is unchanged.
//
// The keyword sets mirror the tree-sitter grammar's reserved and contextual
// words (tooling/tree-sitter-cinch/grammar.js): retired forms (`record`,
// `refine`, `using`, `stage`, `macro`, `generate`, `rewrite`, `when`,
// `upgrade`, `machine`, `contract`, `refines`, `implicit`) are gone.
const keywords = [
  'module', 'import', 'export', 'as', 'use',
  'data', 'codata', 'type', 'opaque', 'effect', 'signature', 'instance',
  'named', 'foreign', 'ccall', 'component', 'prim', 'law', 'open',
  'extend', 'infix', 'infixl', 'infixr', 'proof', 'spec', 'corec', 'meta',
  'fact', 'scoped', 'snapshot', 'table', 'lattice', 'attr', 'rule', 'lint',
  'test', 'quote-decls', 'quote-type', 'quote-instance', 'quote-value',
  'forall', 'Sigma', 'in', 'let', 'letrec', 'where', 'of', 'via', 'if',
  'then', 'else', 'case', 'do', 'handle', 'with', 'return', 'resume',
  'deriving', 'hiding', 'erased', 'own', 'unsafe', 'when', 'uses', 'immarg',
  'family', 'into', 'llvm', 'wasm', 'asm', 'clr', 'jvm',
];
const keywordPattern = keywords.map((k) => k.replace(/-/g, '\\-')).join('|');
// A keyword is a whole word: a sigil right after it makes a name (`if?`).
const keywordBoundary = "(?![A-Za-z0-9_'!?-])";
const splitter = new RegExp(
  `(--[^\\n]*|"[^"\\n]*"|'[^'\\n]'|\\b(?:${keywordPattern})\\b${keywordBoundary}|\\b[A-Z][A-Za-z0-9_'!?]*\\b|\\b\\d+\\b)`,
  'g',
);
const keywordTest = new RegExp(`^(?:${keywordPattern})$`);

export interface Token { text: string; kind?: 'comment' | 'string' | 'number' | 'type' | 'keyword'; }

export function tokenize(code: string): Token[] {
  return code.split(splitter).filter((part) => part !== '').map((text) => ({
    text,
    kind: text.startsWith('--') ? 'comment'
      : text.startsWith('"') || (text.startsWith("'") && text.length === 3) ? 'string'
      : /^\d+$/.test(text) ? 'number'
      : /^[A-Z]/.test(text) ? 'type'
      : keywordTest.test(text) ? 'keyword'
      : undefined,
  }));
}
