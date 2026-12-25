# Checking against compiled interfaces

Status: approved by the integration owner (decisions in section 8). Slices 0, 1, 2 and 2b are implemented. Sections 6.3 to 6.6 describe partial support for slices 3 to 5 and the opt-in installed base.

This document specifies how the seed compiler (`seed/`) checks a program against a dependency's compiled interface package instead of re-reading, re-parsing and re-checking that dependency's `.cinch` source. The base library is the first dependency it applies to; every vendored package follows the same path. It replaces the checked-checker snapshot in `seed/src/base_cache.rs`, and it makes the seed read the same structured interface content that the self-hosted compiler (`compiler/`, Stage 3) already writes and reads.

It implements [`specifications/modules-and-compilation-specification.md`](../specifications/modules-and-compilation-specification.md) sections 4 (verification interfaces and compilation), 8 (hygiene and binding: definition-site resolution and expansion provenance), 9 (dependencies across stages and modules) and 12 (compilation pipeline and artifacts). The artifact format is the one in [`compilation-and-interfaces.md`](compilation-and-interfaces.md) section 1; the package model is [`package-management.md`](package-management.md) sections 2 and 3. The invariants in `AGENTS.md` ("Never weaken proofs, refinements, or contracts across incremental caches") bind every section below.

---

## 1. Where the seed stands

### 1.1 Every dependency is checked from source

- The driver hands the parsed base modules and every program module, vendored packages included, to one call: `check::with_base_cache(... check_program_with_interface_hashes_owned(prelude_modules, modules, ...))` (`seed/src/driver.rs:8392-8408`).
- `--package-object` changes only code generation. `package_object_modules` (`driver.rs:7772-7803`) subtracts the package's modules from `emit_modules` (`driver.rs:8040-8051`); the modules are still parsed and checked. The driver says so: "The checked program still holds those bodies (the embedded family is checked first), so they are removed here" (`driver.rs:8654-8661`).
- Inside the checker the base and the program share one `Checker` (`seed/src/check.rs:6856-7762`, roughly 400 fields). Header collection runs Steps 1 to 5 over base and program modules in one order (`seed/src/check_decls.rs:35466-35625`), `finish_headers` computes layouts, foreign contracts, statics and verifies the base's `prim` bodies (`check_decls.rs:35673-35698`), and the base's bodies are checked before staging because "its functions and instances run during compile-time evaluation" (`check_decls.rs:35843-35853`).
- `base_cache.rs` stores that `Checker` plus the base's parsed syntax as a `BaseCheckpoint` (`check_decls.rs:35014-35026`), keyed on base bytes, compiler identity, environment and the settings in `base_check_config` (`check_decls.rs:35036-35060`). `base_split_refusal` (`check_decls.rs:35062-35103`) and the post-header checks in the split path (`check_decls.rs:35766-35831`) list every case where the program reaches into the base's own checking.

### 1.2 The interface already exists, but the seed never reads it as a checker input

`Iface` (`seed/src/interface.rs:1192-1241`) is written for every checked module and packed into CINCHPK1 (`seed/src/package_interfaces.rs:140-178`). The seed reads it back only for coherence and link checks, for `world` meta rules (`world_ifaces`, `driver.rs:8305-8320`, `check_decls.rs:35308-35320`), and in one test-only importer, `import_iface_assertions` (`check_decls.rs:12683`, called only from `check_decls.rs:55430`). No seed code turns a `resolved` scheme back into a checker type: the only readers of `resolved` walk it for identity graphs (`check_decls.rs:33861-33875`, `34069-34094`).

### 1.3 Stage 3 checks every module against interfaces

`tools/cinch-bootstrap/src/module_build.rs:957-1100` compiles each `compiler/` module with `--emit-object --interfaces provider.cpk`, where `provider.cpk` packs the base rows plus every built dependency's `layer.cpk` contract (`module_build.rs:650-690`). The self-hosted loader parses each contract once into a `LoadedInterface` (`compiler/cinch/load.cinch:78-93`) and the elaborator turns each one into a `DInterface` declaration carrying the whole document (`compiler/cinch/infer.cinch:1112-1130`). Its passes read the rows directly: nominal contracts and kinds (`infer/body.cinch:562-602`, `infer/driver.cinch:685-728`), instance rows (`infer/temporal.cinch:1306-1364`), capability types (`infer/alloc.cinch:562`), foreign rows (`infer/proof.cinch:948`), checked instance method bodies (`infer.cinch:1050`), and value schemes parsed from the row's canonical `scheme` text (`load.cinch:57-58`, `925-927`; `checked-scheme-spelling` at `load.cinch:701-703` requires that text to equal `resolved.scheme`).

Two things the steer assumed are not there yet, in either compiler:

- No interface carries `item_sealed_fact`. `SealedFact` is declared in `compiler/cinch/query/types.cinch:100-105` and nothing produces or reads it. Only `prim_proofs` (a receipt without the statement hash) and `LawFact` status strings travel.
- No interface carries `Transparent` bodies beyond the first-order numeric fragment (`seed/src/total.rs:1-70`: `total_body`, measures, `method_bodies`). `VisTransparent` exists only in the Stage 3 query cache key (`compiler/cinch/query/item-tree.cinch:237-262`). The portable declaration table `native_module` (section 3.3) carries span-free bodies for every portable function, Transparent or not.

### 1.4 The two compilers do not speak one schema today

The seed writes and accepts only schema 11 (`interface.rs:27`, `1912-1916`) and requires `meta_schemas`, `meta_facts`, `meta_rules`, `open_variants` and `call_summary` (`interface.rs:2319-2335`). Stage 3 writes schema 10 (`compiler/cinch/interface.cinch:101-102`) with none of those keys, plus top-level `upgrades` and `hotpatch` that schema 11 moved into `meta_facts` (`compiler/cinch/export.cinch:467-478`). The seed cannot read a Stage 3 `layer.cpk`. `compilation-and-interfaces.md` section 1 ("Both `seed/` and `compiler/` speak interface schema 10") is stale.

### 1.5 Measured shape of the base interface

From `build/Main.cpk` of a one-line program (`main: Int`, `main = 42`), built by the seed at the lane base (`4ec61f8e`), debug profile. The base closure is 55 modules:

| Table | Rows | Structured today |
|---|---|---|
| `exports.values` | 3191 | `resolved` present on 3050; absent on 141 |
| `exports.types` / ctors | 245 / 206 | ctor `resolved` on all 206; field types are display strings |
| `exports.signatures` / methods | 244 / 432 | `resolved` absent on 10 methods |
| `exports.instances` | 264 | `resolved` absent on 1; 45 checked `method_bodies` |
| `exports.native_module` declarations | DSig 1008, DFun 1008, DPrim 466, DInstance 257, DClass 117, DData 55 | 395 identities listed `unsupported` |
| `prim_proofs` / `assertions` / `laws` | 412 / 112 / 53 | fact rows |
| `total_body` on values | 90 | packed checked graphs |

The 141 values without `resolved` are proposition-typed proof items (`data/bool.and-assoc: (a: Bool) -> ... == ...`), refinements over builtin measures (`int-div: Int -> { r: Int | NonZero r } -> Int`), indexed region types (`vec-stream: forall (n: Nat) a region. Ref region Vec n a -> ...`) and the `Nonempty` evidence constraint. The `unsupported` identities are classes with associated declarations (`category/functor.Functor`), `prop` declarations (`algebra/arithmetic.NonZero`), proof items, and every declaration kind `native_wire` has no tag for (section 3.3).

The same run with `CINCH_BASE_CACHE=0 CINCH_TRACE_DRIVER_PHASES=1 cinch check` spent 0.43 s in header collection, 1.19 s in `finish_headers` (layouts, foreign contracts, statics, base `prim` verification) and 1.93 s checking base bodies, out of 3.6 s before staging. Debug build; proportions only.

---

## 2. Inventory: what a consumer's check reads from a dependency

Each row names the checker state the source path derives from the dependency's syntax, where it is filled, what the interface carries today, and in what form. "Display" means a rendered string no reader may parse for identities (`interface.rs:553-555`). "Canonical" means the identity-qualified `resolved` text that Stage 3 parses. "Portable" means the identity-resolved, span-free syntax tree of `native_module` (`seed/src/native_wire.rs`).

### 2.1 Names, modules and parsing

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| Module set, nesting | `module_names`, `parent_module`, `nested_children`, `embedded_modules`, `shadowed_modules` (`check_decls.rs:35404-35432`) | `module`, `imports` (`IfaceRef`), `extra.parent_module` (`check_decls.rs:36378-36383`) | Structured. No `embedded`/package-owner flag. |
| Import views and export surface | `module_views` (`check_decls.rs:6544`), `module_exports`, `module_surface` (`finish_module_surface`, `check_decls.rs:37607`, `37883`), `declared_surface_names` | export rows' `name` plus defining `symbol`; re-exports appear as rows of the facade (`prelude` lists `int-div`) | Structured for public names. Private surface and import aliases absent; the consumer needs only the public surface. |
| Fixities | facade fixity table read before any module parses (`driver.rs:1415-1450`), `module_fixities` (`check_decls.rs:6790`) | `exports.fixities` (public operators) | Structured. The driver must read it before parsing the program (section 4.6). |
| Name resolution recorded in syntax | `declaration_bindings`, `ast::Name::record_binding` (`check_decls.rs:6596-6605`); the reason `BaseCheckpoint` keeps the AST (`check_decls.rs:35018-35020`) | portable syntax is already identity-resolved (`native_wire.rs:846`, resolver at `check_decls.rs:36252-36277`) | Portable. |

