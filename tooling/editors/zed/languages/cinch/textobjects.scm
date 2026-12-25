; Text objects for Vim mode (`af`/`if` and the `[m`/`]m` motions).
; Cinch has no closure/class syntax: the analogue of a function is an
; `equation` and the analogue of a class is a signature or instance block.

(equation) @function.around

[
  (signature_declaration)
  (data_declaration)
  (codata_declaration)
  (open_data_declaration)
  (type_alias_declaration)
  (type_family_declaration)
  (instance_declaration)
  (effect_declaration)
] @class.around
