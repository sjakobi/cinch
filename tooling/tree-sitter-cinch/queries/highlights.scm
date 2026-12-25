; Highlight query for the Cinch surface syntax.
;
; Node names come from grammar.js. `test/highlight/*.cinch` pins every
; capture to an exact byte range, which is what catches a scanner that
; reports a zero-width or shifted token.

[
  (kw_as)
  (kw_asm)
  (kw_attr)
  (kw_case)
  (kw_ccall)
  (kw_clr)
  (kw_codata)
  (kw_component)
  (kw_corec)
  (kw_data)
  (kw_deriving)
  (kw_do)
  (kw_effect)
  (kw_effects)
  (kw_shape)
  (kw_else)
  (kw_erased)
  (kw_export)
  (kw_extend)
  (kw_fact)
  (kw_family)
  (kw_forall)
  (kw_foreign)
  (kw_handle)
  (kw_handler)
  (kw_hiding)
  (kw_if)
  (kw_immarg)
  (kw_import)
  (kw_in)
  (kw_infix)
  (kw_infixl)
  (kw_infixr)
  (kw_instance)
  (kw_into)
  (kw_justify)
  (kw_jvm)
  (kw_lattice)
  (kw_law)
  (kw_let)
  (kw_letrec)
  (kw_lint)
  (kw_llvm)
  (kw_meta)
  (kw_module)
  (kw_named)
  (kw_of)
  (kw_on)
  (kw_opaque)
  (kw_open)
  (kw_own)
  (kw_prim)
  (kw_proof)
  (kw_quote_decls)
  (kw_quote_instance)
  (kw_quote_type)
  (kw_quote_value)
  (kw_resume)
  (kw_return)
  (kw_rule)
  (kw_scoped)
  (kw_sigma)
  (kw_signature)
  (kw_snapshot)
  (kw_spec)
  (kw_table)
  (kw_test)
  (kw_then)
  (kw_type)
  (kw_unsafe)
  (kw_use)
  (kw_uses)
  (kw_via)
  (kw_wasm)
  (kw_when)
  (kw_where)
  (kw_with)
] @keyword

[
  (colon)
  (op_cons)
  (qual_slash)
  (proj_dot)
  (optic_dot)
  (arrow)
  (larrow)
  (larrow_opt)
  (darrow)
  (equals)
  (pipe)
  (bang)
  (at)
  (dot)
  (dotdot)
  (tilde)
  (backslash)
  (dollar)
  (op_star)
  (op_slash)
  (op_percent)
  (op_plus)
  (op_minus)
  (op_ltlt)
  (op_gtgt)
  (op_amp)
  (op_caret)
  (op_ltgt)
  (op_ltstar)
  (op_stargt)
  (op_ltbar)
  (op_eqeq)
  (op_slasheq)
  (op_lt)
  (op_le)
  (op_gt)
  (op_ge)
  (op_andand)
  (op_barbar)
  (op_bind)
  (operator)
] @operator

[
  (mult_zero)
  (mult_one)
  (mult_aff)
  (mult_many)
] @keyword

(identifier) @variable
(wildcard) @variable.special
(constructor) @constructor
(type_variable) @variable
(type_name_literal) @type

(int_literal) @number
(float_literal) @number
(string_literal) @string
(char_literal) @string
(symbol_literal) @string.special.symbol

(attr_name) @attribute

[
  (lparen)
  (rparen)
  (lbracket)
  (rbracket)
  (lbrace)
  (rbrace)
] @punctuation.bracket

[
  (comma)
  (semicolon)
] @punctuation.delimiter