### 2.2 Types and declarations

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| `data`, `record`, constructors | `TypeKind` (`check.rs:5171-5185`), `types`/`qualified_types` (`check_decls.rs:3104`), constructor `values`, `ctor_local_ty_params`, `strict_positive_payload` | `TypeExport` (`interface.rs:605-625`), `CtorExport` (`interface.rs:532-541`), `NominalContract` (`interface.rs:576-589`); `DData`/`DRecord` portable rows | Ctor schemes canonical; field types display; positivity payload and GADT local parameters absent. |
| `codata`, `opaque`, capability, `Share` | `codata_types` (`check_decls.rs:5804`), `capability_types` (`5678`) | `TypeExport.kind`, `capability`, `share`; `DCodata` portable | `opaque` and `codata` without portable rows. |
| Refinement types (`refine`) | `TypeKind.refine: RefineInfo` (`check.rs:4971`) | `RefinementExport { binder, carrier, predicate }` (`interface.rs:637-641`) | Display strings. |
| Type aliases | `type_aliases` (`check_decls.rs:3369`), `expanded_type_aliases` | `extra.type_aliases` on 3 of 55 modules | Partial, no portable row. |
| Type and data families, instances | `idx_type_families` (`check_decls.rs:5535`, `8547`), `data_type_family_returns` (`8550`), `data_instance_patterns`, `data_instance_ctors`, `open_data_families`, `data_family_ctor_modules` | Seed writes none. Stage 3 writes `type_families`, `data_families`, `promoted_ctors`, `data_param_kinds`, `promoted_fns` (`export.cinch:450-462`); the seed keeps them as opaque `extra` (`interface.rs:2337-2341`) | Gap. Family equations are `Transparent` and must be span-free bodies. |
| Effects and operations | `effects: EffectInfo` (`check.rs:5755`, filled `check_decls.rs:9329`), `effect_bindings` (`6578`), `effect_ops`, `type_param_effects` | operations as values with display-only schemes (`export.cinch:65-67`) | Gap: no effect declaration row. |
| Module parameters and units | `module_params` (`check_decls.rs:10477`), `own_mod_param_asts`/`mod_param_asts` (AST), `unit_decls` (`6774`) | `params` (display), `units` (`UnitExport`) | Display; parameter syntax absent. |

### 2.3 Values and schemes

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| Value schemes | `ValueInfo` (`check.rs:4953-4958`), `values`/`qualified` (`check_decls.rs:1129-1186`), `top_schemes` (`4689`), `syntax_implicit_values`, `syntax_context_values` | `ValueExport.scheme` (display) and `resolved: ResolvedScheme` (canonical text plus `quantifiers`, `nominals`, `measures`; `interface.rs:504-563`) | Canonical on 3050/3191. Effects (`[IO r]`), multiplicities (`%1`), refinements (`{ r: T | p }`), dependent binders and `=>` constraints are spelled in the text. Absent for propositions, measure refinements, indexed region types. |
| Private values | same tables, every module member | only portable `DSig` rows and `native_module.bindings` (`resolved` per function body, `native_wire.rs:11-15`) | Portable for supported declarations. |
| Kernel eligibility, keyed ordering | `fn_hints` (`check_decls.rs:30191`) | `ValueExport.kernel`, `keyed_ordering` | Structured. |

### 2.4 Classes and instances

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| Classes | `SigInfo` (`check.rs:5432-5440`) with `defaults: Vec<(String, Vec<ast::Equation>)>`; `sigs`/`class_sigs`/`qualified_sigs` (`check_decls.rs:5679-5681`), `method_defaults` (`11142`), `class_law_contracts` (`9141`) | `SigExport`, `MethodExport` (slot, canonical scheme, `default` clauses JSON), `ClassLawExport` syntax (`interface.rs:645-734`); `DClass` portable | Defaults are re-checked inside every consumer instance that omits them, so their syntax and spans are needed. Associated members unsupported in `DClass` (`native_wire.rs:667`). |
| Instances and coherence | `InstanceInfo` (`check.rs:5452-5468`), `instance_list` (`check_decls.rs:11189`), `instances` (by class), `instances_by_name`, `instance_declarations`, `known_inst_names`, `instance_defs_pending` (`6937`), `named_instance_methods`, `DeclarationInstanceSeed` fixpoint (`check_decls.rs:35631-35672`) | `InstanceExport` (`interface.rs:738-756`): target and context display, `resolved`, `method_contracts`, `method_bodies`, `implicit`; `DInstance` portable; `check_coherence` (`interface.rs:128-150`) | Ordinal in `instance_list` not recorded; resolution and ambiguity messages depend on it. Unnamed instances are named from their span (`native_wire.rs:686`). |
| Derived instances | each `deriving` clause is a `compiler/DeriveRequest` row (`collect_pending_derive_requests`, `check_decls.rs`) that a `meta rule` answers with generated declarations, the base's derivers in `packages/stdlib/meta/derive/` | appear as ordinary instances | No provenance that an instance was derived. |
| Represent instances, niches | `represent_instances`, `implicit_reprs` (`check_represent.rs:432-434`), `poly_repr_templates` (`2417`), `niche_plans` (`check_decls.rs:30427`), `layout_recipes` (`8280`), `unboxed_ctors` (`30260`) | `abi.layouts` for `repr` types only, `units` | Recomputable from headers; plans absent. |

### 2.5 Proof-bearing items, Transparent bodies, prims

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| `prop`, logical, `spec`, `corec`, proofs | `prop_defs` (`check_decls.rs:8675`), `logical`/`corec` (`4919-4922`), `spec_equations` (`7152`), `checked_proofs` (`10723`), `proof_todos`, `lemma_records`, `proof_records` | proof items as values without `resolved`; `assumptions.declared` | Gap: no sealed fact. |
| Simp lemmas and rewrite rules | `simp_lemmas` (`check_decls.rs:10735`, `47636`), read across modules by the consumer (`check_terms.rs:10734-10745`); `rewrites`, `pending_law_rewrites` (`47652`, `48618`) | none | Gap. |
| Laws | `law_obligations`, `law_rows` (`check_decls.rs:19381-19406`), `mutation_laws` | `LawFact` (status string), `ClassLawExport.syntax` | Status only. |
| Transparent bodies for unfolding | `erasure_bodies` (`check_decls.rs:17877-17880`), `interface_total_bodies` (`check_total.rs:631`), `ev_poly_defs` (`check_decls.rs:17915`), `native_source_cohort` | `total_body`, `measures`, `method_bodies` (first-order numeric graphs); portable `DFun` rows (all supported functions) | The split path refuses a program whose "proofs reach base definitions" (`check_decls.rs:35815-35822`); bodies beyond the numeric fragment travel only as portable syntax. |
| `prim` plans and receipts | `pending_prims` (`check_decls.rs:7770`), `prims`, `prims_by_unit` (`check.rs:9019`), `PrimPlan` (`core.rs:5577`), verified by `check_prims_for` (`check_decls.rs:18302`) | `prim_proofs` (`PrimProofFact`, no body hash, `interface.rs:993-999`); `DPrim` portable rows carry the target IR text | Consumer needs a `PrimPlan` for every prim it calls; the receipt must replace re-verification. |
| Safety, cancellation, termination | `safety_attrs` (`check_decls.rs:28204`), `safety_facts` (`12624`), `module_safety` (`6438`), `diverges_defs` (`4786`), `decreases_attrs`, wrap sets | `AssertionFact` (sorted strings) | Structured strings; `import_iface_assertions` is the model importer. |
| Foreign, statics | `foreign_plans` (`check_decls.rs:2028-2043`), `module_foreign`, `statics` (`18263`) | `ForeignExport` (structured), `assumptions.foreign` | Statics absent. |
| Task forwarders | `task_forwarders`, `prepare_task_forwarders` | none; Stage 3 says their transfer obligations "cannot travel through this interface schema" (`export.cinch:866-874`) | Gap. |

