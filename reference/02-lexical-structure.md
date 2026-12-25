# Lexical structure and layout

Cinch turns source text into tokens, infers layout blocks from indentation, and resolves operator precedence before typechecking. Whitespace around hyphens (`-`), slashes (`/`), colons (`:`), and dots (`.`) determines whether they join identifiers, separate operators, ascribe types, or project fields.

# Identifiers and keywords

Value identifiers and module names begin with an ASCII lowercase letter or `_` (module paths use lowercase kebab-case segments separated by `/`). Constructor and type names begin with an ASCII uppercase letter. Subsequent characters in both namespaces may include ASCII letters, digits, underscores, apostrophes (`'`), and trailing sigils (`!` or `?`). Non-ASCII characters are rejected outside comments and string or character literals.

## Tight punctuation discipline

Four characters change meaning depending on whether whitespace touches them:

| Character | Attached (tight) | Spaced or leading |
| --- | --- | --- |
| `-` | `foo-bar` (kebab identifier), `-42` (negative literal) | `a - b`, `x-1` (subtraction; digits never glue across `-`) |
| `/` | `list/words`, `data/list/List`, `semigroup/(<>)` (module path) | `a / b`, `n/2`, `/=`, `</>` (division and operators) |
| `:` | `x: T`, `Circle: Nat -> Shape`, `(0: U128)` (type annotation) | `x : xs`, `1 : Nil`, `(:)`, `:=`, `::` (list cons and operators) |
| `.` | `p.x`, `user.address.city`, `(f y).x` (field projection) | `.name`, `.user.city`, `..`, `forall a. ...` (first-class optic, spread, quantifier dot) |

Exact lexer rules for each character:

- **Trailing sigils (`!`, `?`):** Sigils glue onto a preceding name (such as `print!` or `read!?`), whereas whitespace before either sigil starts an operator (compare `x!=y` and `x != y` in the table below).
- **Tight `-`:** A hyphen joins two parts into one identifier when no whitespace touches it and the next character is a letter, underscore, apostrophe (`'`), or sigil (`!` or `?`).
- **Tight `/`:** An attached slash qualifies a module path (such as `data/list/map` or `semigroup/(<>)`), even if a segment matches a keyword. Separate division with spaces (`bytes / stride`); if `bytes/stride` names a local variable instead of a module, the checker suggests spacing it.
- **Tight `:`:** A single `:` immediately after an identifier or closing delimiter (right parenthesis, bracket, brace, or quote) lexes as type ascription; after whitespace or an opening delimiter it lexes as list cons. Multi-character colons (`::`, `:=`) always lex as operators, and multi-line headers must keep `:` on the header line.
- **Tight `.`:** Double dots (`..`) form range, spread, and open-row syntax, and digits on both sides (`1.5`) form a fractional token. A single dot attached after an expression (`p.x`) projects a field; a leading dot after whitespace, an opening delimiter (parenthesis, bracket, brace), comma, `=`, or `->` starts a first-class optic (such as `.name` or `.[k]`; see [native optics](03-expressions-and-patterns.md#native-optics)).

| Spelling | Tokenization |
| --- | --- |
| `x-y` | Single identifier `x-y`. |
| `x - y` | Subtraction of `x` and `y`. |
| `x-1` | Subtraction of `x` and `1` (`1` does not continue across `-`). |
| `x: T` | Typing colon between `x` and `T`. |
| `x : xs` | List-cons operator `(:)` applied to `x` and `xs`. |
| `(:): a -> List a -> List a` | Signature of the cons operator (first `:` follows `(`, second follows `)`). |
| `p.x` | Field projection `.x` on `p`. |
| `.x` | First-class lens focusing field `x`. |
| `x!=y` | Identifier `x!`, then `=`, then `y`. |
| `x != y` | Operator application with `!=`. |
| `café` | Lexical error (identifiers are ASCII-only). |

Hyphenated names and spaced subtraction coexist in the same scope:

<!-- cinch:run exit=0 -->
```cinch
x-y: Int
x-y = 9

x: Int
x = 100

y: Int
y = 1

main: Int
main = if x-y + (x - y) == 108 then 0 else 1
```

Leading underscores and trailing apostrophes are ordinary identifier characters:

<!-- cinch:run exit=0 -->
```cinch
_total: Int
_total = 20

total': Int
total' = 2

main: Int
main = if _total + total' == 22 then 0 else 1
```

Uppercase names belong to the type and constructor namespaces and cannot declare values:

<!-- cinch:reject contains="expected a declaration, found constructor" -->
```cinch
Bad-name: Int
Bad-name = 1

main: Int
main = 0
```

Reserved keywords cannot name bindings unless followed immediately by `/` as a module path segment:

<!-- cinch:reject contains="expected a declaration, found Let" -->
```cinch
let: Int
let = 5

main: Int
main = let
```

The reserved keywords cannot name ordinary values, and contextual keywords remain valid as value names outside their specific syntactic headers or `scope/Table` paths:

| Category | Keywords |
| --- | --- |
| Modules & declarations | `as`, `codata`, `data`, `effect`, `export`, `import`, `infix`, `infixl`, `infixr`, `instance`, `module`, `opaque`, `signature`, `type` |
| Bindings & control flow | `case`, `do`, `else`, `handle`, `if`, `in`, `let`, `letrec`, `of`, `resume`, `return`, `then`, `where`, `with` |
| Types, proofs & ownership | `corec`, `erased`, `forall`, `law`, `own`, `proof`, `Sigma`, `spec`, `to` |
| Metaprogramming & foreign code | `ccall`, `component`, `fact`, `foreign`, `meta`, `prim`, `target` |
| Contextual (headers & `scope/Table`) | `attr`, `extend`, `insert`, `join-cell`, `lattice`, `lint`, `local`, `named`, `open`, `package`, `rule`, `scoped`, `table`, `test`, `world` |
| Contextual (after `by`) | `todo` |

Attributes begin with `#[...]` on the immediately following declaration, constructor, field, or nested module, and `#![...]` at the top of a file or nested module body to annotate that module itself.

Non-ASCII letters are rejected outside comments, strings, and character literals:

<!-- cinch:reject contains="unexpected character" -->
```cinch
café: Int
café = 1

main: Int
main = 0
```

# Comments

`--` introduces a line comment extending to the end of the line. `{-` and `-}` delimit block comments, which nest to arbitrary depth. Comment delimiters take precedence over operator runs, so `5 -- 3` parses as `5` followed by a comment:

<!-- cinch:run exit=0 -->
```cinch
-- a line comment
{- a block {- nested -} comment -}
v: Int
v = 5 -- 3

main: Int
main = if v == 5 then 0 else 1
```

An unclosed block comment is a lexical error:

<!-- cinch:reject contains="unterminated block comment" -->
```cinch
{- open
main: Int
main = 0
```

# Numeric literals

Integer literals may be written in decimal, hexadecimal (`0x` / `0X`), binary (`0b` / `0B`), or octal (`0o` / `0O`). Single `_` separators may appear between digits in any integer or floating-point literal and are stripped during lexing (leading, trailing, consecutive, or prefix/dot/exponent-adjacent underscores such as `0x_1`, `1__000`, `100_`, `1_.5`, or `1._5` are rejected). Leading zeros normalize (`007` is `7`, `0x1F` is `31`, `0b1010` is `10`, `0o755` is `493`). Literals keep arbitrary precision through lexing and are range-checked against their expected type during typechecking (see [numbers and primitives](05-numbers-and-primitives.md)).

<!-- cinch:run exit=0 -->
```cinch
hex: Int
hex = 0x1F

bin: Int
bin = 0b1010_0101

oct: Int
oct = 0o755

under: Int
under = 1_000

padded: Int
padded = 007

main: Int
main = if hex + bin + oct + under + padded == 1696 then 0 else 1
```

Digits on both sides of `.` (such as `1.5` or `42.0`) lex as a floating-point literal, which checks at `F32`, `F64`, or float refinement types (and is rejected at integer types):

<!-- cinch:reject contains="float literal 1.5 cannot have type Int" -->
```cinch
f: Int
f = 1.5

main: Int
main = 0
```

Because fractional recognition requires digits on both sides of `.`, module paths (`data/list/map`), projections (`point.x`), and leading optics (`.x`) remain unambiguous.

# Strings, characters, and symbols

Double-quoted string literals produce `String` values (immutable UTF-8) and disallow raw newlines. Supported escapes are newline (`\n`), carriage return (`\r`), tab (`\t`), backslash (`\\`), double quote (`\"`), single quote (`\'`), and hexadecimal Unicode scalar values (`\u{...}`).

For multiline text, Cinch provides two Ruby-inspired forms that automatically strip common leading indentation (computed across all non-blank lines):

- **Squiggly heredocs (`<<~DELIM` and raw `<<~'DELIM'`):** The body starts on the line after the opening line and runs until a line containing only optional indentation and `DELIM`. Common leading whitespace is stripped and each non-empty body preserves its trailing newline. `<<~DELIM` processes escape sequences after dedenting; `<<~'DELIM'` is verbatim (no escape processing). Expressions may continue on the opening line (such as `(<<~A, <<~B)` or `<<~EOF <> "!"`).
- **Dedented triple-quoted strings (`"""..."""`):** A single-line `"""..."""` decodes directly; a multiline `"""..."""` strips the opening newline and closing indentation line, strips common leading indentation across non-blank content lines, and processes escape sequences without adding an extra trailing newline.

<!-- cinch:run exit=0 -->
```cinch
import data/string as string

upper: String
upper = "\u{41}"

plain: String
plain = "A"

tabbed: String
tabbed = "a\tb"

quoted: String
quoted = "say \"hi\""

slashed: String
slashed = "a\\b"

heredoc: String
heredoc = <<~TEXT
  hello
    world
  TEXT

raw-doc: String
raw-doc = <<~'RAW'
  a\nb
  RAW

triple: String
triple = """
  hello
    world
  """

main: Int
main =
  if upper == plain
    && string/length tabbed == 3
    && string/length quoted == 8
    && string/length slashed == 3
    && heredoc == "hello\n  world\n"
    && raw-doc == "a\\nb\n"
    && triple == "hello\n  world"
  then 0
  else 1
```

Unknown escapes and out-of-range or surrogate Unicode code points are lexical errors:

<!-- cinch:reject contains="unknown escape sequence" -->
```cinch
s: String
s = "a\qb"

main: Int
main = 0
```

<!-- cinch:reject contains="escape is not a Unicode scalar value" -->
```cinch
s: String
s = "\u{110000}"

main: Int
main = 0
```

Single-quote (`'`) forms are disambiguated lexically:

| Form | Meaning |
| --- | --- |
| `'c'`, `'\n'` | Character literal (`Char`): one character or escape between single quotes. |
| `'name` | Interned symbol literal (`Symbol`). |

For compile-time type and declaration quotations (`quote-type`, `quote-decls`, `[| ... |]`), see [relational metaprogramming and quotations](14-staging-and-macros.md). Note that `'ab'` is a valid symbol literal named `ab'`, because no closing `'` immediately follows `'a'`:

<!-- cinch:run exit=0 -->
```cinch
import data/symbol
import data/string

letter: Char
letter = 'a'

newline: Char
newline = '\n'

answer: Symbol
answer = 'answer

main: Int
main =
  if letter == 'a'
    && newline == '\n'
    && sym-name answer == "answer"
    && sym-name 'ab' == "ab'"
  then 0
  else 1
```

# Operators and fixity

Operator names are sequences formed from the ASCII symbol characters `! # % & * + / < = > ? @ ^ | ~ : -`. The `$` character may continue an operator (such as `<$>`) but never starts one; `$(` begins a splice. Parenthesizing an operator (`(<+>)`) turns it into an ordinary prefix value.

Nine single- or two-character spellings are reserved punctuation rather than general operators (`-> <- <-? => ! @ = | ~`), whereas longer runs such as `<=` and `<+>` are ordinary operators. As a special case, `|` may be declared and defined as an infix operator (except in guard and effect-row positions, where grammar syntax claims `|` first), whereas `!` is always reserved.

Every infix operator requires a fixity declaration (`infix`, `infixl`, or `infixr`) specifying precedence (`0` lowest to `9` highest) and associativity. Undeclared operators have no default fixity. Only the module declaring an operator sets its fixity; importing modules inherit that fixity automatically.

The standard library defines these fixities:

| Fixity | Operators | Declaring module |
| --- | --- | --- |
| `infixl 9` | `*`, `/`, `%` | `algebra/arithmetic` |
| `infixl 8` | `+`, `-` | `algebra/arithmetic` |
| `infixl 7` | `<<`, `>>` | `algebra/bits` |
| `infixr 6` | `<>` | `algebra/semigroup` |
| `infixl 6` | `&` | `algebra/bits` |
| `infixl 5` | `^` | `algebra/bits` |
| `infixr 5` | `:` | `data/core` (list cons) |
| `infixl 4` | `\|` | `algebra/bits` |
| `infixl 4` | `<$>`, `<*>` | `category/functor`, `category/applicative` |
| `infixl 3` | `<\|>` | `category/alternative` |
| `infix 3` | `==`, `/=`, `<`, `<=`, `>`, `>=` | `relation/eq`, `relation/ord` |
| `infixr 2` | `&&` | `data/bool` |
| `infixr 1` | `\|\|` | `data/bool` |
| `infixl 1` | `>>=` | `category/monad` |
| `infixr 1` | `>=>`, `<=<` | `category/monad` |

In `algebra/bits`, `|` is a `Bits` method, so `1 | 2` on `Int` fails with `no instance for Bits Int`. A module may declare its own `|` operator locally:

<!-- cinch:run exit=0 -->
```cinch
infixl 5 |

(|): Int -> Int -> Int
(|) a b = a * 100 + b

main: Int
main = if 1 | 2 == 102 then 0 else 1
```

User-defined operators follow the same rules:

<!-- cinch:run exit=0 -->
```cinch
infixl 5 <+>

(<+>): Int -> Int -> Int
(<+>) a b = a * 10 + b

main: Int
main = if 1 <+> 2 <+> 3 == 123 then 0 else 1
```

Precedences outside `0` to `9`, reserved tokens such as `!`, and unparenthesized chains of non-associative (`infix`) operators are rejected:

<!-- cinch:reject contains="precedence 10 is out of range" -->
```cinch
infixl 10 +

main: Int
main = 1 + 2
```

<!-- cinch:reject contains="expected an operator in the fixity declaration, found Bang" -->
```cinch
infixl 5 !

(!): Int -> Int -> Int
(!) a b = a + b

main: Int
main = 0
```

<!-- cinch:reject contains="cannot be chained at precedence 3" -->
```cinch
main: Int
main = if 1 == 2 == 3 then 0 else 1
```

Function application binds tighter than every infix operator (`f x + g y` parses as `(f x) + (g y)`). Low-precedence right-associative application uses `$`: `add 1 $ add 2 3` parses as `add 1 (add 2 3)`. See the [library reference](../library/00-index.md) for all standard operator signatures.

# Layout and indentation

Cinch derives module blocks and expression blocks from indentation (the offside rule), or accepts explicit `{ ... ; ... }` blocks anywhere indentation is optional:

| Block kind | Syntax opening the block |
| --- | --- |
| Top level | Omit `module` for column-1 declarations, or wrap the file in `{ decl ; decl }` after `#![...]`. |
| Header-triggered declarations | `module name [(params)]`, `signature`, `instance`, `named instance`, `effect`, `handler`, and `quote-*` open an indented layout block immediately without `where` (or take `{ ... ; ... }`); `prim` captures raw target IR after `:` upon entering its body. |
| Expression blocks | `of`, `do`, `let`, `letrec`, and function-local `where` open an implicit layout block unless followed immediately by `{`. |

Inside any implicit layout block, the first token sets the block's reference column:

- A token on a new line at the **same column** starts a new item (inserts `;`).
- A token at a **smaller column** closes the innermost layout block (inserts `}`), repeating across enclosing blocks as needed.
- A token at a **greater column** continues the current item.

Every nested layout block must indent strictly past its enclosing block. Explicit delimiters `(`, `[`, and `{` shield their contents from outer layout rules; a matching closing delimiter closes any implicit blocks opened inside it. The `in` keyword closes the nearest enclosing implicit `let` or `letrec` block.

Indentation uses spaces only; leading tab characters are rejected:

<!-- cinch:reject contains="tabs are rejected in indentation" -->
```cinch
	main: Int
	main = 0
```

Alternatives of a `case` form a layout block opened by `of` and must indent past the enclosing declaration:

<!-- cinch:reject contains="layout block must indent farther than its enclosing block" -->
```cinch
classify: Int -> Int
classify n = case n of
0 -> 10
x -> x

main: Int
main = classify 0
```

An expression continued onto the next line must indent strictly past its declaration's column; returning to the declaration's column starts a new item instead:

<!-- cinch:reject contains="expected an expression, found Semicolon" -->
```cinch
main: Int
main =
0
```

Explicit brackets shield layout regardless of indentation, while indented continuation lines extend the enclosing declaration:

<!-- cinch:run exit=0 -->
```cinch
import data/list

total: List Int -> Int
total xs = case xs of
  Nil -> 0
  Cons x rest -> x + total rest

xs: List Int
xs = [
1,
2,
3
]

main: Int
main =
  if total xs == 6
    then 0
    else 1
```

See [expressions, bindings, and patterns](03-expressions-and-patterns.md) for expression grammar and `let`/`in` scoping.
