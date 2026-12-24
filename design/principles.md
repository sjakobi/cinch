# Design principles

These principles guide the design of Cinch. Consult them when you decide how a
new feature should behave. The language is young, and the principles may change
as it does.

## Parameters are named by the signature

Outside the clauses of a function, a parameter is known by the name that the
signature gives it. [Preconditions][pre], attributes and documentation refer to
parameters in this way. A name bound by a clause is in scope in that clause
only, so a parameter that the signature leaves unnamed cannot be referred to
outside the clauses.

For example, the [measure][dec] in

```cinch
#[decreases(hi - lo)]
span: (lo: Nat) -> (hi: Nat) -> Nat
span a b = if a < b then 1 + span (a + 1) b else 0
```

refers to the parameters as `lo` and `hi`, although the clause calls them `a`
and `b`. The measure `b - a` would be an error.

The users of a function read its signature, and the users of a library may never
see the clauses at all. A precondition stated in the names of a clause would
mean nothing to the caller who has to satisfy it. Nor does such a name always
identify a parameter: `n` may be the first parameter in one clause and the
second in the next.

Some features do not follow this principle yet. The attributes
`#[recursion("bounded(x)")]` and `#[stack("bounded(x)")]` accept an `x` that is
bound only in a clause, and `cinch doc` accepts an `@param` whose name is not in
the signature.

The principle was first discussed in
[#363](https://github.com/iand675/cinch/issues/363).

[pre]: ../reference/06-refinements.md#proof-obligations-at-call-sites
[dec]: ../reference/09-effects-and-capabilities.md#default-totality-and-diverges