### 2.6 Compile-time evaluation and staging

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| Ordinary definitions run at compile time | `compile_ordinary_on_demand` checks a definition early from `top_equations` of any module (`check_decls.rs:39781-39830`) | portable `DFun` rows (only `modifier: None` equations, `native_wire.rs:627-633`) | Portable, unspanned. |
| Instance methods run at compile time | `ensure_instance` re-checks a pending instance declaration (`check_decls.rs:39835-39860`), `eval_dictionary_projection` | `DInstance` portable | Portable, unspanned. |
| `stage` definitions and macros | `staging` (`check_decls.rs:4929-4932`), `macros: MacroInfo` with definition span (`check.rs:7775-7784`, `check_decls.rs:4940`), `compile_unit` (`check_decls.rs:37530`), `stage_definition_scopes`, `staging_fns`, `macro_attr_names`, `module_stage_imports` | none (stage-modified equations are not portable rows) | Gap. Hygiene requires definition-site resolution (spec section 8), which identity-resolved syntax gives by construction. |
| Expansion provenance | expansion arena indexed by generated span (`seed/src/lexer.rs:160-170`) | none | Gap; base checks record no expansions today (`check_decls.rs:35756-35757`). |

### 2.7 Meta, reflection and open types

| Item | Seed state (filled at) | Interface today | Form / gap |
|---|---|---|---|
| Meta declarations | `meta_state` (`meta_driver.rs:427`): tables, lattices, attrs, rules, lints, facts, `use meta`, snapshots, tests, `meta fn` names (`check_decls.rs:6945-7075`) | `meta_schemas`, `meta_facts`, `meta_rules` (serialized `RelPlan`), `call_summary` | Structured for exported tables and rules. Seed only. |
| Reflection projections | `source_decls_snap` (`check_decls.rs:6624-6626`) feeds `meta/source-decls` (`44389-44420`), `meta/types`/`meta/fields`/`meta/ctors` (`44730-44960`), `meta/source-instances`/`meta/instances` (`45150-45170`), `meta/ParamNeeds` from syntax types (`45390-45420`), derive requests (`44654`) | none | Gap. All skip `embedded_modules` (the base) but include vendored modules, whose rows come from their source today. |
| Open types | `open_type_scopes` (`check_decls.rs:5563`, `9354`), `static_open_ctors`, `open_world_ctors_meta`, `meta_open_variants`, `seal_package_open_data` (`49397`) | `TypeExport.open_scope`, `open_variants` | Structured; already applied from `world_ifaces` (`check_decls.rs:35308-35320`). |
| Upgrades, hotpatch | `upgrade_evidence` (`check_decls.rs:20950`), `hotpatch_entries` (`20976`) | `meta_facts` rows | Structured. |

### 2.8 Editor, diagnostics, determinism

| Item | Seed state | Interface today | Gap |
|---|---|---|---|
| Go-to-definition, hover | `analysis.rs:1491-1502` parses the prelude to index it; `editor_references` | none | Needs provenance (section 3.4) or the shipped source. |
| Diagnostic locations | `Span` is an interned `(line, col)` (`lexer.rs:28-40`); the file comes from `module_files` (`check_decls.rs:34878-34888`) | none | Needs provenance. |
| Name counters | `lam_counter` is global: hoisted lambdas are `{hint}.lam{n}` (`check.rs:790-860`), `letrec#n` (`check.rs:21399`), `$law-equality-n`, `<law-predicate>.n`, optic names | n/a | A program's symbol names depend on how many lambdas its dependencies hoisted. |
| Interned ids, display | `value_layout_intern`, `region_counter` (`check.rs:8494`), `?m{n}` display (`types.rs:4747`) | n/a | Same dependence. |

---

## 3. The interface schema both compilers read

### 3.1 One schema, versioned inside CINCHPK1 v1

- The file format stays CINCHPK1 format 1: the nine sections (`strings`, `modules`, `values`, `bodies`, `edges`, `nodes`, `operands`, `documents`, `abi`; `package_interfaces.rs:140-178`) and the tagged document encoding (`package_interfaces.rs:217-310`) do not change. Everything below is new keys inside each module's document.
- The document's `schema` is 12. The seed writes and requires 12 from slice 0 (`seed/src/interface.rs`). Stage 3's move from 10 to 12 is on the integration owner's Stage 3 parity list: it writes `meta_schemas`, `meta_facts`, `meta_rules`, `open_variants` and `call_summary` (empty where it has no meta implementation), stops writing top-level `upgrades`/`hotpatch`, and produces and consumes the sealed facts (section 3.5) and Transparent bodies (section 3.3) the seed defines. The library-provider pin does not move in this lane. Both readers reject any other version; there is no compatibility shim.
- Schema 12 carries `item_sealed_fact` and Transparent bodies as required tables. The seed starts writing them in slices 3 and 4; until then a seed-written schema 12 document lacks them, which is safe because nothing imports a package before slice 7 except the opt-in, refusing importer.
- Each new table carries its own `schema` integer, as `native_module` already does (`native_wire.rs:1428-1430`), so a table can evolve without renumbering the document.
- `compilation-and-interfaces.md` section 1 records the skew until Stage 3 lands its half.

### 3.2 Contract rows (existing, made total)

`exports.values`, `types`, `signatures`, `instances`, `fixities`, `foreign` and their `resolved` schemes stay the contract projection that `iface_hash` covers and Stage 3 elaborates. Schema 12 makes `resolved` mandatory on every value, constructor, method and instance row of a module that publishes a declaration table: the 152 rows absent today (section 1.5) gain canonical spellings for propositions (`==`, `<=` over identity-qualified terms), builtin measure refinements (`NonZero`, `r < a1`), indexed region types and evidence constraints. The importer validates against these rows (section 4.3); it does not elaborate them.

### 3.3 Declaration table (`exports.native_module`, generalized)

The table every seed interface already carries (`check_decls.rs:36376`, refused if missing at `36370-36375`) becomes the module's complete declaration table, schema 2:

```text
native_module = { schema: 2, module, source_hash,
                  declarations: [Decl],        -- every declaration of the module, public and private
                  bindings: [{identity, resolved, mutator}],
                  unsupported: [] }            -- must be empty for an importable module
```

- Syntax is identity-resolved and span-free, as today: every global reference is an `i.`-spelled identity (`interface.rs:80-95`), every binder is local, so a reader needs no scope and definition-site resolution holds by construction (spec section 8).
- Coverage grows from `DSig DFun DData DRecord DCodata DClass DInstance DPrim DMutator` (`native_wire.rs:626-707`) to every `ast::Decl` variant (`ast.rs:2190-2220`): `DTypeAlias`, `DOpaque`, `DRefine`/`DProp`, `DTypeFamily` with equations, `DDataFamily`, `DTypeInstance`, `DDataInstance`, `DOpenData`, `DExtend`, `DEffect` with operations, `DStatic`, `DForeign`, `DProof`/`DSpec`/`DLaw`/`DRewrite`/`DCorec` (statement and body), class associated members, `stage`- and `macro`-modified `DSig`/`DFun`, every `meta` declaration (`MetaDecl` variants at `ast.rs:1924-1965`), module parameter blocks, and a generic `DAttributed [attr] decl` wrapper so attributes travel with the declaration. Tags follow Stage 3's existing spellings in `compiler/cinch/mutation-wire.cinch:205-222` and `compiler/cinch/incremental.cinch:100-170` (`DEffect`, `DForeign`, `DStatic`, `DOpaque`, `DRefine`, `DFixity`, ...). Stage 3 parity: its `declaration-document` gains the same tags and its `native-module-valid` (`mutation-wire.cinch:424-440`) the same schema.
- Declaration order is source order within the module. The table is the only carrier of a declaration's syntax; there is no second encoding of the same declaration.
- Two hashes (decision 3). The **contract hash** (`iface_hash`) covers signatures, nominal contracts, layouts, sealed facts and the bodies of Transparent items (`total`, `refine`, `spec`, `type family`, `stage`); it drives early cutoff. The bodies of every other declaration move to an implementation part of the table covered by a separate **body hash**. Only consumers that lower across module boundaries (`LoweringWhole` in `AGENTS.md`; in the seed: cross-module unfolding and `Val`-template specialization of `--package-object` artifacts) depend on the body hash, so a whole-program build invalidates on a body edit while module-scope and local-scope builds cut off. The seed has no `LoweringScope` value yet; slice 1 introduces the build-scope choice that selects which hash a consumer keys on, with one test per scope. Compile-time evaluation of an imported definition reads its body, so a consumer that evaluated one at compile time records that definition's body hash among its inputs.

### 3.4 Provenance table (`provenance`, outside the contract hash)

```text
provenance = { schema: 1, file: "<package-relative path>",
               spans: [[decl_index, [[line, col], ...]]],    -- pre-order over span-bearing nodes
               expansions: [[call_span, macro_identity]] }
```

- One `(line, col)` per span-bearing node, in the pre-order the decoder visits, per declaration. The decoder zips them back as it rebuilds syntax; a count mismatch refuses the artifact.
- `provenance` is excluded from `iface_hash` exactly as `source_hash`, `compiler` and `units` are (`interface.rs:1716-1755`): moving a definition does not change the contract, and Transparent bodies in the contract stay span-free as `AGENTS.md` requires.
- Unnamed instances are named from their span (`native_wire.rs:686`), so their spans must round-trip exactly.

### 3.5 Sealed facts (`sealed`, in the contract hash)

One row per proof-bearing item (`proof`, `spec`, `law`, `rewrite`, `prim`, `corec`), field for field Stage 3's `SealedFact` (`query/types.cinch:100-105`) plus the receipt it hashes:

