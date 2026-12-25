; Indentation ranges for Cinch's layout blocks.
;
; A header-triggered block (`module name`, `signature`, `instance`, `effect`,
; `prim`, `handle ... with Eff`) has no keyword of its own, so its
; range starts at the header's last token: the block body is one level deeper
; than the header. `of`/`do`/`let` start at the keyword that opens them.

[
  (signature_declaration
    (constructor) @start)
  (data_declaration
    (constructor) @start)
  (codata_declaration
    (constructor) @start)
  (instance_declaration
    (constructor) @start)
  (effect_declaration
    (constructor) @start)
  (prim_declaration
    (identifier) @start)
  (nested_module
    (module_path) @start)
  (case_expression
    (kw_of) @start)
  (do_expression
    (kw_do) @start)
  (let_expression
    (kw_let) @start)
  (letrec_expression
    (kw_letrec) @start)
  (equation
    (kw_where) @start)
  (do_statement
    (kw_let) @start)
] @indent

; Explicit brace blocks open on the header line, so the range also starts
; after the `{`.
[
  (declaration_block
    (lbrace) @start)
  (signature_block
    (lbrace) @start)
  (field_block
    (lbrace) @start)
  (instance_block
    (lbrace) @start)
  (operation_block
    (lbrace) @start)
  (handler_block
    (lbrace) @start)
  (alternative_block
    (lbrace) @start)
  (do_block
    (lbrace) @start)
  (local_block
    (lbrace) @start)
  (prim_body_block
    (lbrace) @start)
  (type_family_equation_block
    (lbrace) @start)
] @indent

; `in` closes the nearest implicit `let` block, so the `in` line aligns with
; the line that opened it and the body after `in` is one level back out.
[
  (let_expression
    (kw_in) @outdent)
  (letrec_expression
    (kw_in) @outdent)
  (with_expression
    (kw_in) @outdent)
]
