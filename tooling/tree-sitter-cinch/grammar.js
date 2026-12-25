// Cinch tree-sitter grammar for the current surface syntax.
//
// Normative authorities (in this repository):
//   - design/surface-syntax-v2-proposal.md (the surface)
//   - design/relational-metaprogramming-proposal.md section 14 (retired
//     declaration forms: `stage`, `macro`, `generate`, `rewrite`,
//     `when <clause>`, `upgrade`, `contract`, `refines`, `import data`,
//     `data family`/`data instance`)
//
// Design notes (full discussion in tooling/README.md):
//
// * All terminals are produced by the external scanner (src/scanner.c), a
//   port of seed/src/lexer.rs and seed/src/layout.rs. That is the only way
//   to reproduce the context-sensitive lexical rules exactly: dash
//   identifiers versus minus, negative literals, the tick Char-vs-Symbol
//   rule, `$` continuing but never starting an operator run, comment
//   priority over symbol runs, the tightness discipline (`x: T` types,
//   `x : xs` cons, `list/map` qualification, `.field` optics), and the
//   layout pass (virtual `{`, `;`, `}` around header-triggered blocks,
//   `of`/`do`/`let` blocks, `in` closing `let` blocks).
//
// * Infix chains use the prelude/base-library fixity table as precedence
//   layers (prelude `infixl 9 *` through `infixr 1 ||`, plus `<>`, `<*>`,
//   `<$>`, `<|>`, `>>=`, and `infixr 5 :`). Operators outside that table
//   parse in one flat layer directly above `$` and are resolved by the
//   compiler's fixity pass from `fixity` declarations.

/// Build one layout block rule: either an implicit block (scanner-inserted
/// `_layout_open` ... `_layout_close`, with `_layout_semi` separators) or an
/// explicit brace block (`{ ... }` with real `;` separators).
function block($, item) {
  // A real `;` separates items in either form: `case x of A -> 1; B -> 2`
  // on one line is the same block as the indented spelling.
  const semi = ($) => repeat1(choice($._layout_semi, $.semicolon));
  return choice(
    seq(
      $._layout_open,
      optional(seq(item, repeat(seq(semi($), item)), optional(semi($)))),
      $._layout_close,
    ),
    seq(
      $.lbrace,
      optional(seq(item, repeat(seq(semi($), item)), optional(semi($)))),
      $.rbrace,
    ),
  );
}

/// One left-associative infix layer: `operand (op operand)*`, or just the
/// operand.
function infixLeft($, layer, precedence, ops, operand) {
  return choice(
    operand,
    prec.left(precedence, seq(layer, choice(...ops.map((op) => $[op])), operand)),
  );
}

/// One right-associative infix layer.
function infixRight($, layer, precedence, ops, operand) {
  return choice(
    operand,
    prec.right(precedence, seq(operand, choice(...ops.map((op) => $[op])), layer)),
  );
}

/// One non-associative infix layer: a single operator, no chaining.
function infixNonassoc($, precedence, ops, operand) {
  return choice(
    operand,
    prec(precedence, seq(operand, choice(...ops.map((op) => $[op])), operand)),
  );
}

// The documented fixity table (prelude/prelude.cinch and the base library).
// Higher numbers bind tighter. The second sub-level of a shared level keeps
// a clashing associativity (`&` vs `<>`, `:` vs `^`, `<|>` vs comparisons,
// `>>=` vs `||`) expressible; the compiler's fixity pass rejects programs
// that mix the two in one unparenthesized chain.
const PREC = {
  mul: 90, // infixl 9 *, /, %
  add: 80, // infixl 8 +, -
  shift: 70, // infixl 7 <<, >>
  band: 61, // infixl 6 &
  concat: 60, // infixr 6 <>
  cons: 55, // infixr 5 :
  bxor: 50, // infixl 5 ^
  bor: 40, // infixl 4 |, <*>, <$>
  alt: 31, // infixl 3 <|>
  cmp: 30, // infix 3 ==, /=, <, <=, >, >= (nonassociative)
  and: 20, // infixr 2 &&
  bind: 11, // infixl 1 >>=
  or: 10, // infixr 1 ||
  generic: 5, // undeclared operators: one flat layer
  dollar: 1, // `$`: reserved right-associative application
  prefix: 95, // prefix `-`: one postfixed atomic term
};

/// The term-level operator layers over one operand rule.
function termChain($, operand) {
  return prec(PREC.generic, $._term_chain);
}