```text
sealed = [{ name: <identity>, kind, statement_hash, sealed: Bool,
            receipt: { tier, tcb: [..], semantics_id, evidence_hash } , receipt_hash }]
```

- `statement_hash` is the FNV hash of the item's canonical, span-free statement (its portable declaration row minus the body for opaque proofs).
- The table is required in schema 12 (decision 6). `prim_proofs`, the law `status` strings and `ContractFact` become projections of `sealed`; they are kept as views for readers, not as second sources.
- The importer never re-runs a verification the receipt covers; a consumer that needs a stronger tier than the receipt names re-verifies from the portable row and reports it as its own receipt.

### 3.6 Instance ordinals and derived provenance

`InstanceExport` gains `ordinal` (the instance's position among the module's instances in collection order) and `derived: Option<class identity>`. Both are in the contract hash: instance search order is observable in diagnostics.

### 3.7 What stays outside the importer

- `ifaceopt` Core templates and bodies (`seed/src/ifaceopt.rs:1-45`) remain optimisation artifacts for the inliner, outside interface identity. The importer never reads them; compile-time evaluation uses portable bodies (section 4.5).
- Object code and execution ABI (`abi` section, `package.abi.json`) belong to the BaseAsLibrary lane.

---

## 4. The importer

### 4.1 Imported and source modules

The checker gets one new input: the mapped packages a build checks against. Every module is either **source** (parsed and checked as today) or **imported** (from a mapped package). `Checker` gains `imported: HashMap<String, ImportedModule>` recording the package identity, document and contract hash per imported module. Imported modules:

- are never passed to `check_module_bodies`, never produce `FnDef`s in `fns`, never get `fns` removed afterwards;
- answer every header query (`lookup_type`, `resolve_var`, `lookup_sig`, instance search) from the same tables a source module fills, so no consumer-side reader needs to know where an item came from;
- publish their interface by passing the package's own document through unchanged, so `build/Main.cpk` is byte-identical to the source path's (`seed/tests/base_cache.rs:166-189` pins this for the cache);
- keep the base's `embedded_modules` membership, whose reflection exclusions (`check_decls.rs:44305`, `44390`, `44834`, `45160`) slice 5 removes on both paths (section 4.5).

### 4.2 Admission

Before any table is touched, per package, in manifest order:

1. CINCHPK1 header and section directory (`package_interfaces.rs:140-178`); every document's `iface_hash` and module name against the manifest row (`package_interfaces.rs:198-224`).
2. Schema 12; every table schema known; `native_module.unsupported` empty.
3. Profile identity: the package was built for the consumer's target profile, build profiles, staging mode and checker settings, the same inputs `base_check_config` keys on today (`check_decls.rs:35036-35060`). Conditional declarations are resolved before syntax exists (`check_decls.rs:35150-35155`), so a package is per-profile.
4. Compiler identity: the artifact's `compiler` equals this compiler's. A mismatch refuses with a diagnostic naming both; it never falls back silently.
5. Import closure: every `IfaceRef` resolves to an admitted module with the same hash.

### 4.3 Header import

The importer decodes each imported module's declaration table into header syntax (signatures, type, class, instance, effect, family and meta declarations; bodies stay undecoded rows) with names pre-bound to their identities and spans restored from provenance, then runs the checker's own header passes over it: Steps 1 to 5 (`check_decls.rs:35466-35625`), `convert_instance_heads`, `validate_scheme_and_type_opacity`, `finish_headers` minus verification. This is the "base only" half of today's split path (`HeaderPart::Base`, `check_decls.rs:35629-35672`), fed from the artifact instead of the parser.

- Identical tables by construction: the same conversion code runs over the same identity-resolved syntax, in the same module order (the package's SCC order, `interface.rs:425-468`), so schemes, kinds, instance ordinals and layout plans match the source path's.
- Validation, not a second source: after import, each imported value, constructor, method and instance's scheme is rendered canonically and compared with its contract row's `resolved.scheme`; `compute_layouts` results are compared with `abi.layouts`. A mismatch is a hard error naming the item and both spellings (decision 1); the importer never falls back to checking the dependency from source.
- `prim` plans are built from `DPrim` rows; `check_prims_for` admits the `sealed` receipt instead of verifying (`check_decls.rs:18302`, `18860-18880`). Laws, safety assertions and divergence facts install from `sealed` and `assertions` (generalizing `import_iface_assertions`, `check_decls.rs:12683-12700`).
- Cost: header collection was 0.43 s of a 3.6 s base check in the measurement of section 1.5; verification and body checking, the rest, do not run.

Why replay headers rather than install checked tables directly: the alternative is a serialization of the seed's `Ty`/`Scheme`/`TypeKind`/`InstanceInfo`, which is a seed-private encoding Stage 3 cannot read, the "checked-checker-state snapshot" this lane replaces under another name. Elaborating a contract row's canonical text instead (Stage 3's approach) covers public items only, while the seed checker reads private instances, private helpers of Transparent bodies and private types reached through nominal contracts; and re-deriving a scheme from its rendering is not guaranteed to reproduce binder names and order byte for byte. Header replay reads the one shared declaration table, covers private items, and reuses the code whose output it must equal.

### 4.4 Bodies the consumer needs

Imported bodies are decoded lazily, only for these readers, and checked by the ordinary checker exactly when the source path would check them:

| Reader | Source path today | Interface path |
|---|---|---|
| Compile-time evaluation of an ordinary definition | `compile_ordinary_on_demand` (`check_decls.rs:39781-39830`) over `top_equations` | same function; `top_equations` decodes the definition's `DFun` row on first use |
| Compile-time instance methods | `ensure_instance` (`check_decls.rs:39835-39860`) | same; decodes the `DInstance` row |
| `stage` definitions and macros | `compile_unit` (`check_decls.rs:37530`) | same; decodes stage-modified rows; `MacroInfo.span` from provenance |
| Class defaults in consumer instances | `SigInfo.defaults` AST | decoded from `DClass` member rows with spans |
| Proof unfolding of Transparent items | `erasure_bodies`, `interface_total_bodies`, `native_source_cohort` | decoded Transparent row, checked on demand, recorded in `checked_early` |
| Simp lemmas, rewrites | `simp_lemmas`, `rewrites` from checked proofs | rebuilt from `DProof`/`DRewrite` statements; soundness from `sealed` |

A body checked on demand for an imported module is checked under that module's scope, which for identity-resolved syntax is empty: no consumer declaration can capture a name in it (spec section 8).

### 4.5 Meta tables and reflection

- Imported `meta` declarations decode into `meta_state` as Step 5 collects them from source (`check_decls.rs:6945-7075`), with spans from provenance.
- `source_decls_snap` (`check_decls.rs:6624-6626`) is filled from the decoded declaration table, attributes included, so `populate_meta_step1`/`step2` (`check_decls.rs:44216`, `44717`) produce the reflection rows from imported declarations with the same code that produces them from source.
- Reflection scope (user decision): reflection covers the program, the base and every dependency package. For a dependency's declarations it covers exported declarations only, as the relational metaprogramming design specifies: `package` and `world` scopes see "exported only" rows of dependencies ([`relational-metaprogramming-proposal.md`](relational-metaprogramming-proposal.md) section 3.3), and the Step 2 table column "Exported to `world`?" reads "Exported types" for `meta/types` and "Exported types (non-opaque)" for `meta/fields` and `meta/ctors`. Instances are the exception: every instance, exported or not. Today the base is excluded (`check_decls.rs:44305`, `44390`, `44834`, `45160`); slice 5 removes those exclusions on both paths, so the change lands on the source path first and the differential runner compares the new behaviour.
- Instances are global, as in Haskell: every instance of the base and of every dependency is visible to resolution without an export, and appears in `meta/instances`, `meta/source-instances` and `has-instance`. Named instances may share a name across modules, so reflection identifies an instance by its fully qualified identity (module and name), never by the bare name.
- `world_ifaces` stops being a separate list: imported modules are the world. `apply_program`'s open-scope install (`check_decls.rs:35308-35320`) and Step 3 demand (`check_decls.rs:35887-35960`) read the imported modules.

### 4.6 Driver

- The base package's exported fixities are read from its artifact before the program is parsed, replacing the facade parse in `parse_prelude_package` (`driver.rs:1415-1450`).
- Modules covered by a mapped package are removed from `project.order` before parsing, not only from `emit_modules` (`driver.rs:8040-8051`).
- WIT adapters (decision 7): today their vocabulary is spliced into the facade text before parsing (`driver.rs:4320-4337`) and forces an inline base (`check_decls.rs:35082-35084`). They become a generated source module that imports the base and is checked as source.

### 4.7 Diagnostics

A diagnostic located in an imported module (a default method body failing at the consumer's instance, a compile-time evaluation error inside a dependency function, a macro expansion) renders with the span from provenance and the file the source path would print. Slice 0 makes the source path print `<package>/<package-relative path>` for every dependency module (decision 5): a base module prints as `cinch/stdlib/data/list.cinch` (`base_module_display`, `seed/src/driver.rs`), a vendored module as its package name followed by its manifest path, a toolchain `CINCH_STDLIB` module likewise. The project's own modules and single-file programs keep the path the driver discovered. The checker's `module_files`, which diagnostics and expansion provenance print, takes these names (`diagnostic_files`, `seed/src/check_decls.rs`); file reads such as meta snapshots keep the real paths in `StagingCx.files`. The provenance `file` of slice 1 is the same string.

### 4.8 Closed dependencies and open-type templates

Dependencies, the base included, are checked once and are closed (user decision): a dependency's bodies never see a consumer's instances, declarations or module names, and everything a dependency checked is final. One exception: library code that uses an open type a program can extend (`open data` and its variants, and the other extension points `seal_package_open_data` closes, `check_decls.rs:49397`) must stay compatible with the program's extensions. For such code the artifact carries a body-level template (the portable declaration row of each definition that matches on, constructs from or dispatches over an open type, with spans) and the consumer finalizes it at program compile time against the closed set of extensions: the program's variants and every dependency's `open_variants`. Finalization runs the ordinary checker over the template, after the program's open-type extensions are collected, and is the only case in which a dependency body is checked during a consumer's build. Which definitions need templates is decided when the package is checked: every definition whose checked body references an open type's constructors, match or dispatch table.

### 4.9 Polymorphic exports: precompiled copies and instantiation objects

The seed lowers a polymorphic function per *class vector*, one representation class (`Raw`, `Obj`, `TObj`, `Wide`, `Val{size, align}`) per type parameter. The class decides the layout of every structure built over the parameter, not only the parameter's own word: `List a` at `a = Raw` stores raw words in its cells, at `a = Obj` counted pointers. No single copy can serve every consumer, and boxing at the call boundary cannot convert a nested structure. A consumer that has the dependency's body makes the copy it needs itself (`name@<letters>`, `repr::spec_name`). A consumer checked against the dependency's interface has no body, so the copy comes from the package, in two tiers. As with Rust generics across crates, library code is instantiated at program build time from a template; it is not optimised across the boundary (inlining stays whole scope, slice 6).

**No eager copies.** A package object defines only the copies its own code reaches and keeps (its own calls are often specialised into the caller: `loudest` calls `total` at `Int`, and the object keeps no `total` copy at all). A consumer with no body binds each reference at a concrete vector to such a copy when the object defines it (`specialize::bind_imported_copies`), and otherwise demands an instantiation object for it (slice 2b, below). Slice 2 copied the function from the template into the consumer's own program when the encoder handled its body and refused every other call; slice 2b replaced both.

Precompiling every exported polymorphic function eagerly at every vector over `{Raw, Obj, TObj, Wide}` up to three type parameters was tried and dropped. Measured against lane/integrate b66cae18, it made the base artifact's cold build 36.9 s instead of 15.8 s, `base.o` 11.7 MB instead of 4.0 MB, `base.ll` 42.2 MB instead of 15.1 MB, `package.cpk` 6.9 MB instead of 5.7 MB, and a trivial warm `cinch run` 2.20 s instead of 1.98 s (median of 5). None of those copies were used: every build checks the base from source and makes its own copies, and only interface checking, which is opt-in, would call them.

**Templates and instantiation objects (slice 2b, done).**
- *Templates.* Every exported polymorphic function ships its checked, lowered body as a template in the package's optimisation table: the portable Core encoding (`ifaceopt::encode_core_with`). Templates alone also encode method sites (`DictProj` with its class and the site's own class letters), `Bubble`, and join points (`join`/`jump`), so dictionary-taking bodies such as `total` encode; across `acme/util` and the whole base no exported polymorphic body is refused. A package build (`emit-object` of its own modules) refuses a body that cannot be encoded, naming the function and the construct (`ifaceopt::ModuleBodyIndex::template_refusals`, checked in `driver::write_artifacts`). Templates are pinned to the module's implementation key, like unfoldings, and never enter the consumer's program.
- *Instantiation.* A reference at a vector no linked object defines is a demand `(unit, vector)` (`instantiate::Demand`). `driver::build_instantiation` makes its object in isolation: the consumer's checked program minus the consumer's own modules and instances and minus `main`, plus the package templates, pruned to the demanded root before optimisation, optimised with the root as the only object root, and emitted with the package as foreign code. The object defines the root's copy and every copy of a template it reaches (`odr_units`); base units it uses are private copies; package monomorphic units it calls are referenced through their package ABIs. Its ABI (`kind = instantiation`, no modules, no interface refs) is published like a package's and its imported units are bound like a package object's.
- *Instantiation key.* `instantiate::Instantiator::key` hashes the compiler identity, the base digest, the target profile, the codegen profile (clang optimisation level and the simplifier), the demand, the encoded templates of every template the root's closure reaches, the contracts of the package modules that closure calls (their signatures, not their bodies), and the build's keyed environment (`base_artifact::KEY_FREE_VARIABLES`, plus the store). The copy's name is deterministic (`text/util.total@O`) and does not include the key: a consumer object only references the name, so a package body edit invalidates the instantiation object and never a consumer's object at `local` or `module` lowering scope.
- *Demands.* A package object never embeds an instantiation of another package's generic. When its own code calls a foreign polymorphic function at a vector the foreign package's object does not define, it references the copy name and records `(unit, vector)` under `instantiation_demands` in its ABI (outside the contract hash).
- *Resolution, once per link.* `build` and `run` take the union of the program's demands and every linked package object's recorded demands, drop pairs a linked object already defines (a copy the defining package's own code uses is canonical), and instantiate each remaining key once (packages A and B both calling C's `total` at `O` link one copy). `check` instantiates nothing; `emit-ir` and `emit-object` instantiate their own demands, since binding a copy reads its ABI.
- *Cache.* Instantiation objects live in the shared cache under `instantiation/<key>/` (`instantiation.o` beside `build/package.cpk`), built in a temporary directory and renamed into place. Two programs or two lanes needing the same key reuse the object; the same key produces a byte-identical object, whoever demanded it. A cached whole-program build lists its instantiation objects in a sidecar and is reused only while they all exist. `CINCH_DEBUG_INSTANTIATION` reports each hit, miss and store.
- *Linkage.* An instantiation object defines its copies and their `.object-closure` entries `weak_odr`: a coalesced weak definition on Mach-O, a weak definition on ELF. A transitive copy shared by two instantiation objects, or carried by a stale object, merges instead of failing with a duplicate symbol.
- *Not shared.* A program's own value specialisations of linked code (`name.sp121`) and its own type specialisations of bodies it holds are program-owned private copies with internal linkage (`driver::linked_private_units`); they never enter the demand set. Checked from source at `whole` scope the program holds every body and copies polymorphic functions itself, as before.
- *Tests.* `seed/tests/instantiation_objects.rs`: `total` at `O` and `T` from an interface-checked program, with the program only referencing both copies; packages A and B both demanding `total@O` reference it, define nothing, and the program links one copy (`nm`); a second build hits the cache without rebuilding the object; two different programs demanding the same copy produce one key and identical bytes; a body edit to `total` leaves a module-scope consumer package's object byte-identical, makes a new instantiation object, and runs the new body. `interface_differential`: `emit-ir` and `build` instantiate alike, cold and warm against a source-checked cache entry.

---

## 5. Differential testing

Every slice is gated on byte-identical outputs between the source path and the interface path.

1. **Modes.** `DriverOptions` gains `dependency_checking: Source | Interface`. `Source` is today's behaviour; `Interface` maps the packages the build names (`--package-object`, and the base artifact from slice 8). Both modes run in one binary.
2. **Corpus runner** (`seed/tests/interface_differential.rs`): for each program, build the dependency artifacts once (`cinch emit-object` / `pkg::materialize`), then run `check`, `emit-ir`, `build` and `core emit --stage=checked` in both modes and compare exit status, stdout, stderr, SARIF, the `.ll`, `build/<entry>.cpk` and the Core dump byte for byte. A linked program is compared byte for byte at `module` scope, and at `whole` scope by everything except the `.ll` and the manifest's optimiser reports until slice 6 (section 6.1). Corpus: `seed/tests` programs (`package_link`, `pkg_postgres`, `m1_3b_relational_pipeline`, `m1_3c_relational_pipeline`, the `meta_*` suites, `termination_regressions`), `examples/`, the checked reference examples, a set of deliberately failing programs (one per diagnostic family that can point into a dependency), and the `compiler/` module graph as the largest consumer of the base.
3. **Table digest.** A debug-only `Checker::import_digest()` renders, sorted, every table section 2 lists for the imported modules. In `Interface` mode under `CINCH_INTERFACE_CHECK=verify`, the driver also runs the source path in-process and reports the first differing table and key. End-output diffs say that something differs; the digest says which table.
4. **Self-consistency first.** Slice 0 lands the runner comparing the source path against itself (two cold runs; `seed/tests/interface_differential.rs`) so nondeterminism is found before any importer code exists, plus a test that a program's own generated names do not move when a dependency's body changes.
5. **Reference path.** The reference is the split path (base checked alone, program on top), not the combined check: dependencies are closed (section 4.8).

---

## 6. Slice plan

Each slice lands green on the full gates (`cargo test --lib` against the recorded failure baseline, `package_link`, `pkg_postgres`, `m1_3b_relational_pipeline`, `m1_3c_relational_pipeline`, `m1_3d_wrap_fn`, `lib_sql_v2`, `base_cache`, the `meta_*` suites, `lsp_meta`, `termination_regressions`, the differential runner). Until slice 7 the importer runs only under `dependency_checking = Interface`, which nothing selects by default; it refuses a package it cannot fully import with a diagnostic naming the declaration, and never falls back to source or mixes source and imported checking within one package (decision 8). After slice 8 there is no source path for dependencies at all.

| Slice | Content | Stage 3 parity | Rough size |
|---|---|---|---|
| 0. Determinism and schema (done) | Generated names counted per stem, every stem naming its definition or module: hoisted `{definition}.lam{n}`/`.poly{n}`, optic helpers `{definition}$optic_{kind}_{n}`, and per module `{module}.letrec#{n}`, `$law-equality-{n}`, `<law-predicate>.{module}.{n}`, `<builtin>.refine-{kind}-{module}#{n}` (the last was numbered by the checker's whole `fns` length); dependency diagnostics print `<package>/<path>`; seed schema 12; differential runner, source against source. | schema 12 on the parity list | M |
| 1. Types, values, effects (done, section 6.1) | Declaration table schema 2 for `DSig`, data/record/codata/opaque, aliases, effects and operations, fixities; provenance table; decoder to header syntax; header import Steps 1 to 5 for these kinds; values without `resolved` refused at admission by kind; scheme and layout validation as hard errors; `Checker.imported`; `.cpk` passthrough; contract hash and body hash split with a build-scope choice and one test per scope; `DriverOptions.dependency_checking`. | same tags in `declaration-document`; `provenance` written; two hashes | L, about 3000 lines |
| 2. Classes, instances, coherence (done, section 6.2) | `DSignature` and `DInstanceHead` header rows beside the `DClass`/`DInstance` body rows; class defaults as span-carrying terms; laws; deriving clauses on data and codata rows; header-only instance processing for imported modules; dictionary rows in the package ABI; calls to a package's polymorphic functions bound to the copies its object defines (slice 2b instantiates the rest, section 4.9); a program's copies of linked units are its own private units; builtin class constraints in resolved schemes; class, instance and record-field validation. Associated class members, deriving strategies and `Represent` instances stay refused. | `ordinal`, `derived` | L, about 2000 lines |
| 2b. Templates and instantiation objects (done, section 4.9) | Every exported polymorphic function ships a template (dictionary-taking bodies included); a link resolves the union of demanded (unit, class vector) pairs to copies the defining object already has or to instantiation objects, one per instantiation key, cached in the shared cache, emitted `weak_odr`; package objects record foreign demands instead of embedding them; no eager precompiled copies (section 4.9). | templates in the declaration document | M-L, about 1500 lines |
| 3. Families, Transparent bodies, open-type templates | `DTypeFamily`/`DDataFamily`/instances with span-free equations (replacing Stage 3's `extra.type_families` tables with declaration rows); `refine`, `spec`, `total`, `stage` bodies; on-demand body check for unfolding and `native_source_cohort`; open-type templates and their finalization against the program's extensions (section 4.8). A value whose scheme is family-typed (refused today: no resolved scheme) carries whether it is family-layout dependent and, if so, a body to copy (`$fl_`/`$ev_` specialisation); without one, a use that needs the specialisation stays refused, never checked against the generic form. | move family tables into declaration rows; Transparent bodies | L, about 2500 lines |
| 4. Sealed facts | `sealed` table; `prim` plans from `DPrim` with receipt admission; laws, safety and divergence facts; simp lemmas and rewrites; proof records. | write `SealedFact` rows | M-L, about 1500 lines |
| 5. Meta and reflection | All `MetaDecl` rows; `meta_state` and `source_decls_snap` from imported declarations; reflection over the base and all dependencies (exported declarations, every instance, fully qualified instance identities); `world_ifaces` folded into imported modules. | carry meta declaration rows (Stage 3 has no meta engine; it validates and passes them through) | M-L, about 1500 lines |
| 6. Compile-time evaluation | Stage- and macro-modified rows, `MacroInfo` spans, expansion provenance; lazy `top_equations` decoding for `compile_ordinary_on_demand`, `ensure_instance`, `compile_unit`. | stage rows in `declaration-document` | L, about 1500 lines |
| 7. Vendored packages | `--package-object` and installed dependencies check through the importer by default; their modules are not parsed; `world_ifaces` path deleted. | none | M, about 800 lines |
| 8. The base | Base artifact (BaseAsLibrary lane) checked through the importer; fixities from the artifact; WIT adapters as a generated module; delete `base_cache.rs`, `BaseCheckpoint`, `base_split_refusal`, `#[derive(Snap)]` on `Checker` and the `snap` machinery it alone needs; migrate the ten tests that mutate a private `CINCH_BASE` copy to build a base artifact from that copy; go-to-definition into a dependency from the recorded spans plus the shipped source (decision 9). | Stage 3 reads the seed-built base artifact unchanged | L, about 2500 lines, mostly deletions |

### 6.1 Slice 1 as built

What landed, and where it settles questions the sections above left open.

- **Table and decoder.** `native_module` schema 2 adds header rows (`DModule` with its module-level import count, `DImport`, `DExport`, `DFixity`, `DSig`, `DData`, `DRecord`, `DCodata`, `DTypeAlias`, `DOpaque`, `DEffect`, `DAttributed`) and `unsupported_headers` beside `unsupported`. Types use one lossless structural codec (`seed/src/native_wire/types.rs`). `native_wire::decode_module` rebuilds a header module with names pre-bound to their identities and spans restored in recording order; it refuses a module with any unsupported header.
- **Provenance.** `Iface.provenance` is `{schema: 1, file, rows: [[source index, [[line, col] ...]] ...]}`, parallel to the sorted declaration rows, outside `iface_hash` and inside `artifact_projection_hash`. `file` is always package-relative (`<package>/<manifest path>`, the base as `cinch/stdlib/...`), so no artifact carries a machine-local path.
- **Driver.** `--dependency-checking source|interface` (`DriverOptions.dependency_checking`). In interface mode the linked packages are admitted before the project loads, and a provided module's file is never opened: its place in the module graph comes from its manifest path and the imports its interface records, its fixities and source hash from its interface. `interface_checking_never_reads_the_dependency_s_source` deletes the dependency's source after building its package.
- **Admission** refuses, naming the package and the declaration: a package built by another compiler; one whose `checking_profile` (target and build profiles, recorded in the package-execution ABI) differs from the build's; a module with an unsupported header; a value whose contract has no `resolved` scheme; and, after header replay, an import edge whose recorded contract hash differs from the hash this build computes for that dependency. The values without `resolved` in the base today (141, counting the prelude's re-exports) are all later-slice kinds: proofs whose types are propositions (`and-assoc`, `list/append-cons`, slice 4), refinement-typed signatures and numeric preconditions (`int-div`, `bytes/get`, slices 3 and 4), named evidence contexts (`prod-fold`, slice 2) and value-indexed quantifiers (`vec-stream`, slice 3). They are refused rather than made total here.
- **Validation.** Each imported module's replayed interface is compared with the package's: every exported value's scheme and `resolved`, every type's identity, parameters and constructor schemes, and the layouts. A difference is a hard error.
- **Passthrough.** An imported module publishes its package's document, except `meta_schemas` and `meta_facts`: those are facts of the compilation that computes them (a package's own build attaches its root's world dataflow tables), and the consumer computes them over its own world exactly as the source path does.
- **Bodies in the program.** The comparison is split by lowering scope.
  - At `local` and `module` scope a linked package's exports are opaque. Checked from source, the package's checked bodies leave the program once every check has run, before any optimisation; a polymorphic call is bound to a copy the package's object defines or to an instantiation object made from the package's template, the same one from either side (section 4.9). The emitted IR, the published interfaces, the whole build manifest and behaviour are byte-identical between the two ways of checking, and the differential runner compares every linked case at `module` scope (`assert_same_at_module_scope`).
  - At `whole` scope, the default when linking package objects, cross-package optimisation is allowed. Checked from source, the package's bodies stay in the program and the simplifier, inliner and specializer read them: `bump (area (Square 2))` folds to a constant and a record's field reads fold through its constructor, and cross-package lambda-set devirtualization and non-escape summaries (`pkg::tests::package_objects_share_lss_summaries`, `package_objects_share_non_escape_for_frame_alloc`) depend on them. Checked from the interface, the program holds none of the package's bodies: it calls the package's object and the instantiation objects made from its templates. There the differential compares behaviour (exit status, stdout, stderr, run status), the published interfaces and the build manifest without its optimiser reports (`simplifier`, `specialization`, `stack`, `trust`, `inlining`), not the IR. Slice 6, which carries every body as a template, must restore byte-identical IR at `whole` scope.
  - Until this split, `emit-ir` dropped `--package-object` (the flag was parsed as a program argument), so the runner's IR comparisons compared two whole-program source builds. `emit-ir` now links package objects as `build` does, refuses what `build` refuses, and is part of every comparison.
- **Two hashes.** `iface_hash` covers the table's contract part; `Iface::body_hash` covers its implementation part (the `DFun` rows, `bindings`, `unsupported` and the table's `source_hash`). Transparent bodies stay in the contract through `total_body` and the family tables; the body-derived `call_summary` stays in the contract too, because world analyses in a consumer read it. The scope is `--lowering-scope local|module|whole`; unset, linking package objects makes a build `whole` and anything else `module`. A narrower scope with package objects keeps their exports opaque (above). Import edges stay contract hashes in every scope, so a package's contracts do not depend on how a consumer lowers. What a consumer keys on is its build manifest: `lowering_scope`, and per module the contract hash, plus under `whole` the body hash. One test per scope pins it.
- **Every reader of the contract hash, audited** for whether it caches anything derived from bodies now that bodies left `iface_hash`:
  - Keyed on sources, so a body edit already moves the key: the package store (`store::key_with_source_hashes`), the base cache (`base_cache::Store::key`, over the base sources and `base_check_config`), the base artifact (`base_artifact::key`, over `BASE_DIGEST`), the query cache's token hash, and the cinch-bootstrap frontend key (its own module source plus each dependency's whole delta document).
  - Consistency checks between files written together, not caches: `verify_chain`, package execution `interface_refs` (the object's content hash is checked beside them), the package reader's manifest identity check, the editor's `chain_ok`. These compare contracts and stay on `iface_hash`.
  - Hot patching (`hotpatch_cli`) compares contracts on purpose: a body-only change is exactly what it may patch.
  - The store's `artifact_projection_hash` includes `body_hash`. Interface optimisations use `Iface::implementation_key` (contract and body hash). The query cache keys the dependency-checking mode, lowering scope and linked package bytes (`a_body_only_dependency_edit_invalidates_a_cached_whole_program_build`).
  - An incremental signature query reads the contract. A runtime-only edit rechecks its own declaration. When another module evaluated a body or specialized it at a closed type, editing the provider triggers a full check. A rule reading body-derived facts can observe every module, so every provider participates. A partial check keeps previous reads until a full check can replace them.
  - The seed has no cache of compile-time native execution of a dependency's bodies yet; slice 6, which adds one, keys it on the evaluated definition's body hash.
  - `tools/cinch-bootstrap`'s `interface_hash` applies the same projection (provenance and the native table's implementation part removed), so it agrees with the seed on seed-written documents and is unchanged for documents without those parts.
- **Base artifact.** Linking package objects already makes a build ineligible for the base artifact (`base_artifact_eligible`), so interface checking and `CINCH_BASE_ARTIFACT` do not meet in one build yet; checking the base itself from its artifact's interfaces is slice 8.

### 6.2 Slice 2 as built

- **Rows.** `DSignature [def, params, methods, defaults, laws]` and `DInstanceHead [named, name?, params, binders, context, target, method signatures]` are header rows; the existing `DClass`/`DInstance` rows stay as body rows for native execution. `DData`, `DRecord` and `DCodata` gain their deriving classes, so the consumer's deriver regenerates the derived instance headers from the type as the source path does. Derivers are base meta rules loaded on demand (`meta/derive/<class>`, and `meta/attr/<name>` for an attribute the base declares); an imported module loads the ones its decoded deriving clauses and attributes name, as the source scan does for a source module (`driver::implicit_rule_imports`), so their rules run for it. Associated class members (`type_members`), deriving strategies and representation instances (`repr_*`) are refused, so such a module is not importable yet.
- **Defaults** travel as terms (`native_wire/terms.rs`): every global reference is an identity, a name in scope is spelled by name, and every span the syntax holds is recorded, so a consumer instance that takes a default checks it, and reports against it, exactly as from source. The source path already restricts a default to the portable subset (`portable_default_body`), and the codec covers more than that subset. A method's identity is `module.Class.method`; it binds to the method value.
- **Spellings.** A header may keep a reference the checker reads by its spelling rather than by scope: a builtin type whose identity is its name (`Symbol`), an intrinsic type or former (`Type`, `Region`, `Ref`, `->`, the list in `check::intrinsic_type_spelling`) and an effect label no declared effect answers, which the checker treats as a symbolic label (`IO`, `MVar`). A builtin whose identity is not its spelling (`b.Vec`) is refused. Body rows are unchanged. With these, every class, instance and data header of the base encodes; what remains unsupported is prims, foreign blocks and props (slices 3, 4 and 6).
- **Checking.** An imported module takes its place in `check_module_bodies` but does header work only (`admit_imported_module`): each class default's portable body, which its class's contract names, and each instance's method schemes, units and `InstanceDef`, without checking method bodies or owing law obligations. The package's checks covered those.
- **Dictionaries.** The package-execution ABI's `dictionaries` rows gain each method's `arities` and the dictionary's value `values`. The consumer reads them into `Program.imported_dictionaries`, and code generation lays out an imported instance's dictionary from its row; a row that names other method units than the instance header is an error.
- **Polymorphic functions.** A consumer with no body binds each reference at a concrete vector to the copy the package's object defines for its own use, or demands an instantiation object for it (section 4.9, which also records why eager precompiled copies were dropped). Checked from source at `whole` scope the consumer copies and may inline the function itself, so the emitted IR differs; what the program checks and does is the same (`a_class_polymorphic_dependency_function_runs_identically_from_its_interface`, `a_three_parameter_function_runs_at_wide_and_word_classes_from_its_interface`, `a_class_vector_no_object_defines_is_instantiated_by_emit_ir_and_build_alike`). At `module` scope both ways of checking drop the package's bodies and demand the same instantiation objects, so the program's IR is identical.
- **Resolved schemes.** A builtin class constraint over one type (`Nonempty b`, `Copy a`, `Share a`, `Kernel a`, `Boxed a`) is resolved by its bare name, so named `Nonempty` evidence (`data/producer.prod-fold-go`) is no longer refused; the base's values without `resolved` fall from 141 to 137, all later-slice kinds.
- **Validation** adds every exported class (parameters, method slots, schemes, resolved schemes and defaults, laws), every exported instance (class, head, context, method units, whether resolution may select it, method contracts) and every type's record field names in order. Field types and order are in the constructor schemes, which were already compared.
- **A program's copies of linked units are its own.** A program that specialises a unit some linked object defines, by type (`total@W` from a body it holds) or by value (`data/list.map@TT.sp0`, `text/util.Eq_Colour.==.sp84`), defines the copy itself with internal linkage, whether the object is the base artifact or a package (`driver::linked_private_units`, which replaced the base-only split). Code generation emits a private copy's tail worker (`name#tail`) with it: before, a private copy in a lending tail group kept its owned wrapper but lost its worker, so the program called `data/list.map@OO.sp121#tail`, which nothing defined, once the base artifact defined `map@OO`.

---

### 6.3 Slice 3: type family contracts and numeric bodies

`DTypeFamily` keeps the ordered equations inside the family row. Sorting them as separate declarations would lose which overlapping closed equation wins. `DTypeInstance` names the open family by identity. Patterns and right-hand sides use the header type syntax. Both rows enter the contract hash, while their locations stay in provenance. A consumer may extend an open family with a disjoint instance. Overlap and closed-family checks are the same as for source.

`exports.family_layout` (schema 2) lists the units needing closed-type copies in `units`, and the family-dependent subset in `dependent`. A missing list is not an empty list. `exports.typed_templates` carries the corresponding checked bodies, with local binders numbered within each template. This table enters the body hash, not the contract hash. Missing or unsupported bodies refuse import by name. A consumer specializes the checked code at the actual types of each use, without resolving the package's names or selecting its dictionaries again.

The consumer owns each copy, including its call summary. Replaying constructor headers supplies the layout slots for family fields. A dictionary that needs a local closure for a foreign polymorphic method uses a forwarding unit. Its call selects a linked copy or demands an instantiation object, rather than importing the method as an inlining candidate.

The consumer builds its own numeric `total_body` graphs against the checked closures of imported values and instance methods. Each definition in a closure must agree with its defining module. For example, a package that calls the base's integer addition cannot replace the definition of addition. The consumer keeps the checked graph, not a second runtime implementation.

`DOpenData` and `DExtend` carry constructors and extensions. A world type's nominal contract lists the defining module's constructors, not the consumer's extensions. The final link assigns world tags. Replayed variants must agree with the package on every field except the world tag. Local and package extension restrictions apply on both paths.

`DWorld` carries the ordered clauses of an ordinary top-level definition that constructs or matches a world variant. The producer selects the definition from its own checked units, including hoisted lambdas, rather than from its public signature. The consumer checks the clauses in the defining scope after collecting extensions. The package still supplies the callable entry. Unsupported clauses prevent interface import by name, not source compilation.

A world-sensitive instance method names its dictionary slot. It carries the ordered method equations or, for an inherited default, refers to the default in the class signature. The latter resolves in the class's module, not the instance's. A generator can be the first caller of either method, so the templates must be available before staging starts. The importer refuses duplicate slots, unknown methods and templates left unmatched after instance checking.

`DTransparent` carries an equation and its ordinal within the definition. Moving the definition does not affect its hash, but reordering overlapping clauses does. Proofs can unfold imported specifications using the checked definition-site names. A retained logical unit is erased after proof checking and supplies neither runtime templates nor runtime call summaries.

A specification also commits its package to the ordinary helpers it calls, transitively. Each helper's defining module includes a `DTransparent` digest of its ordered `DFun` clauses. The reader rejects duplicate commitments, missing bodies and digest mismatches. Proof checking loads the committed clauses on demand and checks them in their original scope. A consumer cannot make another package's unmarked body transparent. Naming a call result for proof checking changes neither the provider's total graph nor its runtime call and flow summaries.

### 6.4 Slice 4: proof admission

The `sealed` table (schema 1) records the defining checker's acceptance of an identity-qualified statement, or its assumed status. Receipt hashes protect consistency, not authenticity. Law sampling remains a report, never a kernel proof. An axiom may be cited explicitly, but the citing proof inherits its assumption. A forward citation that would have registered a checked rule before its assumption became known is refused. A package with unfinished proofs cannot supply trusted proofs. The same registration step installs a checked simp lemma from source or from a validated interface.

A packaged primitive must supply evidence for the obligation the consumer reconstructs. A matching receipt is insufficient. The importer replays LRAT with the local checker and refuses solver attestations and unsupported certificates. A named specification binds the receipt to its equations in the defining scope, not to source locations or resolution caches. A conditional instance method retains its guard: the importer reconstructs the supported natural-number clauses at the dictionary slot and compares the resulting contract.

The verifier lowers the same resolved equation the receipt names, including across package modules. Inline specifications include the lambda binders in their hash. A consumer hashes the admitted syntax directly: a decoded reference has a binding, but not necessarily the alias the author used. A verified or law-justified target fragment enters the implementation hash. Replacing it with an equivalent implementation does not change the contract. An assumed primitive, including one downgraded by verification policy, retains its body digest in the contract.

A primitive can cite a signature law as a declared assumption. Its identity includes the module, signature and member. Neither a successful sample check nor that citation makes the law a checked lemma. Direct proof terms and `rw` and `simp` tactics enforce the same distinction.

A primitive can instead cite a checked proof of its equation over its own arguments. A citation needs the proof's identity and sealed statement. An axiom, a reflexive equation or a proof with extra premises does not suffice. This proof covers the selected target body only. Use independent verification for multiple target implementations and runtime dispatch.

The checker loads sealed safety assertions before reading consumer headers. An uncancellable function stays opaque through wrappers and renamed imports, even in an index on a proof signature. A re-export follows the original definition and cannot add assertions to it. A cancellation point does not override an uncancellable path through a callee.

A primitive receipt binds the primitive declaration as well as its specification. An unverified implementation or a law assumption produces an unsealed record, not a checked proof.

### 6.5 Reflection and executable rules

The prelude facade contributes reflection rows under `cinch/stdlib`. Import visibility and representation visibility still apply. Concrete instances keep their identities. In a package with extensions, each constructor belongs to the module that introduced it. A diagnostic may point at that module without granting a consumer permission to generate declarations there.

The same admitted modules supply declarations, instance coherence, constructor layouts and world facts. An archive lent only for linking or optimization can supply additional metadata, but cannot replace an admitted module. World rules and their variable names have a deterministic order in the package.

The importer can run dependency rules over packaged declarations and facts. Declaration order is part of the contract even when the wire tables are sorted. For a snapshot, the package carries the typed cells inserted by the producer, not its file or the contents of a shared table. The consumer checks the table owner, cell types and declaring module before replay. An empty snapshot is valid; a missing one is an error. The importer never reads a replacement file or environment override.

A deriving clause activates the package's scoped rule without a separate `use meta`. The rule can quote an instance of its signature for the consumer's type. Its constraint splice reads the type's parameters, so deriving for `Box a` can require an instance for `a` without imposing that requirement on phantom parameters. The generated instance belongs to the consumer.

A quote introduces its own names. Each splice returns to the surrounding expression, including its meta operators. A private function referenced by the generated code keeps its defining identity and checked numeric closure without becoming a public name. If the generated declaration fails to check, the diagnostic reports the template location in the original package and its expansion site. Reading the package does not require the producer's source files.

### 6.6 Selecting an installed base

Set `CINCH_BASE` to the installation directory or its `base.o`. The directory also needs `build/package.cpk`. The seed checks the object digest, compiler, profile and module inventory, reads the manifest and fixities from the package, and orders replay by dependency edges. It still compares each required interface hash with the admitted dependency. It does not load a source prelude or a checker snapshot.

The installation supplies the link object and specialization templates. Constructor descriptors remain available to lay out constants without emitting a second callable definition. Cache identity includes the package bytes. A damaged installation is an error even if the executable is up to date. To produce a new installation with `cinch base-artifact`, select a source package instead.

The installation covers the facade closure, not the separate derivers or attribute plugins. Those still need `CINCH_STDLIB`. The source path remains the default; replacing its checkpoint also requires WIT, shared, per-module and proof-attached output support.

## 7. Risks

Ordered by how hard byte identity will be.

1. **Global counters.** Before slice 0, user symbol names depended on dependency checking (`{hint}.lam{n}` with a checker-wide counter). Slice 0 scopes every generated-name counter to its definition or module. Other first-seen numbering remains and is watched by the differential runner: `value_layout_intern` ids, memo region names `r#{n}`, `<checked-stage-call:{n}>` placeholders and `?m{n}` meta display.
2. **Program headers that change dependency bodies.** Resolved: dependencies are closed (section 4.8). Programs that relied on the combined check (an instance of a base class at a base type changing how a base body resolves, a proof reaching a base definition) get the split path's results, except for open-type code, which is finalized against the program.
3. **Instance order and the declaration-evidence fixpoint.** Resolution and ambiguity messages follow `instance_list` order; headers that need global evidence iterate provisional checkers to a fixpoint (`check_decls.rs:35631-35672`). Importing in the package's SCC order with recorded ordinals must reproduce the order exactly.
4. **Spans.** Unnamed instance identities, `meta/source-decls` spans and every diagnostic inside a dependency need exact `(line, col)`. Expansion spans index a thread-local arena by position (`lexer.rs:160-170`), so a dependency with macro expansions shifts the consumer's expansion indices; provenance must record expansions and the importer must replay them in order.
5. **Per-profile artifacts.** Conditional declarations, `prim` body selection, word size, `jpl`, `deny_todo`, `allow_eval` and staging mode are fixed when a package is checked (`check_decls.rs:35036-35060`, `35150-35155`). One artifact per profile; a mismatch refuses.
6. **Open-type templates.** Finalizing library code against the program's extensions is the one place a dependency body is checked in a consumer build; its diagnostics point into the dependency and must render exactly as the source path's.
7. **Schema skew with Stage 3.** The seed writes and reads 12; Stage 3 writes 10 until its parity work lands, so neither reads the other's packages in the meantime.
8. **Compiler identity.** `.cpk` passthrough is identical only when the producer and the consumer are the same compiler build; admission refuses otherwise.

---

## 8. Decisions

Recorded on approval. "User" marks the user's own answers; the rest are the integration owner's.

1. **Header replay.** The importer rebuilds headers from the declaration table with the checker's own header code and cross-checks them against the contract rows' schemes. A mismatch is a hard error, never a fallback (section 4.3).
2. **Closed dependencies (user).** Dependencies, the base included, are checked once and are final, except library code over open types the program can extend, which carries a template finalized at program compile time (section 4.8).
3. **Two hashes.** A contract hash (signatures, sealed facts, Transparent bodies, layouts) drives early cutoff; non-Transparent bodies have a separate body hash that only cross-module lowering consumers depend on (section 3.3). One test per scope.
4. **Reflection and instances (user).** Instances are global and all appear in reflection, identified by module and name; for every other declaration, reflection over the base and the dependencies covers exported declarations only, per `relational-metaprogramming-proposal.md` section 3.3 (section 4.5).
5. **Diagnostic file paths.** `<package>/<package-relative path>` for dependency modules in both paths (section 4.7).
6. **Stage 3 parity.** Stage 3's side of schema 12 is on the integration owner's parity list; the library-provider pin does not move in this lane. Schema 12 carries `item_sealed_fact` and Transparent bodies so Stage 3 only has to produce and consume them.
7. **WIT adapters.** A generated module (section 4.6).
8. **No fallback.** The importer is opt-in and refusing until slice 7; after slice 8 there is no source path for dependencies.
9. **Go-to-definition.** Recorded spans plus the shipped source.