module.exports = grammar({
  name: 'cinch',

  externals: ($) => [
    // Comments are trivia (hidden, in extras).
    $._comment,

    // Layout (virtual tokens inserted by the scanner; hidden).
    $._layout_open,
    $._layout_semi,
    $._layout_close,

    // Names.
    $.identifier,
    $.constructor,
    $.wildcard,

    // Reserved words (seed/src/lexer.rs `keyword`).
    $.kw_module,
    $.kw_where,
    $.kw_data,
    $.kw_codata,
    $.kw_effect,
    $.kw_signature,
    $.kw_instance,
    $.kw_import,
    $.kw_as,
    $.kw_type,
    $.kw_opaque,
    $.kw_forall,
    $.kw_sigma,
    $.kw_in,
    $.kw_let,
    $.kw_letrec,
    $.kw_if,
    $.kw_then,
    $.kw_else,
    $.kw_case,
    $.kw_of,
    $.kw_do,
    $.kw_handle,
    $.kw_with,
    $.kw_prim,
    $.kw_law,
    $.kw_justify,
    $.kw_spec,
    $.kw_foreign,
    $.kw_export,
    $.kw_ccall,
    $.kw_component,
    $.kw_proof,
    $.kw_corec,
    $.kw_infix,
    $.kw_infixl,
    $.kw_infixr,
    $.kw_erased,
    $.kw_own,
    $.kw_return,
    $.kw_resume,
    $.kw_handler,
    $.kw_meta,
    $.kw_fact,

    // Contextual words: ordinary identifiers elsewhere (the scanner accepts
    // them only where the parser can use them, so `open`, `named`,
    // `table`, ... stay usable as names).
    $.kw_unsafe,
    $.kw_when,
    $.kw_uses,
    $.kw_immarg,
    $.kw_open,
    $.kw_extend,
    $.kw_named,
    $.kw_scoped,
    $.kw_use,
    $.kw_snapshot,
    $.kw_quote_decls,
    $.kw_quote_type,
    $.kw_quote_instance,
    $.kw_quote_value,
    $.kw_table,
    $.kw_lattice,
    $.kw_attr,
    $.kw_rule,
    $.kw_lint,
    $.kw_test,
    $.kw_deriving,
    $.kw_hiding,
    $.kw_via,
    $.kw_family,
    $.kw_shape,
    $.kw_effects,
    $.kw_into,
    $.kw_on,
    $.kw_llvm,
    $.kw_wasm,
    $.kw_asm,
    $.kw_clr,
    $.kw_jvm,

    // Reserved punctuation.
    $.colon, // tight `:` (typing)
    $.op_cons, // spaced `:` (cons)
    $.qual_slash, // tight `/` (module qualification)
    $.proj_dot, // tight `.` (projection)
    $.optic_dot, // leading `.` (optic path)
    $.arrow,
    $.larrow,
    $.larrow_opt,
    $.darrow,
    $.lquote, // `[|`
    $.rquote, // `|]`
    $.splice_open, // `$(` (one token: adjacency matters)
    $.mult_zero,
    $.mult_one,
    $.mult_aff,
    $.mult_many,
    $.bang,
    $.at,
    $.dot,
    $.dotdot,
    $.equals,
    $.pipe,
    $.dollar,
    $.backslash,
    $.tilde,

    // Delimiters and separators.
    $.lparen,
    $.rparen,
    $.lbracket,
    $.rbracket,
    $.lbrace,
    $.rbrace,
    $.comma,
    $.semicolon,

    // Attributes: `#[` name [args] `]` (outer) and `#![` ... `]` (inner).
    $.attr_open,
    $.inner_attr_open,
    $.attr_name,
    $.attr_args,

    // Literals.
    $.int_literal,
    $.float_literal,
    $.string_literal,
    $.char_literal,
    $.symbol_literal, // `'foo` (Symbol)
    $.type_name_literal, // `''T` (type Name)

    // Operators. The fixity-table spellings get their own symbols so the
    // documented precedence can be encoded; everything else is `operator`.
    $.operator,
    $.op_star,
    $.op_slash,
    $.op_percent,
    $.op_plus,
    $.op_minus,
    $.op_ltlt,
    $.op_gtgt,
    $.op_amp,
    $.op_caret,
    $.op_ltgt, // `<>`
    $.op_ltstar, // `<*>`
    $.op_stargt, // `<$>`
    $.op_ltbar, // `<|>`
    $.op_eqeq,
    $.op_slasheq,
    $.op_lt,
    $.op_le,
    $.op_gt,
    $.op_ge,
    $.op_andand,
    $.op_barbar,
    $.op_bind, // `>>=`

    // Raw captures: content the lexer keeps verbatim.
    $.prim_fragment, // `family { ... }` target-IR body text
    $.token_tree, // balanced `(...)`/`[...]`/`{...}` after `name!`
  ],

  // The scanner consumes whitespace and comments (it must see every
  // character for the tightness rules); these extras only smooth error
  // recovery. Comments scan as hidden trivia tokens.
  extras: ($) => [/[ \t\n\r]/, $._comment],

  // The scanner resolves the tightness rules (typing versus cons, module
  // qualification versus division, projection versus optics), so the
  // remaining conflicts are the genuinely ambiguous surface forms: a
  // constructor application versus a record pattern, the `@` supply versus
  // a map literal, and a header's `{` binder versus its body.
  conflicts: ($) => [
    [$.application],
    [$.map_literal, $.named_application],
    [$.variable, $.slot_argument],
    [$.slot_argument, $._name],
    [$._assignment, $.record_field],
    [$.implicit_binder, $.shape_field],
    [$.capability_value, $._type_atom, $.named_application],
    [$._type_atom, $.named_application],
    [$.list_literal, $.list_pattern],
    [$.record_construction, $.record_pattern],
    [$._atom, $.constructor_pattern],
    [$._atom, $._atomic_pattern],
    [$._value_name, $._atomic_pattern],
    [$._arrow_type],
    [$._unary_expr, $.negation_pattern],
    [$.variable, $.as_pattern],
    [$.variable, $._atomic_pattern],
    [$.constructor_path],
    [$.constructor_path, $.module_path],
    [$.qualified_variable],
    [$.handler_expression, $._atom],
    [$._type_application, $._type_atom],
    [$._atom, $.record_construction],
    [$._atom, $.record_construction, $.record_pattern],
    [$.arrow_head],
    [$.optic_literal],
    [$.record_pun, $.pattern_field],
    [$.capability_value, $._type_atom],
    [$._annotation],
    [$._value_name, $.implicit_binder],
    [$.constraint_item, $._type_add_expr],
    [$.constraint_item, $.type_variable],
    [$.typed_binder, $.constraint_item],
    [$.constraint_item],
    [$.method_signature, $.equation],
    [$.inline_handler, $._atom],
    [$.instance_name, $.type_variable],
    [$.instance_name, $.constructor_path],
    [$.instance_name, $._type],
    [$.instance_name, $.constraint_item],
    [$.parenthesized_type, $.tuple_type],
    [$.export_item],
    [$._slash_path_head, $.module_path],
    [$.qualified_variable, $.export_item],
    [$.qualified_variable, $.module_path],
    [$.module_segment, $.qualified_variable],
    [$.constructor_path, $.module_segment],
    [$.export_item, $.module_path],
    [$.constructor_path, $.qualified_variable],
    [$.export_item, $.qualified_variable],
    [$.type_family_equation_block, $.refinement_type],
    [$.meta_lattice, $.meta_attr, $.method_signature],
    [$.typed_binder, $.meta_lattice],
    [$.instance_name, $._type_application],
    [$.instance_declaration, $._type_application],
  ],

  rules: {
    // ------------------------------------------------------------- file

    // A file is an optional run of inner attributes then one declaration
    // block: the scanner opens the root block implicitly at the first
    // declaration (column 1) unless the file writes `{ ; }` explicitly.
    source_file: ($) => $.declaration_block,

    declaration_block: ($) => block($, $.declaration),

    declaration: ($) =>
      choice(
        $.import_declaration,
        $.export_declaration,
        $.module_declaration,
        $.signature_declaration,
        $.instance_declaration,
        $.data_declaration,
        $.shape_declaration,
        $.effects_declaration,
        $.codata_declaration,
        $.type_alias_declaration,
        $.type_family_declaration,
        $.type_instance_declaration,
        $.open_data_declaration,
        $.extend_declaration,
        $.effect_declaration,
        $.opaque_type_declaration,
        $.prim_declaration,
        $.foreign_declaration,
        $.fixity_declaration,
        $.meta_declaration,
        $.fact_declaration,
        $.use_meta_declaration,
        $.snapshot_declaration,
        $.value_signature,
        $.equation,
        $.inner_attribute,
      ),


    // ----------------------------------------------------------- modules

    // `module (ord: Ord a, limit: Nat)` at the top of a file names the root
    // module's parameters; the root name comes from the file path.
    module_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_module,
        choice($.module_parameter_header, $.nested_module),
      ),

    module_parameter_header: ($) =>
      seq($.lparen, sepBy($.comma, $.module_parameter), $.rparen),

    nested_module: ($) =>
      seq(
        choice($.module_path, $.constructor),
        optional($.module_parameter_header),
        optional(seq($.colon, $._type)),
        $.declaration_block,
      ),

    // Lowercase slash-separated segments: `data/list`, `cinch/driver`.
    module_path: ($) =>
      prec.right(seq($.module_segment, repeat(seq($.qual_slash, $.module_segment)))),

    // A module path segment is a lowercase word; a capitalized spelling is
    // a type (`Utf8/Utf8Step`), handled by `constructor_path`.
    // A module path segment is a lowercase word. A capitalized spelling in
    // type position (`Utf8/Utf8Step`) is a qualified type whose path head
    // the checker resolves; the grammar keeps module paths lowercase so the
    // final segment can be the type.
    module_segment: ($) => $.identifier,

    module_parameter: ($) =>
      seq(choice($.identifier, $.constructor), $.colon, $._type),

    // ------------------------------------------------------ declarations

    import_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_import,
        optional(choice($.kw_table, $.kw_lattice)),
        choice($.module_path, $.constructor),
        optional(choice($.import_clause, $.hiding_clause)),
        optional(seq($.kw_as, choice($.identifier, $.constructor))),
      ),

    // `import X (a as b, c)` selects members; `import M (args) as N`
    // instantiates module parameters.
    import_clause: ($) =>
      seq($.lparen, sepBy($.comma, $.import_item), $.rparen),

    hiding_clause: ($) =>
      seq($.kw_hiding, $.lparen, sepBy($.comma, $._name), $.rparen),

    import_item: ($) =>
      choice(
        seq($._name, optional(seq($.kw_as, $._name))),
        $.int_literal,
      ),

    export_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_export,
        sepBy1($.comma, $.export_item),
      ),

    export_item: ($) =>
      choice(
        seq($.kw_module, $.module_path),
        seq($.constructor, $.lparen, $.dotdot, $.rparen),
        // `export word/read-u32`, `export Clock/Timeout`: a slash path
        // whose head is the nested module.
        seq(
          choice($.identifier, $.constructor),
          repeat1(seq($.qual_slash, choice($.identifier, $.constructor))),
        ),
        seq($._name, repeat1(seq($.proj_dot, $._name))),
        $._name,
      ),

    // One or more slash-separated lowercase segments (`word`, `data/list`).
    // A nested module path in an export item (`word`, `Clock`); a
    // capitalized head is a module the stdlib spells that way.
    _slash_path_head: ($) =>
      prec.right(
        1,
        seq(
          choice($.identifier, $.constructor),
          repeat(seq($.qual_slash, choice($.identifier, $.constructor))),
        ),
      ),

    // `signature Functor f` + header-triggered block.
    signature_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_signature,
        $.constructor,
        repeat($._parameter),
        $.signature_block,
      ),

    signature_block: ($) => block($, $.signature_item),

    signature_item: ($) =>
      choice(
        $.opaque_type_declaration,
        $.type_alias_declaration,
        $.type_family_declaration,
        $.law_declaration,
        $.method_signature,
        $.equation,
      ),

    law_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_law,
        $._value_name,
        $.colon,
        $._type,
      ),

    method_signature: ($) =>
      seq(
        optional($._attribute_list),
        $._value_name,
        $.colon,
        $._type,
      ),

    // `instance Eq Nat` (implicit, unnamed) and `named instance r: Eq Nat`.
    instance_declaration: ($) =>
      seq(
        optional($._attribute_list),
        optional($.kw_named),
        $.kw_instance,
        choice(
          prec.dynamic(
            2,
            prec.right(
              seq(
                $.instance_name,
                repeat(choice($.identifier, $.constructor)),
                $.colon,
                $._type,
              ),
            ),
          ),
          $._type,
        ),
        $.instance_block,
      ),

    instance_name: ($) => choice($.identifier, $.constructor),

    // Methods and their signatures may interleave (`(-): T` then
    // `(-) x y = ...`).
    instance_block: ($) => block($, $.instance_item),

    instance_item: ($) => choice($.method_signature, $.equation),

    // `data Shape | Circle Nat | Rect Nat Nat`,
    // `data Vec (n: Nat) a | Nil: Vec 0 a | Cons: a -> Vec k a -> Vec (k+1) a`,
    // `data Point = { x: Int, y: Int }`, `data Span = MkSpan { ... }`.
    data_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_data,
        $.constructor,
        choice(repeat($._parameter), $.type_slots),
        optional(seq($.colon, $._type)),
        optional(choice($.record_body, $.constructor_body)),
        repeat($.deriving_clause),
      ),

    type_slots: ($) =>
      seq($.at, $.lbrace, sepBy1($.comma, $.type_slot), optional($.comma), $.rbrace),

    type_slot: ($) =>
      seq($.identifier, optional(seq($.colon, $._type)), optional(seq($.equals, $._type))),

    shape_declaration: ($) =>
      seq($.kw_shape, $.constructor, $.equals, $.field_block),

    effects_declaration: ($) =>
      seq($.kw_effects, $.constructor, $.equals, $.effect_row),

    shape_spread: ($) => seq($.dotdot, $.constructor),

    _field_item: ($) => choice($.field_declaration, $.shape_spread),

    // `= [Ctor] { field: T, ... }`
    record_body: ($) =>
      seq(
        $.equals,
        optional($.constructor),
        $.field_block,
      ),

    // Fields are comma-separated with an optional trailing comma (and a
    // stray `;` is accepted, matching the compiler's field list).
    field_block: ($) =>
      seq(
        $.lbrace,
        optional(
          seq(
            $._field_item,
            repeat(seq(repeat1(choice($.comma, $.semicolon)), $._field_item)),
            optional(repeat1(choice($.comma, $.semicolon))),
          ),
        ),
        $.rbrace,
      ),

    field_declaration: ($) =>
      seq(
        repeat($._attribute),
        optional($.kw_erased),
        $._field_name,
        $.colon,
        repeat($._attribute),
        $._type,
      ),

    // A field name is an ordinary value name.
    _field_name: ($) => $._name,

    // `| Ctor atomic*` (ADT shorthand) or `| Ctor: signature` (GADT).
    constructor_body: ($) => repeat1($.constructor_branch),

    constructor_branch: ($) =>
      seq(
        $.pipe,
        optional($._attribute_list),
        $.constructor,
        choice(
          seq($.colon, $._type),
          repeat1($._type_atom),
        ),
      ),

    // `data Shape` with no body is uninhabited; `deriving` may trail.
    _empty_data_tail: ($) => repeat($.deriving_clause),

    deriving_clause: ($) =>
      seq(
        $.kw_deriving,
        choice(
          seq($.lparen, sepBy1($.comma, $._type), $.rparen),
          $.constructor_path,
        ),
      ),

    // `codata Stream a = { head: a, tail: Stream a }`
    codata_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_codata,
        $.constructor,
        repeat($._parameter),
        $.equals,
        $.field_block,
        repeat($.deriving_clause),
      ),

    // `type Pairs a = List (a, a)`
    type_alias_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_type,
        $.constructor,
        choice(repeat($._parameter), $.type_slots),
        optional(seq($.colon, $._type)),
        $.equals,
        $._type,
      ),

    // `type family Rank sh: Nat { Rank Z = 0; ... }` and the equation-only
    // and open forms.
    // The return kind is a type atom (`Nat`, `Type`), so a following
    // `{ ... }` is unambiguously the equation block.
    type_family_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_type,
        $.kw_family,
        $.constructor,
        repeat($._parameter),
        optional(seq($.colon, $._family_kind)),
        optional(
          choice(
            seq($.equals, $._type),
            $.type_family_equation_block,
          ),
        ),
        repeat($.deriving_clause),
      ),

    // A family's return kind: a kind application (`Nat`, `List Nat`) or a
    // parenthesized type. It never swallows a following `{ ... }` block.
    _family_kind: ($) =>
      choice(
        seq($.constructor_path, repeat1($._type_atom_no_block)),
        $.constructor_path,
        $.type_variable,
        $.parenthesized_type,
      ),

    // A type atom that cannot be a `{ ... }` block (the family body).
    _type_atom_no_block: ($) =>
      choice(
        $.constructor_path,
        $.type_variable,
        $.int_literal,
        $.tuple_type,
        $.parenthesized_type,
      ),

    // The equation block's items are `Ctor args = rhs` equations.

    type_family_equation_block: ($) =>
      prec.dynamic(5, block($, $.type_family_equation)),

    type_family_equation: ($) =>
      seq(
        $.constructor,
        repeat($._type_atom),
        $.equals,
        $._type,
      ),

    // `type instance AccumType F64 = F64`
    type_instance_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_type,
        $.kw_instance,
        $.constructor_path,
        repeat($._type_atom),
        $.equals,
        $._type,
      ),

    // `open data ShapeWitness sh`
    open_data_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_open,
        $.kw_data,
        $.constructor,
        optional($.open_data_scope),
        repeat($._parameter),
        optional(seq($.colon, $._type)),
        repeat($.constructor_branch),
        repeat($.deriving_clause),
      ),

    open_data_scope: ($) =>
      seq(
        $.lparen,
        $.identifier,
        $.equals,
        choice($.identifier, $.constructor),
        $.rparen,
      ),

    // `extend ShapeWitness | SWZ: ShapeWitness Z`
    extend_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_extend,
        $.constructor_path,
        repeat1($.constructor_branch),
      ),

    // `effect State s` / `effect Log (r: Region)` + operations block.
    effect_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_effect,
        $.constructor,
        repeat($._effect_parameter),
        $.operation_block,
      ),

    _effect_parameter: ($) =>
      choice(
        $.identifier,
        seq(
          $.lparen,
          $._value_name,
          optional(seq($.colon, $.constructor)),
          $.rparen,
        ),
      ),

    operation_block: ($) => block($, $.operation_declaration),

    operation_declaration: ($) =>
      seq(optional($._attribute_list), $._value_name, $.colon, $._type),

    opaque_type_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_opaque,
        $.kw_type,
        $.constructor,
        repeat($._parameter),
        $.colon,
        $._type,
      ),

    // `prim name: type [spec e]` + target-IR bodies (header-triggered).
    prim_declaration: ($) =>
      seq(
        optional($._attribute_list),
        optional($.kw_unsafe),
        $.kw_prim,
        $._value_name,
        $.colon,
        $._type,
        optional(seq($.kw_spec, $._atom)),
        $.prim_body_block,
      ),

    // A prim's target-IR bodies: the header opens a block whose items are
    // `family { fragment }` bodies.
    prim_body_block: ($) => block($, $.prim_body),

    // `family { fragment } [when e] [justify e] [uses ...] [immarg ...]`
    prim_body: ($) =>
      seq(
        optional($.kw_unsafe),
        $.target_family,
        $.prim_fragment,
        repeat(
          choice(
            seq($.kw_when, $._term),
            seq($.kw_justify, $._term),
            $.prim_uses,
            $.prim_immarg,
          ),
        ),
      ),

    target_family: ($) =>
      choice($.kw_llvm, $.kw_wasm, $.kw_asm, $.kw_clr, $.kw_jvm),

    prim_uses: ($) =>
      seq(
        $.kw_uses,
        sepBy1(
          $.comma,
          seq($.lparen, $._value_name, $.colon, $._type, $.rparen),
        ),
      ),

    prim_immarg: ($) => seq($.kw_immarg, sepBy1($.comma, $.int_literal)),

    foreign_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_foreign,
        choice($.kw_import, $.kw_export),
        choice($.kw_ccall, $.kw_component),
        $.string_literal,
        $._value_name,
        $.colon,
        $._type,
      ),

    fixity_declaration: ($) =>
      seq(
        optional($._attribute_list),
        choice($.kw_infix, $.kw_infixl, $.kw_infixr),
        $.int_literal,
        $._operator_lexeme,
        repeat(seq($.comma, $._operator_lexeme)),
      ),

    value_signature: ($) =>
      seq(
        optional($._attribute_list),
        optional($._modifier),
        $._value_name,
        $.colon,
        $._type,
      ),

    // `f pats = body` and `f pats | guard = body`.
    equation: ($) =>
      seq(
        optional($._attribute_list),
        optional($._modifier),
        $._value_name,
        repeat($._atomic_pattern),
        optional(seq($.pipe, $._term)),
        $.equals,
        $._term,
        optional(seq($.kw_where, $.local_block)),
      ),

    _modifier: ($) =>
      choice(
        seq($.kw_corec, $.kw_proof),
        $.kw_proof,
        $.kw_spec,
        $.kw_corec,
      ),

    _value_name: ($) =>
      choice($.identifier, seq($.lparen, $._operator_lexeme, $.rparen)),

    // ------------------------------------------------- relational meta

    // `meta table Name = { col: T, ... }`
    // `meta lattice Name (p: T) : V`
    // `meta attr name [(p: T)] [: T] [on A, B]`
    // `meta rule name [: T] = e`, `meta lint name = e`
    // `meta test "name" = e`, `meta fn: T`, `meta f pats = e`
    meta_declaration: ($) =>
      seq(
        optional($._attribute_list),
        optional($.kw_scoped),
        $.kw_meta,
        choice(
          $.meta_table,
          $.meta_lattice,
          $.meta_attr,
          $.meta_rule,
          $.meta_lint,
          $.meta_test,
          prec.dynamic(2, $.method_signature),
          $.meta_fn_equation,
        ),
      ),

    meta_table: ($) =>
      seq($.kw_table, $.constructor, $.equals, $.field_block),

    meta_lattice: ($) =>
      seq(
        $.kw_lattice,
        $.constructor,
        optional($.meta_parameter_list),
        $.colon,
        $._type,
      ),

    meta_parameter_list: ($) =>
      seq($.lparen, sepBy($.comma, $.meta_parameter), $.rparen),

    meta_parameter: ($) => seq($.identifier, $.colon, $._type),

    // The qualified-value path in term position: `list/map`, `f/x`.
    _qualified_path_value: ($) =>
      seq($.module_path, $.qual_slash, choice($.identifier, $.operator_value)),


    meta_attr: ($) =>
      seq(
        $.kw_attr,
        $._value_name,
        optional($.meta_parameter_list),
        optional(seq($.colon, $._type)),
        optional(
          seq(
            $.kw_on,
            sepBy1($.comma, choice($.identifier, $.constructor)),
          ),
        ),
      ),

    meta_rule: ($) =>
      seq(
        $.kw_rule,
        $._value_name,
        repeat($._atomic_pattern),
        optional(seq($.colon, $._type)),
        $.equals,
        $._term,
      ),

    meta_lint: ($) =>
      seq($.kw_lint, $._value_name, repeat($._atomic_pattern), $.equals, $._term),

    meta_test: ($) =>
      seq($.kw_test, $.string_literal, $.equals, $._term),

    meta_fn_equation: ($) =>
      seq(
        $._value_name,
        repeat($._atomic_pattern),
        $.equals,
        $._term,
      ),

    // `fact Table { col = e, ... }` and `fact Table key key = value`
    fact_declaration: ($) =>
      seq(
        optional($._attribute_list),
        optional($.kw_scoped),
        $.kw_fact,
        $.table_ref,
        choice(
          prec.dynamic(2, seq($.lbrace, sepBy($.comma, $._assignment), $.rbrace)),
          seq(repeat1($._atom), $.equals, $._term),
        ),
      ),

    // `local/T`, `package/meta/functions`, `world/TouchesPii`
    table_ref: ($) => $.module_path,

    // `use meta data/rules (arg) as r`
    use_meta_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_use,
        $.kw_meta,
        $.module_path,
        optional(seq($.lparen, sepBy($.comma, $._term), $.rparen)),
        optional(seq($.kw_as, choice($.identifier, $.constructor))),
      ),

    // `snapshot "file.json" [(opts)] into Table [= source]`
    snapshot_declaration: ($) =>
      seq(
        optional($._attribute_list),
        $.kw_snapshot,
        choice($.string_literal, $._value_name),
        optional(seq($.lparen, sepBy($.comma, $._assignment), $.rparen)),
        optional(
          seq(
            choice($.kw_into, $.colon),
            $.constructor_path,
          ),
        ),
        optional(seq($.equals, $._term)),
      ),

    _assignment: ($) => seq($._field_name, $.equals, $._term),

    // ---------------------------------------------------------- local blocks

    local_block: ($) => block($, $.local_declaration),

    local_declaration: ($) =>
      choice(
        $.method_signature,
        $.equation,
        $.pattern_binding,
        $.memo_binding,
      ),

    pattern_binding: ($) => seq($._pattern, $.equals, $._term),

    // `~ name = term` (laziness and reclamation specification section 5).
    memo_binding: ($) =>
      seq($.tilde, choice($.identifier, $.wildcard), $.equals, $._term),

    // ------------------------------------------------------- attributes

    // `#[name]`, `#[name(args)]`, `#[name = literal]`. The layout pass
    // inserts a virtual `;` before an attribute on a new line inside an
    // item; the swallow sites consume those separators.
    _attribute: ($) =>
      seq(
        $.attr_open,
        $.attr_name,
        optional($.attr_args),
        $.rbracket,
      ),

    // `#![name]` annotates the file's (implicit root) module. A file's
    // inner attributes come first, each on its own line.
    inner_attribute: ($) =>
      seq(
        $.inner_attr_open,
        $.attr_name,
        optional($.attr_args),
        $.rbracket,
      ),

    _attribute_list: ($) =>
      repeat1(seq($._attribute, repeat($._layout_semi))),

    _attribute_list_semi: ($) =>
      seq(
        repeat($._layout_semi),
        repeat1(seq($._attribute, repeat($._layout_semi))),
      ),

    // ------------------------------------------------------------ terms

    _term: ($) =>
      choice(
        $.lambda,
        $.let_expression,
        $.letrec_expression,
        $.if_expression,
        $.case_expression,
        $.do_expression,
        $.handle_expression,
        $.with_expression,
        $.forall_expression,
        $.sigma_expression,
        $._annotation,
      ),

    // `e: T` binds looser than every expression operator.
    // `e: T` binds looser than `$`, so `f $ g: T` is `(f $ g): T`.
    _annotation: ($) =>
      choice(
        seq($._dollar_expr, $.colon, $._type),
        $._dollar_expr,
      ),

    // The non-annotation term forms.
    _term_operand: ($) =>
      choice(
        $.lambda,
        $.let_expression,
        $.letrec_expression,
        $.if_expression,
        $.case_expression,
        $.do_expression,
        $.handle_expression,
        $.with_expression,
        $.forall_expression,
        $.sigma_expression,
        $._dollar_expr,
      ),


    // `$` is reserved right-associative application below all ordinary
    // infix operators; its right side is a whole term.
    _dollar_expr: ($) =>
      prec.right(
        PREC.dollar,
        choice(
          seq($._generic_expr, $.dollar, $._term_operand),
          $._generic_expr,
        ),
      ),

    // Operators outside the documented table: one flat layer above `$`.
    _generic_expr: ($) => infixLeft($, $._generic_expr, PREC.generic, ['operator'], $._or_expr),

    // The documented fixity table (see PREC).
    _or_expr: ($) => infixRight($, $._or_expr, PREC.or, ['op_barbar'], $._bind_expr),
    _bind_expr: ($) => infixLeft($, $._bind_expr, PREC.bind, ['op_bind'], $._and_expr),
    _and_expr: ($) => infixRight($, $._and_expr, PREC.and, ['op_andand'], $._cmp_expr),
    _cmp_expr: ($) =>
      infixNonassoc(
        $,
        PREC.cmp,
        ['op_eqeq', 'op_slasheq', 'op_lt', 'op_le', 'op_gt', 'op_ge'],
        $._alt_expr,
      ),
    _alt_expr: ($) => infixLeft($, $._alt_expr, PREC.alt, ['op_ltbar'], $._bor_expr),
    _bor_expr: ($) =>
      infixLeft($, $._bor_expr, PREC.bor, ['pipe', 'op_ltstar', 'op_stargt'], $._bxor_expr),
    _bxor_expr: ($) => infixLeft($, $._bxor_expr, PREC.bxor, ['op_caret'], $._cons_expr),
    // `x : xs` (spaced `:`) is list cons at `infixr 5`.
    _cons_expr: ($) => infixRight($, $._cons_expr, PREC.cons, ['op_cons'], $._band_expr),
    _band_expr: ($) => infixLeft($, $._band_expr, PREC.band, ['op_amp'], $._concat_expr),
    _concat_expr: ($) => infixRight($, $._concat_expr, PREC.concat, ['op_ltgt'], $._shift_expr),
    _shift_expr: ($) =>
      infixLeft($, $._shift_expr, PREC.shift, ['op_ltlt', 'op_gtgt'], $._add_expr),
    _add_expr: ($) => infixLeft($, $._add_expr, PREC.add, ['op_plus', 'op_minus'], $._mul_expr),
    _mul_expr: ($) =>
      infixLeft($, $._mul_expr, PREC.mul, ['op_star', 'op_slash', 'op_percent'], $.application),

    // Prefix negation binds to one postfixed atomic term (`- f x` is
    // `App(Neg(f), [x])`; write `-(f x)` for the application result).
    _unary_expr: ($) =>
      prec(
        PREC.prefix,
        choice(
          seq(repeat1($.op_minus), $._postfix_expr),
          $._postfix_expr,
        ),
      ),

    // `atomic_term { projection | type_argument | named_supply }`
    _postfix_expr: ($) =>
      prec.right(
        seq(
          $._atom,
          repeat(choice($.projection, $.type_argument, $.capability_supply)),
        ),
      ),

    // `.field`, and the field splice `.$(expr)` (a projection whose field
    // name is computed; used inside quotations).
    // `.field`, and the field splice `.$(expr)` (a projection whose field
    // name is computed; used inside quotations).
    projection: ($) =>
      choice(
        seq($.proj_dot, $._field_name),
        seq($.proj_dot, $.splice_open, $._term, $.rparen),
      ),
    type_argument: ($) => seq($.at, $._type_argument_atom),
    capability_supply: ($) =>
      seq($.at, $.lbrace, sepBy($.comma, $._assignment), $.rbrace),
    macro_invocation: ($) => seq($.variable, $.bang, $.token_tree),

    // `@` takes an atomic type argument: a path, `_`, a literal, `(...)`,
    // or a whole effect row `[...]`.
    _type_argument_atom: ($) =>
      choice(
        $.constructor_path,
        $.variable,
        $.wildcard,
        $.int_literal,
        $.string_literal,
        $.parenthesized_type,
        $.tuple_type,
        $.effect_row,
      ),

    // `prefix { postfix }`: application binds tighter than every infix
    // operator. An argument is any atom (a map literal after a function
    // name is accepted here; the checker rejects it).
    application: ($) => seq($._unary_expr, repeat($._postfix_expr)),

    _atom: ($) =>
      choice(
        $.variable,
        $.constructor_path,
        $.record_construction,
        $.anonymous_record,
        $.int_literal,
        $.float_literal,
        $.string_literal,
        $.char_literal,
        $.symbol_literal,
        $.type_name_literal,
        $.wildcard,
        $.unit,
        $.tuple_expression,
        $.list_literal,
        $.map_literal,
        $.quotation,
        $.quote_block,
        $.splice,
        $.handler_expression,
        $.optic_literal,
        $.operator_value,
        $.macro_invocation,
      ),

    // `list/map` qualifies with `/`; `.` is exclusively projection. A
    // qualified name is a module path, a slash, then the name.
    variable: ($) => choice($.identifier, $.qualified_variable),

    // `list/map`, `DT/date`, `Utf8/utf8-full-rune`: a lowercase or
    // capitalized module segment then the value name.
    qualified_variable: ($) =>
      seq($._slash_segment, repeat1(seq($.qual_slash, $._slash_segment))),

    // One segment of a slash path: a word, a constructor, or an operator
    // value (`semigroup/(<>)`).
    _slash_segment: ($) =>
      prec.right(1, choice($.identifier, $.constructor, $.operator_value)),

    constructor_path: ($) =>
      choice(
        seq($.constructor, repeat(seq($.proj_dot, $.constructor))),
        // `data/list/List`, `Utf8/Utf8Step`: slash-separated words whose
        // last one is the type (any segment may be capitalized).
        prec.dynamic(4, seq($._slash_segment, repeat1(seq($.qual_slash, $._slash_segment)))),
      ),

    // `R { x = 1, ..p, a.b = 2 }`
    record_construction: ($) =>
      seq($.constructor_path, $.lbrace, optional($._record_items), $.rbrace),

    anonymous_record: ($) => seq($.lbrace, $._record_items, $.rbrace),

    _record_items: ($) =>
      seq(choice($.record_spread, $.record_field_init),
          repeat(seq($.comma, $.record_field_init)), optional($.comma)),

    record_spread: ($) => seq($.dotdot, $._term),

    record_field_init: ($) =>
      choice(
        $.record_field,
        $.record_pun,
        $.record_update_field,
      ),

    record_field: ($) => seq($._field_name, $.equals, $._term),

    // `Point { x, y }` puns the field from the same-named variable.
    record_pun: ($) => $._field_name,

    // `Order { ..o, user.address.city = "Portland" }`
    record_update_field: ($) =>
      seq($.update_path, $.equals, $._term),

    // A deep field path: `a.b.c` (projections) and optic segments.
    update_path: ($) =>
      seq(
        $.identifier,
        repeat1(
          seq(
            $.proj_dot,
            choice($.identifier, $.constructor, seq($.lbracket, optional($._term), $.rbracket)),
          ),
        ),
      ),

    unit: ($) => seq($.lparen, $.rparen),

    // `(e)` and the tuple `(e1, e2, ...)`; `()` stays `unit`.
    tuple_expression: ($) =>
      seq($.lparen, $._term, repeat(seq($.comma, $._term)), $.rparen),

    operator_value: ($) => seq($.lparen, $._operator_lexeme, $.rparen),

    // `[1, 2, 3]`, and the range literal `[a .. b]` / `[a, step .. b]`.
    list_literal: ($) =>
      seq(
        $.lbracket,
        optional(
          choice(
            seq(sepBy($.comma, $._term), $.dotdot, $._term),
            sepBy($.comma, $._term),
          ),
        ),
        $.rbracket,
      ),

    // `[| e |]` typed quotation (splices are ordinary terms inside).
    quotation: ($) => seq($.lquote, $._term, $.rquote),

    // `{k => v, ...}` desugars to `from-map`. The key is an atom so the
    // brace block stays a cheap alternative for the record forms.
    map_literal: ($) =>
      seq($.lbrace, sepBy($.comma, seq($._atom, $.darrow, $._term)), $.rbrace),

    // `quote-decls { ... }`, `quote-type { ... }`, `quote-instance { ... }`,
    // `quote-value { ... }`. The block's items are declarations; the
    // checker restricts which kinds each variant admits.
    quote_block: ($) =>
      seq($._quote_keyword, $.declaration_block),

    _quote_keyword: ($) =>
      choice(
        $.kw_quote_decls,
        $.kw_quote_type,
        $.kw_quote_instance,
        $.kw_quote_value,
      ),

    // `$(code)`; the scanner emits `splice_open` only for a tight `$(`.
    splice: ($) => seq($.splice_open, $._term, $.rparen),

    // `handler Eff [arg]` + clauses: a first-class handler value. The
    // argument is the effect's region or type parameter (`Throw e`,
    // `State s`).
    handler_expression: ($) =>
      seq(
        $.kw_handler,
        $.constructor_path,
        optional($.identifier),
        $.handler_block,
      ),

    // First-class optic: `.a.b.[i]`, `.Some`, `.users.[].name`
    optic_literal: ($) =>
      seq($.optic_dot, $.optic_segment, repeat(seq($.proj_dot, $.optic_segment))),

    optic_segment: ($) =>
      choice(
        $.identifier,
        $.constructor,
        seq($.lbracket, optional($._term), $.rbracket),
      ),

    handler_block: ($) => prec(1, block($, $.handler_clause)),

    handler_clause: ($) =>
      choice(
        seq($.kw_return, $._pattern, $.arrow, $._term),
        seq(
          $._value_name,
          repeat($._atomic_pattern),
          optional(seq($.kw_resume, choice($.identifier, $.wildcard))),
          $.arrow,
          $._term,
        ),
      ),

    lambda: ($) =>
      seq($.backslash, repeat1($._atomic_pattern), $.arrow, $._term),

    let_expression: ($) =>
      seq($.kw_let, $.local_block, $.kw_in, $._term_operand),

    // `letrec` admits guarded recursion only.
    letrec_expression: ($) =>
      seq($.kw_letrec, $.local_block, $.kw_in, $._term_operand),

    if_expression: ($) =>
      seq(
        $.kw_if,
        optional($._attribute_list_semi),
        $._term,
        $.kw_then,
        optional($._attribute_list_semi),
        $._term,
        $.kw_else,
        optional($._attribute_list_semi),
        $._term,
      ),

    case_expression: ($) =>
      seq($.kw_case, $._term, $.kw_of, $.alternative_block),

    alternative_block: ($) => block($, $.alternative),

    alternative: ($) =>
      seq(
        optional($._attribute_list),
        $._pattern,
        optional(seq($.pipe, optional($._attribute_list_semi), $._term)),
        $.arrow,
        $._term,
      ),

    // `do [(Provider)]` + statements.
    do_expression: ($) =>
      seq($.kw_do, optional($.do_provider), $.do_block),

    do_provider: ($) => seq($.lparen, $.constructor_path, $.rparen),

    do_block: ($) => block($, $.do_statement),

    do_statement: ($) =>
      choice(
        seq($.kw_let, $.local_block),
        seq($._pattern, $.larrow, $._term),
        seq($._pattern, $.larrow_opt, $._term),
        $._term,
      ),

    // `handle e with Eff [arg]` + clauses, or `handle e with h`.
    handle_expression: ($) =>
      seq(
        $.kw_handle,
        $._term,
        $.kw_with,
        choice(prec.dynamic(1, $.inline_handler), $._term),
      ),

    // `handle e with Eff [arg]` + clauses. The optional argument is the
    // effect's region or type parameter (`Throw e`, `State s`).
    inline_handler: ($) =>
      prec.right(
        1,
        seq(
          $.constructor_path,
          optional(choice($.identifier, $.constructor)),
          $.handler_block,
        ),
      ),

    // `with (x = e) in body`, `with (Read val) in body`, `with (T via I) in`.
    // `with (x = e) in body` binds a capability; `with (T via I) in body`
    // selects a representation; `with (Read val) in body` supplies an
    // unnamed capability value.
    with_expression: ($) =>
      seq(
        $.kw_with,
        $.lparen,
        choice(
          $.repr_scope,
          $.capability_binding,
          $.capability_value,
        ),
        $.rparen,
        $.kw_in,
        $._term,
      ),

    capability_binding: ($) => seq($._capability_name, $.equals, $._term),

    _capability_name: ($) =>
      choice($.identifier, $.constructor, $.operator_value),

    // An unnamed capability: a constructor-headed application
    // (`with (Read cfg) in ...`).
    capability_value: ($) =>
      prec.dynamic(1, seq($.constructor_path, repeat1($._atom))),

    repr_scope: ($) => seq($._type, $.kw_via, $.constructor_path),

    forall_expression: ($) =>
      seq($.kw_forall, repeat1($._type_binder), $.dot, $._term_operand),

    sigma_expression: ($) =>
      seq($.kw_sigma, $.typed_binder, $.dot, $._term_operand),

    // ---------------------------------------------------------- patterns

    _pattern: ($) =>
      choice(
        seq($.constructor_pattern, optional(seq($.op_cons, $._pattern))),
        seq($._atomic_pattern, optional(seq($.op_cons, $._pattern))),
      ),

    constructor_pattern: ($) =>
      seq($.constructor_path, repeat1($._atomic_pattern)),

    _atomic_pattern: ($) =>
      choice(
        $.wildcard,
        $.identifier,
        $.constructor_path,
        $.record_pattern,
        $.int_literal,
        $.float_literal,
        $.string_literal,
        $.char_literal,
        $.symbol_literal,
        $.negation_pattern,
        $.unit,
        $.tuple_pattern,
        $.list_pattern,
        $.as_pattern,
      ),

    negation_pattern: ($) => seq($.op_minus, $._atomic_pattern),

    as_pattern: ($) => seq($.identifier, $.at, $._atomic_pattern),

    // `Point { x, .. }`, `Point { x = a }`
    record_pattern: ($) =>
      seq(
        $.constructor_path,
        $.lbrace,
        optional(
          seq(sepBy($.comma, $.pattern_field), optional($.comma)),
        ),
        optional($.dotdot),
        $.rbrace,
      ),

    pattern_field: ($) =>
      choice(
        $._field_name,
        seq($._field_name, $.equals, $._pattern),
      ),

    // `(p)` and the tuple pattern `(p1, p2, ...)`.
    tuple_pattern: ($) =>
      seq($.lparen, $._pattern, repeat(seq($.comma, $._pattern)), $.rparen),

    list_pattern: ($) => seq($.lbracket, sepBy($.comma, $._pattern), $.rbracket),

    // ------------------------------------------------------------ types

    _type: ($) =>
      choice(
        $.forall_type,
        $.sigma_type,
        $._arrow_type,
      ),

    forall_type: ($) =>
      seq($.kw_forall, repeat1($._type_binder), optional($.infer_rest), $.dot, $._type),

    infer_rest: ($) => seq($.lbrace, $.dotdot, $.rbrace),

    sigma_type: ($) => seq($.kw_sigma, $.typed_binder, $.dot, $._type),

    // `(Hash k, Eq k) => T`, `Read a => T`, `(r: Read a) => T`. A
    // constraint context always has the arrow body on its right.
    constraint_type: ($) =>
      seq(
        choice(
          prec.dynamic(1, $.constraint_list),
          $.constraint_item,
        ),
        $.darrow,
        $._type,
      ),

    constraint_list: ($) =>
      seq($.lparen, sepBy1($.comma, $.constraint_item), $.rparen),

    // A constraint is a class application; a named constraint `r: Read a`
    // is only written inside the parenthesized list (the checker pairs the
    // name with the class it precedes).
    constraint_item: ($) =>
      choice(
        seq($.identifier, $.colon, $._type_application),
        $._type_application,
      ),

    _arrow_type: ($) =>
      choice(
        seq(
          $.typed_binder,
          optional($._multiplicity),
          $.arrow_head,
          $._type,
        ),
        seq(
          $.implicit_binder,
          optional($._multiplicity),
          $.arrow_head,
          $._type,
        ),

        seq(
          $._type_infix,
          optional(
            seq(
              optional($._multiplicity),
              $.arrow_head,
              $._type,
            ),
          ),
        ),
        seq(
          choice($.constraint_list, $.constraint_item),
          $.darrow,
          $._type,
        ),
      ),

    // `->` and, when the arrow is followed by a bracketed effect row, the
    // computation form `A -> [E] B`.
    arrow_head: ($) => seq($.arrow, optional($.effect_row)),

    _multiplicity: ($) =>
      choice($.mult_zero, $.mult_one, $.mult_aff, $.mult_many),

    typed_binder: ($) =>
      seq(
        $.lparen,
        optional(choice($.kw_erased, $.kw_own)),
        $.identifier,
        $.colon,
        $._type,
        $.rparen,
      ),

    implicit_binder: ($) =>
      seq(
        $.lbrace,
        optional($.kw_erased),
        $.identifier,
        optional(seq($.colon, $._type)),
        $.rbrace,
      ),

    _type_binder: ($) =>
      choice(
        $.typed_binder,
        $.implicit_binder,
        $.identifier,
        $.constructor,
      ),

    // Type-level infix chains mirror the term layers over the same fixity
    // table. `|` is deliberately absent: it separates `data` constructor
    // branches and closes refinement predicates, so a type never swallows
    // it.
    _type_infix: ($) => $._type_or_expr,

    _type_or_expr: ($) =>
      infixRight($, $._type_or_expr, PREC.or, ['op_barbar'], $._type_and_expr),
    _type_and_expr: ($) =>
      infixRight($, $._type_and_expr, PREC.and, ['op_andand'], $._type_cmp_expr),
    _type_cmp_expr: ($) =>
      infixNonassoc(
        $,
        PREC.cmp,
        ['op_eqeq', 'op_slasheq', 'op_lt', 'op_le', 'op_gt', 'op_ge'],
        $._type_add_expr,
      ),
    _type_add_expr: ($) =>
      infixLeft(
        $, $._type_add_expr,
        PREC.add,
        ['op_plus', 'op_minus', 'op_star', 'op_slash', 'op_percent', 'op_ltgt',
         'op_amp', 'op_caret', 'op_cons', 'op_ltlt', 'op_gtgt', 'op_ltbar',
         'op_ltstar', 'op_stargt', 'op_bind'],
        $._type_application,
      ),

    // `Vec n a`, and a bracketed effect row as a prefix computation type
    // (`[IO r] Result e a` = `[IO r] (Result e a)`).
    _type_application: ($) =>
      prec.right(
        choice(
          seq($._type_atom, repeat($._type_atom)),
          seq($.effect_row, $._type_application),
        ),
      ),

    _type_atom: ($) =>
      choice(
        $.arrow_former,
        $.type_projection,
        $.type_variable,
        $.qualified_value,
        $.constructor_path,
        $.int_literal,
        $.string_literal,
        $.unit,
        $.tuple_type,
        $.parenthesized_type,
        $.wildcard,
        $.refinement_type,
        $.shape_type,
        $.named_application,
        $.effect_row,
        $.type_name_literal,
        $.splice,
      ),

    shape_type: ($) =>
      seq($.lbrace, sepBy1($.comma, $.shape_field),
          optional(seq($.comma, $.effect_row_tail)), optional($.comma), $.rbrace),

    shape_field: ($) => seq($.identifier, $.colon, $._type),

    named_application: ($) =>
      seq($.constructor_path, $.lbrace, optional(seq(sepBy1($.comma, $.slot_argument), optional($.comma))), $.rbrace),

    slot_argument: ($) =>
      choice(seq($.identifier, optional(seq($.equals, $._type))), seq($.dotdot, optional($.identifier))),

    type_projection: ($) =>
      seq(
        choice($.type_variable, $.parenthesized_type),
        repeat1($.projection),
      ),

    type_variable: ($) => $.identifier,

    // A qualified value name in type position: `list/map` in
    // `Eq (list/map f xs) ys`.
    qualified_value: ($) =>
      seq($.module_path, $.qual_slash, $.identifier),

    tuple_type: ($) =>
      seq($.lparen, $._type, repeat1(seq($.comma, $._type)), $.rparen),

    // Index-level expressions may be full terms in parens.
    parenthesized_type: ($) =>
      seq($.lparen, choice($.lambda, $._type), $.rparen),

    // `(->)` the pure total arrow family.
    arrow_former: ($) => seq($.lparen, $.arrow, $.rparen),

    // `{ x: T | P }`, optionally followed by `-> R` when it is a
    // signature's domain or codomain.
    refinement_type: ($) =>
      seq(
        $.lbrace,
        $.identifier,
        $.colon,
        $._type,
        $.pipe,
        $._type,
        $.rbrace,
      ),

    // `[IO r, Cancel r]`, `[IO r, ..e]`, `[..e]`, `[e]`, `[]`, and the
    // type-level list `[T, U]`. One bracketed form: items are types (an
    // effect label is an application of its constructor) and the last item
    // may be a `..e` row tail.
    // `[IO r]`, `[IO r, ..e]`, `[..e]` (a bare open row), `[]`.
    effect_row: ($) =>
      seq(
        $.lbracket,
        choice(
          seq(
            sepBy($.comma, choice($._type, $.shape_spread)),
            optional(seq($.comma, $.effect_row_tail)),
          ),
          $.effect_row_tail,
        ),
        $.rbracket,
      ),

    effect_row_tail: ($) => seq($.dotdot, $.identifier),

    // ------------------------------------------------------- operators

    _operator_lexeme: ($) =>
      choice(
        $.operator,
        $.dollar,
        $.pipe,
        $.op_cons,
        $.op_star,
        $.op_slash,
        $.op_percent,
        $.op_plus,
        $.op_minus,
        $.op_ltlt,
        $.op_gtgt,
        $.op_amp,
        $.op_caret,
        $.op_ltgt,
        $.op_ltstar,
        $.op_stargt,
        $.op_ltbar,
        $.op_eqeq,
        $.op_slasheq,
        $.op_lt,
        $.op_le,
        $.op_gt,
        $.op_ge,
        $.op_andand,
        $.op_barbar,
        $.op_bind,
      ),

    // ----------------------------------------------------------- names

    _name: ($) =>
      choice(
        $.identifier,
        $.constructor,
        seq($.lparen, $._operator_lexeme, $.rparen),
      ),

    _parameter: ($) =>
      choice(
        $.identifier,
        $.constructor,
        $.typed_binder,
        $.implicit_binder,
      ),
  },
});

function sepBy(separator, rule) {
  return optional(sepBy1(separator, rule));
}

function sepBy1(separator, rule) {
  return seq(rule, repeat(seq(separator, rule)));
}
