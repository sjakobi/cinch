# Standard library (`cinch/stdlib`)

Standard library API reference extracted from checked compiler interfaces across **554 modules** and **21,803 indexed declarations**. Published under [`/packages/stdlib/`](/packages/stdlib/) alongside the [package catalogue](/packages/).

<form class="doc-hoogle-box" action="/packages/search/" method="get" role="search">
<label for="lib-index-search">Search by symbol name or type signature</label>
<div class="doc-hoogle-row">
<input id="lib-index-search" name="q" type="search" placeholder="e.g. (a -> b) -> List a -> List b, Result e a -> Option a, or +data/map" autocomplete="off" />
<button type="submit">Search API</button>
</div>
<div class="doc-hoogle-chips">
<a href="/packages/search/?q=%28a+-%3E+b%29+-%3E+List+a+-%3E+List+b">(a -&gt; b) -&gt; List a -&gt; List b</a>
<a href="/packages/search/?q=Result+e+a+-%3E+Option+a">Result e a -&gt; Option a</a>
<a href="/packages/search/?q=Ord+a+%3D%3E+List+a+-%3E+List+a">Ord a =&gt; List a -&gt; List a</a>
<a href="/packages/search/?q=Bytes+-%3E+Result">Bytes -&gt; Result</a>
<a href="/packages/search/?q=is%3Aclass">is:class</a>
</div>
</form>

# Using `cinch/stdlib`

- Every module in `cinch/stdlib` resolves directly through the toolchain package manifest (`import data/rational`, `import text/json`, `import crypto/aes`) and checks against its `.cpk` interface closure.
- `prelude` is implicitly in scope unless a package sets `prelude = "none"` or names a custom prelude in `package.toml`. Compiler-installed special forms live in [compiler vocabulary](../reference/20-compiler-vocabulary.md).
- Inspect the resolved target surface with `cinch pkg info cinch/stdlib`, or link precompiled package objects via `cinch emit-object` and `--package-object` (see [packages, manifests, and the registry](../reference/29-package-management.md)).

# Module directory

## prelude

| Module | Exports | Purpose |
| --- | --- | --- |
| [prelude](prelude.md) | 1315 | The implicit, curated base surface available in every program. This facade re-exports selected defining modules; it is not the whole library. |

## algebra

| Module | Exports | Purpose |
| --- | --- | --- |
| [algebra/arithmetic](algebra/arithmetic.md) | 8 | Arithmetic operation signatures and their fixities, including NonZero divisors and InRange refinements. |
| [algebra/bits](algebra/bits.md) | 20 | Bit operations, shifts, and the corresponding operator/fixity vocabulary. |
| [algebra/commutative](algebra/commutative.md) | 2 | Commutativity and idempotence law witnesses on semigroups. |
| [algebra/group](algebra/group.md) | 1 | Group-style inverse/subtraction vocabulary over admitted carrier instances. |
| [algebra/monoid](algebra/monoid.md) | 10 | Identity plus combination vocabulary, default folding, and unit laws with explicit checking status. |
| [algebra/semigroup](algebra/semigroup.md) | 4 | Associative combination vocabulary and its law. Reported finite checks are distinct from universal proofs. |
| [algebra/semilattice](algebra/semilattice.md) | 2 | Bounded semilattices as law-refinement witnesses over `algebra/semigroup` (`<>`) and `algebra/monoid` (`mempty`). |
| [algebra/semiring](algebra/semiring.md) | 4 | Zero/one and additive/multiplicative structure, with its law vocabulary. |

## category

| Module | Exports | Purpose |
| --- | --- | --- |
| [category/alternative](category/alternative.md) | 2 | Empty and choice operations for admitted higher-kinded containers. |
| [category/applicative](category/applicative.md) | 8 | Container application and value lifting for independent structure-preserving composition. |
| [category/filterable](category/filterable.md) | 6 | Category.Filterable: effect-polymorphic filtering and applicative withering over containers. |
| [category/foldable](category/foldable.md) | 29 | Generic folds, conversion to lists, size/emptiness, and related operations over container instances. |
| [category/functor](category/functor.md) | 2 | Higher-kinded mapping vocabulary, distinct from the lexical do-sequencing provider mechanism. |
| [category/monad](category/monad.md) | 4 | Container-dependent composition through the admitted higher-kinded class vocabulary. |
| [category/traversable](category/traversable.md) | 3 | Generic effect/container-aware traversal and sequencing while retaining the input shape. |

## relation

| Module | Exports | Purpose |
| --- | --- | --- |
| [relation/eq](relation/eq.md) | 2 | Equality/inequality class vocabulary. Instances live with their types. |
| [relation/ord](relation/ord.md) | 6 | Ordering vocabulary and comparison helpers. State all required dictionaries explicitly; superclass entailment is not implicit. |

## function

| Module | Exports | Purpose |
| --- | --- | --- |
| [function/combinators](function/combinators.md) | 15 | Small reusable function operations such as identity, composition, argument manipulation, and application. |

## consensus

| Module | Exports | Purpose |
| --- | --- | --- |
| [consensus/vsr/protocol](consensus/vsr/protocol.md) | 49 | Zero-allocation (`#[no-alloc]`) fixed-size binary wire framing, quorum arithmetic, and LRAT-verified Castagnoli CRC32C message validation for Viewstamped Replication Revisited (Liskov & Cowling 2012) (`consensus/vsr/protocol`). |
| [consensus/vsr/replica](consensus/vsr/replica.md) | 45 | Zero-allocation (`#[no-alloc]` hot-path) Deterministic Viewstamped Replication Revisited (Liskov & Cowling 2012) Replica State Machine (`consensus/vsr/replica`). |
| [consensus/vsr/spec](consensus/vsr/spec.md) | 23 | Formal Model M12 (`VsrMachine`) and abstract reference specification (`AbstractReplicatedLog`) for Viewstamped Replication Revisited (Liskov & Cowling 2012) (`consensus/vsr/spec`). |

## crypto

| Module | Exports | Purpose |
| --- | --- | --- |
| [crypto/aes](crypto/aes.md) | 13 | AES-128/192/256 with AES-NI or ARMv8 instructions after detection and a constant-time, table-free SIMD fallback. |
| [crypto/chacha20-poly1305](crypto/chacha20-poly1305.md) | 15 | ChaCha20 and XChaCha20 streams, Poly1305 and the ChaCha20-Poly1305 and XChaCha20-Poly1305 AEADs with vector row kernels. |
| [crypto/cipher](crypto/cipher.md) | 35 | CTR, OFB, CFB, CBC and GCM over any 128-bit block cipher, with constant-time or carry-less-instruction GHASH and constant-time tag checks. |
| [crypto/constant-time](crypto/constant-time.md) | 15 | Branch-free scalar comparison and selection, full-input byte equality, conditional copying and in-place XOR with public bounds and atomic length errors. |
| [crypto/des](crypto/des.md) | 13 | DES and Triple DES block ciphers with ECB, CBC and CTR for legacy interoperation, from a generated straight-line round kernel. |
| [crypto/ecdsa](crypto/ecdsa.md) | 16 | Deterministic (RFC 6979) and hedged P-256 ECDSA signatures in raw and DER form with strict verification. |
| [crypto/ed25519](crypto/ed25519.md) | 15 | Deterministic Ed25519 signatures with constant-time signing and strict verification. |
| [crypto/field25519](crypto/field25519.md) | 24 | Constant-time arithmetic modulo 2^255 - 19 with 128-bit column products, shared by X25519 and Ed25519. |
| [crypto/hmac](crypto/hmac.md) | 14 | Prepared HMAC-SHA-256/SHA-512 keys, persistent messages and full-tag verification. |
| [crypto/hpke](crypto/hpke.md) | 32 | Hybrid public key encryption (RFC 9180) over DHKEM X25519 and P-256, HKDF and AES-GCM or ChaCha20-Poly1305, in all four modes. |
| [crypto/kdf](crypto/kdf.md) | 8 | HKDF and PBKDF2 key derivation with checked lengths, binary inputs and HMAC-SHA-256. |
| [crypto/ml-dsa](crypto/ml-dsa.md) | 20 | FIPS 204 ML-DSA-44, ML-DSA-65, and ML-DSA-87 post-quantum digital signatures: deterministic and hedged signing, verification, and key/signature codecs. |
| [crypto/ml-kem](crypto/ml-kem.md) | 18 | ML-KEM-768 and ML-KEM-1024 key encapsulation (FIPS 203) with branch-free SIMD lane kernels. |
| [crypto/modinv](crypto/modinv.md) | 4 | Constant-time inversion modulo an odd number of at most 256 bits. |
| [crypto/p256](crypto/p256.md) | 30 | Constant-time NIST P-256 keys, SEC 1 point encodings, ECDH and scalar/point arithmetic over generated Montgomery kernels. |
| [crypto/p384](crypto/p384.md) | 31 | Constant-time field, scalar and point arithmetic, keys and ECDH. |
| [crypto/pkix](crypto/pkix.md) | 106 | PKIX distinguished names, OIDs, RFC 4514 formatting, algorithm identifiers, X.509 extensions, times and certificate revocation lists (CRLs). |
| [crypto/rc4](crypto/rc4.md) | 5 | The RC4 stream cipher as a persistent keystream state, for legacy data only. |
| [crypto/rsa](crypto/rsa.md) | 44 | RSA PKCS#1 v1.5 and PSS signing/verification, OAEP and PKCS#1 v1.5 encryption/decryption, PKCS#1 DER key codecs and seeded key generation. |
| [crypto/sasl](crypto/sasl.md) | 51 | General-purpose SASL authentication framework (RFC 4422) re-exporting PLAIN (RFC 4616), EXTERNAL (RFC 4422), ANONYMOUS (RFC 4505), CRAM-MD5 (RFC 2195), SCRAM-SHA-256/512 & `-PLUS` channel binding (RFC 5802 / RFC 7677 / RFC 9266), and OAUTHBEARER (RFC 7628), plus mechanism negotiation. |
| [crypto/sasl/oauth-bearer](crypto/sasl/oauth-bearer.md) | 7 | RFC 7628 SASL/OAUTHBEARER client encoder and server parser. |
| [crypto/sasl/plain](crypto/sasl/plain.md) | 15 | SASL PLAIN (RFC 4616), EXTERNAL (RFC 4422), ANONYMOUS (RFC 4505), and CRAM-MD5 (RFC 2195) client & server authentication primitives. |
| [crypto/sasl/scram](crypto/sasl/scram.md) | 26 | Complete RFC 5802 / RFC 7677 / RFC 9266 SASL SCRAM-SHA-256, SCRAM-SHA-512, and `-PLUS` channel-binding (`tls-exporter` / `tls-unique`) client & server state machines in pure Cinch. |
| [crypto/sig-v4](crypto/sig-v4.md) | 12 | AWS Signature Version 4 (SigV4) request signing and presigned URL query generation in pure Cinch (`AWS4-HMAC-SHA256`). |
| [crypto/tls](crypto/tls.md) | 139 | Pure sans-I/O RFC 8446 TLS 1.3 client and server handshake state machine, key schedule, record AEAD framing, ALPN/SNI and X.509 verification. |
| [crypto/tls/kernel](crypto/tls/kernel.md) | 52 | Single-source-of-truth executable TLS 1.3 (RFC 8446) protocol state-transition kernel shared by: 1. |
| [crypto/x25519](crypto/x25519.md) | 11 | Constant-time X25519 Diffie-Hellman key agreement with low-order peer rejection. |
| [crypto/x509](crypto/x509.md) | 138 | X.509 v3 certificate parsing, creation and chain verification, RFC 6125 hostname and IP SAN checks, CSRs, and PKIX/PKCS#8/SEC1/PKCS#1 key codecs. |

## data

| Module | Exports | Purpose |
| --- | --- | --- |
| [data/ad](data/ad.md) | 29 | Forward-mode (JVP) and reverse-mode (VJP) automatic differentiation, matching Futhark's `jvp`, `jvp2`, `vjp`, and `vjp2` semantics, plus differentiable transcendental math and parallel array adjoint helpers. |
| [data/array](data/array.md) | 18 | Immutable contiguous arrays with optional failed reads, updates, slices, and ranges, plus list conversions. |
| [data/array-list](data/array-list.md) | 44 | Pure copy-on-write contiguous dynamic array with O(1) seamless slices and zero-copy scoped mutation (`arraylist-with-mut`). |
| [data/array/compute](data/array/compute.md) | 94 | Shape-indexed views, explicit numerical reduction contracts, data-parallel array primitives, and library algorithms (dot product, radix sort, CSR SpMV, batched 2D stencil + histogram). |
| [data/array/edit](data/array/edit.md) | 9 | Checked immutable array range edits, predicate deletion, adjacent compaction, reversal and concatenation. |
| [data/array/nd](data/array/nd.md) | 125 | Rank-polymorphic N-dimensional shape-indexed arrays powered by Cinch type families and data families. |
| [data/array/packed](data/array/packed.md) | 13 | Packed scalar constructors for Array. The element format travels with the buffer, so generic reads and updates keep it. |
| [data/array/search](data/array/search.md) | 22 | Immutable array comparison, indexed lookups, binary search and sortedness with explicit callback policies. |
| [data/ascii](data/ascii.md) | 2 | ASCII-refined values and checked construction at text boundaries. |
| [data/big-decimal](data/big-decimal.md) | 19 | Decimal arithmetic with explicit precision/scale and rounding/error behaviour in the exported API. |
| [data/bool](data/bool.md) | 30 | Boolean operations and their comparison instances. |
| [data/bytes](data/bytes.md) | 32 | Mutable byte buffers with length, construction, copy, and bounds/range-aware access operations. |
| [data/bytes-builder](data/bytes-builder.md) | 61 | `%1`-linear growable two-ended byte buffer (`BytesBuilder`), streaming buffered sink (`Sink`), and composable linear-CPS builder (`Doc`). |
| [data/bytes/build](data/bytes/build.md) | 4 | Fresh byte cloning, doubling repetition, concatenation and separator-aware joining. |
| [data/bytes/fields](data/bytes/fields.md) | 21 | Nonempty raw-byte field views with Unicode whitespace, ordered scalar predicates, persistent producers and replayable effect-preserving iteration. |
| [data/bytes/search](data/bytes/search.md) | 9 | Exact first, last, containment and count queries over raw bytes with bounded SWAR traversals. |
| [data/bytes/split](data/bytes/split.md) | 27 | Retained byte splitting, persistent producer traversals, shared pull cursors and line iteration. |
| [data/bytes/utf8](data/bytes/utf8.md) | 30 | Raw UTF-8 validation, forward and reverse decoding, scalar counting, fresh repair and atomic encoding. |
| [data/bytes/view](data/bytes/view.md) | 53 | Owner-retaining checked byte views, relative UTF-8 observations, stable compiled substring patterns and bounded search, cut and comparison operations. |
| [data/bytes/word](data/bytes/word.md) | 6 | Bounds-proved unaligned little-endian machine-word reads and writes for SIMD and SWAR processing. |
| [data/chacha8](data/chacha8.md) | 9 | The ChaCha8 pseudorandom generator: four interleaved eight-round blocks per vector kernel call, byte reads and state encoding. |
| [data/char](data/char.md) | 21 | Unicode scalar values and checked character/code conversions, with range information for safe use. |
| [data/columnar](data/columnar.md) | 8 | Columnar leaves over typed arrays, zipped into nested pairs that share their buffers. A length mismatch is None. |
| [data/compare](data/compare.md) | 10 | Explicit scalar comparison policies, NaN-aware floating orders, and first non-default selection. |
| [data/complex](data/complex.md) | 42 | Binary64 complex arithmetic, overflow-safe division, polar conversions, and full elementary, trigonometric, hyperbolic, and inverse functions over data/float. |
| [data/compose](data/compose.md) | 2 | Composition of higher-kinded containers with the admitted generic instances. |
| [data/concurrent/hash-map](data/concurrent/hash-map.md) | 11 | A 64-shard striped concurrent hash map (`HashMap k v`). |
| [data/concurrent/interner](data/concurrent/interner.md) | 5 | A thread-safe structural value <-> Nat ID interner. |
| [data/concurrent/lru](data/concurrent/lru.md) | 8 | A bounded concurrent approximate-LRU cache (`Lru k v`). |
| [data/concurrent/once-cell](data/concurrent/once-cell.md) | 7 | A thread-safe, write-once cell with single-compute deduplication across concurrent tasks. |
| [data/concurrent/once-cell/kernel](data/concurrent/once-cell/kernel.md) | 9 | Single-source-of-truth sans-I/O state-transition kernel for `data/concurrent/once-cell`. |
| [data/const](data/const.md) | 3 | A constant container that retains its first parameter while ignoring the mapped value parameter. |
| [data/convert](data/convert.md) | 49 | Coherent lossless (`From`), reflexive (`As`, `into`, `via`), fallible (`TryFrom`, `try-into`), higher-kinded (`FromK`), and zero-cost representation (`ReprInto`, `retype`) conversions backed by apartness (`#`), `Prism`/`Iso` bitvector proofs, refinement upgrades, and thin-category coherence. |
| [data/cookie-jar](data/cookie-jar.md) | 7 | An RFC 6265 cookie jar as an immutable value: store the cookies responses set and choose the cookies a request sends. |
| [data/core](data/core.md) | 3 | Shared declarations for List, Option, and Result. Their public homes add operations and instances; this module breaks declaration-order cycles. |
| [data/det/grow-counter](data/det/grow-counter.md) | 5 | Monotonic additive concurrent counter (`GrowCounter`). |
| [data/det/grow-map](data/det/grow-map.md) | 6 | Grow-only monotonic concurrent map (`GrowMap k v`). |
| [data/det/grow-set](data/det/grow-set.md) | 6 | Grow-only monotonic concurrent set (`GrowSet a`). |
| [data/det/lattice-cell](data/det/lattice-cell.md) | 5 | Generic monotonic semilattice cell (`LatticeCell a`). |
| [data/det/memo-map](data/det/memo-map.md) | 5 | Deterministic concurrent memoization table (`MemoMap k v`). |
| [data/det/promise](data/det/promise.md) | 5 | Write-once deterministic single-assignment cell (`Promise a`). |
| [data/device](data/device.md) | 36 | Host/device boundary for resident buffers, Metal GPU and multicore CPU execution, synchronization, and failure reporting. |
| [data/distinct](data/distinct.md) | 29 | Data.Distinct: open, strategy-dispatched deduplication (nub) across sequences and byte buffers. |
| [data/distinct/nat-bits](data/distinct/nat-bits.md) | 3 | Data.Distinct.NatBits: internal dense bitset + sparse bignum seen-set for Nat keys, isolating data/mutable/bit-set (BitSet r) from data/distinct's zero-argument BitSet strategy type. |
| [data/elf](data/elf.md) | 131 | Bounds-checked ELF32 and ELF64 (little/big-endian) parser for headers, segments, sections, symbols, relocations, dynamic tables and zlib-compressed sections. |
| [data/enum](data/enum.md) | 6 | Finite enumeration and the class behind inclusive range literals, including an explicit next element for a step. |
| [data/finite](data/finite.md) | 8 | Exact finite domain enumeration for algebraic data, records, and compile-time state-machine action parameters. |
| [data/float](data/float.md) | 91 | Binary64 mathematics: roundings, roots, exponentials, logarithms, powers, trigonometric, hyperbolic and special functions (erf, Gamma, Bessel) and FMA as branch-free kernels, bit-identical on every target. |
| [data/from-list](data/from-list.md) | 1 | The opt-in collection-literal vocabulary used to interpret [elements] at the expected container type. |
| [data/from-map](data/from-map.md) | 1 | The opt-in map-literal vocabulary used to interpret {key => value} at the expected container type. |
| [data/generic](data/generic.md) | 13 | Fast, flat O(1)-type-complexity datatype reflection (`Generic` / `DatatypeInfo`). |
| [data/hash](data/hash.md) | 1 | Hashing vocabulary and admitted hash implementations for keys. |
| [data/hash-map](data/hash-map.md) | 22 | Hash maps with explicit key constraints, lookup/update, and map-style combination operations. |
| [data/identity](data/identity.md) | 8 | The identity container and its generic abstraction instances. |
| [data/int](data/int.md) | 28 | Mathematical signed integers, arithmetic, division/remainder, formatting support, and explicit conversions. |
| [data/ip-addr](data/ip-addr.md) | 16 | Validated IP addresses, parsing/rendering, and address-family vocabulary. |
| [data/json](data/json.md) | 1 | The JSON value representation shared by parsers, renderers, codecs, and structured observability. |
| [data/list](data/list.md) | 68 | Finite strict lists: construction, transformation, filtering, splitting, searching, folds, and collection instances. |
| [data/mach-o](data/mach-o.md) | 116 | Bounds-checked Mach-O 32/64 (little/big-endian) and Universal/Fat binary parser for load commands, segments, sections, symbols and dylibs. |
| [data/machine](data/machine.md) | 893 | Fixed-width and target-sized scalar operations. Names make checked, wrapping, or saturating overflow policy explicit. |
| [data/map](data/map.md) | 16 | Ordered maps with comparison constraints, lookup, insertion, removal, traversal, and collection-literal support. |
| [data/map-hash](data/map-hash.md) | 22 | Fast keyed 64-bit non-cryptographic hash with persistent streaming state, one-shot byte/string fast paths and MapHashable typed comparable hashing. |
| [data/matrix](data/matrix.md) | 17 | Matrix construction, shape checks, indexing, transformation, and arithmetic operations. |
| [data/mutable](data/mutable.md) | 79 | A curated mutable-container facade. Region-indexed operations carry Mut r; callback-backed heaps and stable linked-list elements have their own module imports. |
| [data/mutable/array](data/mutable/array.md) | 14 | A fixed-length mutable array whose slots always hold values, with copying freeze and thaw against the immutable Array. |
| [data/mutable/bit-set](data/mutable/bit-set.md) | 16 | A dynamic bitset in 64-bit words: test/set/toggle, popcount, next-set-bit scanning, and word-at-a-time union, intersection and difference. |
| [data/mutable/btree](data/mutable/btree.md) | 26 | An ordered mutable map: a degree-8 B-tree whose nodes are indices into one pooled set of slot arrays, with floor, ceiling, range folds, pop-min/max and a structural verifier. |
| [data/mutable/btree-set](data/mutable/btree-set.md) | 19 | An ordered mutable set: the pooled B-tree with a Unit value per member. |
| [data/mutable/bytes](data/mutable/bytes.md) | 9 | Region-indexed mutable byte buffers with zero-copy copy-on-write thaw/freeze (`with-mut`). |
| [data/mutable/deque](data/mutable/deque.md) | 19 | A double-ended queue as a power-of-two ring buffer: amortised O(1) push and pop at both ends and O(1) indexing. |
| [data/mutable/hash-set](data/mutable/hash-set.md) | 14 | A mutable hash set: the HashTable with a Unit value per member. |
| [data/mutable/hash-table](data/mutable/hash-table.md) | 23 | A mutable hash table after SwissTable and F14: 8-slot chunks with 7-bit tags matched eight at a time, a 64-bit finalizer over the Hash digest, and overflow counts that make deletion tombstone-free. |
| [data/mutable/heap](data/mutable/heap.md) | 25 | A 4-ary priority queue with its ordering fixed at construction: O(log n) push and pop, O(1) peek, and an O(n) Floyd build from a list. |
| [data/mutable/heap-view](data/mutable/heap-view.md) | 8 | In-place heap ordering and indexed repairs through explicit borrowed storage callbacks. |
| [data/mutable/index-map](data/mutable/index-map.md) | 19 | An insertion-ordered hash map: dense entries with a tagged chunk index over them, positional access, O(1) swap-remove and order-keeping shift-remove. |
| [data/mutable/internal/vec](data/mutable/internal/vec.md) | 1 | Internal storage header shared between `data/mutable/vec` and `data/array-list`'s zero-copy scoped `with-mut`. |
| [data/mutable/linked-list](data/mutable/linked-list.md) | 31 | Stable typed list elements, checked membership and movement, detached value access and bounded self-copy. |
| [data/mutable/lru-cache](data/mutable/lru-cache.md) | 11 | A bounded least-recently-used cache: a hash table to nodes threaded on a recency list, with O(1) get, put and eviction. |
| [data/mutable/map](data/mutable/map.md) | 25 | A mutable map with captured key policies and deletion-aware live traversal. |
| [data/mutable/map/float](data/mutable/map/float.md) | 2 | Explicit IEEE floating key policies without global equality or hashing instances. |
| [data/mutable/map/optional](data/mutable/map/optional.md) | 12 | Explicit absent-map adapters without hidden null handles. |
| [data/mutable/ring](data/mutable/ring.md) | 19 | Mutable circular sequences with stable cursors, alias-preserving joins and splits, explicit value ownership and bounded arena growth. |
| [data/mutable/union-find](data/mutable/union-find.md) | 9 | Disjoint sets with union by size and path halving: near-constant find, union and same-set queries, and appendable elements. |
| [data/mutable/var](data/mutable/var.md) | 7 | A single mutable cell, written in place; not synchronized (TVar is the shared cell). |
| [data/mutable/vec](data/mutable/vec.md) | 30 | A growable vector: amortised O(1) push and pop, O(1) indexing, middle insertion and removal, in-place introsort, and copying freeze/thaw against Array. |
| [data/nat](data/nat.md) | 31 | Mathematical nonnegative integers, exact arithmetic, checked preconditions, and admitted machine conversions. |
| [data/net-ip](data/net-ip.md) | 65 | Immutable IPv4, IPv6, 4-in-6 and zoned addresses, AddrPort pairs and CIDR prefixes with RFC 5952 formatting, containment, overlap and binary codecs. |
| [data/non-empty](data/non-empty.md) | 2 | Lists refined by nonemptiness. The total constructor returns Option; transferred operations must preserve the predicate. |
| [data/non-zero](data/non-zero.md) | 4 | Total nonzero-number constructors. The NonZero type is also available through the arithmetic vocabulary for safe divisors. |
| [data/option](data/option.md) | 16 | Optional values with None and Some, plus combinators for propagating or consuming absence. |
| [data/ordering](data/ordering.md) | 1 | The LT, EQ, and GT comparison result vocabulary and its instances. |
| [data/path](data/path.md) | 11 | Platform path values and composition/conversion operations used by filesystem and process APIs. |
| [data/pe](data/pe.md) | 123 | Bounds-checked PE32, PE32+ and COFF binary parser for headers, data directories, sections, COFF symbols, imports and exports. |
| [data/producer](data/producer.md) | 10 | Partial producer vocabulary, distinct from codata whose next observation is guaranteed productive. |
| [data/query](data/query.md) | 29 | Relational `Query a` comprehensions, `IntoQuery` input sources, indexed `by` filters, monotone `Semilattice` summaries, stratified groupings, and derivation provenance (`labeled`, `explain`, `ProofTrace`). |
| [data/rand](data/rand.md) | 26 | Pseudorandom sources as values (PCG and ChaCha8) and their distributions: bounded integers, floats, permutations, ziggurat normal and exponential variates, and Zipf. |
| [data/rational](data/rational.md) | 14 | Rational numbers with explicit denominator/error policy and arithmetic operations. |
| [data/reflect](data/reflect.md) | 25 | Reflection handles for relational metaprogramming: module paths, source spans and the rule-site capability a `meta table` column or `meta fn` parameter names. |
| [data/result](data/result.md) | 17 | Success and named failure values, error-aware transformations, partitioning, and sequencing instances. |
| [data/scientific](data/scientific.md) | 43 | Arbitrary-precision scientific decimal numbers (mirrors Haskell's `data/scientific`). |
| [data/search](data/search.md) | 2 | Indexed binary search with monotone predicates, insertion positions and effectful three-way comparisons. |
| [data/serde](data/serde.md) | 13 | Streaming serialization that is independent of the output format, with Serialize and Deserialize written against callback records. |
| [data/serde/binary](data/serde/binary.md) | 5 | Compact binary records for data/serde: one-byte tokens with little-endian counts, tags and lengths. |
| [data/serde/json](data/serde/json.md) | 5 | JSON records for data/serde, written and read as a stream. |
| [data/set](data/set.md) | 16 | Ordered sets and their membership, combination, difference, and conversion operations. |
| [data/sing](data/sing.md) | 13 | First-class promoted functions and zero-cost runtime singletons. |
| [data/sorted](data/sorted.md) | 3 | Lists refined by sortedness, with construction and combination that preserve ordering. |
| [data/sql](data/sql.md) | 77 | Pure typed SQL values, NULLs, named parameters, isolation levels, column metadata, errors and checked row scanners. |
| [data/sql/dialect](data/sql/dialect.md) | 82 | Dialect-parameterized SQL capabilities, 3-valued `Nullity` type algebra, lossless dynamic value representation (supporting unsigned MySQL integers, exact `BigDecimal`, `Uuid`, arrays, and extension/domain wire payloads), type identifiers for relocatable extensions and domains, and a 1-line function/operator/aggregate/window/table-function registration DSL. |
| [data/sql/kernel](data/sql/kernel.md) | 41 | Single-source-of-truth executable SQL transaction, savepoint, XA, and connection-pool checkin hygiene kernels shared by `effect/sql/backend`, `packages/postgres`, future dialect drivers (such as MySQL), and the compile-time TLA+ model checker (`SqlTxMachine`, `SqlPoolHygieneMachine`). |
| [data/string](data/string.md) | 93 | Immutable UTF-8 text with bounded-stack construction and joining, scalar/span decoding, SIMD scalar counting, slicing and comparison. Byte conversions preserve immutability. |
| [data/string-io](data/string-io.md) | 14 | In-memory string-oriented I/O utilities with explicit state and error results. |
| [data/suffix-array](data/suffix-array.md) | 13 | Immutable O(n log n) suffix arrays over raw bytes with binary-search lookup, regex search and checked versioned binary serialization. |
| [data/symbol](data/symbol.md) | 2 | Interned symbols: one word per name cell, identity equality, lexicographic spelling order, and String conversions. |
| [data/table](data/table.md) | 25 | Phantom-moded relational tables (`Table Open a`, `Table Closed a`, `Table Equiv (a, a)`) and exhaustive finite lookup tables (`TotalTable k a`) with compile-time completeness checks and `O(1)` indexed lookups. |
| [data/target](data/target.md) | 9 | Target/platform and worker vocabulary used by the compiler-supported runtime and target examples. |
| [data/tensor](data/tensor.md) | 5 | Immutable row-major tensors with checked runtime shapes of any rank. |
| [data/time/arithmetic](data/time/arithmetic.md) | 33 | Calendar-aware spans applied to dates, wall-clock times, date-times and instants, with explicit overflow results. |
| [data/time/date](data/time/date.md) | 36 | Civil date values, validation, parsing/formatting, and calendar calculations. |
| [data/time/date-time](data/time/date-time.md) | 31 | Time values, durations, and conversions with explicit units and admitted ranges. |
| [data/time/duration](data/time/duration.md) | 43 | Exact signed elapsed-time durations with nanosecond precision and checked arithmetic. |
| [data/time/monotonic](data/time/monotonic.md) | 9 | Monotonic clock readings for measuring elapsed time; never related to the civil calendar. |
| [data/time/offset](data/time/offset.md) | 18 | Fixed offsets from UTC with validated ranges. |
| [data/time/span](data/time/span.md) | 77 | Calendar-aware spans that keep each unit (years through nanoseconds), with balancing and rounding. |
| [data/time/time-of-day](data/time/time-of-day.md) | 22 | Civil wall-clock times of day with nanosecond precision. |
| [data/time/timestamp](data/time/timestamp.md) | 24 | Instants on the Unix time line with nanosecond precision and checked arithmetic. |
| [data/time/unit](data/time/unit.md) | 22 | Span units, rounding modes and the shared rounding kernel. |
| [data/time/weekday](data/time/weekday.md) | 17 | The seven days of the week with ordering and offset arithmetic. |
| [data/time/zone](data/time/zone.md) | 43 | Time zones: offsets for instants, resolution of civil times, and fixed or rule-based zones. |
| [data/time/zone/posix](data/time/zone/posix.md) | 17 | POSIX TZ rule strings: parsing and evaluating standard/daylight transition rules. |
| [data/time/zone/types](data/time/zone/types.md) | 19 | Shared vocabulary for time zones: transitions, ambiguity and disambiguation policies. |
| [data/time/zone/tzif](data/time/zone/tzif.md) | 2 | Reading TZif time zone files (RFC 9636) into checked transition tables. |
| [data/time/zoned](data/time/zoned.md) | 27 | Instants paired with a time zone, with civil field access. |
| [data/time/zoned/arithmetic](data/time/zoned/arithmetic.md) | 45 | Arithmetic, differences and rounding on zoned date-times. |
| [data/trace](data/trace.md) | 3 | Typed access to structured exception traces. |
| [data/unicode](data/unicode.md) | 141 | Versioned Unicode classification, simple case mappings, fold cycles, named tables and checked custom ranges. |
| [data/unicode/kernel](data/unicode/kernel.md) | 74 | Unicode scalar and numeric classification, simple case mappings, fold cycles and checked locale overrides. |
| [data/unicode/names](data/unicode/names.md) | 29 | Named Unicode category, script and property tables with deterministic catalog observations. |
| [data/unicode/range](data/unicode/range.md) | 27 | Immutable Unicode range tables with checked construction, exact membership and copied observations. |
| [data/unicode/tables](data/unicode/tables.md) | 16 | Generated Unicode property, case and folding data with a pinned version and source provenance. |
| [data/upgrade](data/upgrade.md) | 4 | Checked schema migrations between the state records of two code revisions, with the field mapping, rollback and activation strategy recorded as interface evidence. |
| [data/uuid](data/uuid.md) | 24 | Immutable 128-bit identifiers with RFC 9562 text, ordering and explicit version 7 state. |
| [data/vector](data/vector.md) | 37 | RC-native Root-is-Leaf 32-way Persistent RRB-Vector with amortized O(1) double-ended nullable buffers. |
| [data/vector/kernel](data/vector/kernel.md) | 17 | Pure O(1) `#[inline(always)]` `#[no-alloc]` radix, relative-indexing, double-ended buffer, and RRB balance kernel shared by `data/vector` and its `by bv_decide` formal verification suite. |
| [data/wide](data/wide.md) | 295 | Unboxed 128-bit integers with checked, wrapping and saturating arithmetic, bit operations, numeric conversions and explicit overflow policies. |
| [data/word](data/word.md) | 33 | Bit lengths, byte reversal, signed rotations and checked carry/borrow, wide multiply, divide and remainder operations over fixed and native-width words. |

## text

| Module | Exports | Purpose |
| --- | --- | --- |
| [text/adler32](text/adler32.md) | 16 | Portable SIMD Adler-32 with bounded machine-word segments, persistent states, network-order digests and checked versioned checkpoints. |
| [text/args](text/args.md) | 11 | Command-line argument processing and its named value/error vocabulary. |
| [text/ascii85](text/ascii85.md) | 22 | ASCII85 text, caller-buffer and incremental codecs with consumed-input progress, checked source offsets, SIMD groups and control-run scanning. |
| [text/asn1](text/asn1.md) | 21 | ASN.1 value trees with a strict DER decoder and canonical DER encoder, including explicit and implicit tags and times. |
| [text/base32](text/base32.md) | 38 | Configurable Base32 byte alphabets and padding, SIMD codecs, prefix/caller-buffer operations and persistent incremental states. |
| [text/base64](text/base64.md) | 6 | Base64 encoding/decoding over bytes with explicit invalid-input results. |
| [text/base64/encoding](text/base64/encoding.md) | 35 | Configurable Base64 byte alphabets, padding and strict trailing bits, SIMD codecs, persistent states and checked caller buffers. |
| [text/binary](text/binary.md) | 15 | Little- and big-endian integer encoding, checked buffer access, and signed/unsigned varints. |
| [text/binary/layout](text/binary/layout.md) | 55 | Typed scalar, floating-point, complex and aggregate binary layouts with checked buffers, exact sizes and packed array kernels. |
| [text/builder](text/builder.md) | 14 | An efficient text-construction vocabulary for assembling many fragments before rendering. |
| [text/bzip2](text/bzip2.md) | 3 | Decompress concatenated bzip2 streams with table-driven Huffman decoding and verified block and stream CRCs. |
| [text/checksum](text/checksum.md) | 12 | Incremental Adler-32, CRC-32 and CRC-64 checksums with explicit reflected polynomials. |
| [text/codec](text/codec.md) | 6 | Encoding/decoding signatures and codec helpers with explicit failure results. |
| [text/cookie](text/cookie.md) | 29 | HTTP cookies: parse Set-Cookie and Cookie header lines, serialize cookies as Set-Cookie values and validate them. |
| [text/crc32](text/crc32.md) | 21 | Prepared reflected polynomial tables, persistent CRC-32 states and table-checked binary checkpoints. |
| [text/crc64](text/crc64.md) | 25 | Immutable SIMD-built polynomial tables, slicing-by-eight CRC-64, persistent states, network-order digests and table-checked checkpoints. |
| [text/csv](text/csv.md) | 8 | CSV parsing/rendering with explicit field, record, and malformed-input handling. |
| [text/csv/record](text/csv/record.md) | 49 | Configurable Unicode-delimited and lossless byte CSV records, checked partial results, positions and incremental parser state. |
| [text/digest](text/digest.md) | 8 | Digest and HMAC operations over bytes. Availability of a legacy digest is not a recommendation for a security protocol. |
| [text/file-path](text/file-path.md) | 4 | POSIX lexical relative paths, locality tests, filesystem-name conversion and search-list splitting. |
| [text/flate](text/flate.md) | 15 | RFC 1951 raw DEFLATE compression (hash-chain LZ77 and Package-Merge dynamic/fixed Huffman) and bounded decompression with preset dictionaries. |
| [text/fnv](text/fnv.md) | 12 | Incremental 32-, 64- and 128-bit FNV-1 and FNV-1a hashing with explicit wrapping arithmetic. |
| [text/fnv/state](text/fnv/state.md) | 21 | Persistent FNV states with reset, network-order digests, numeric observations and checked versioned binary checkpoints. |
| [text/gob](text/gob.md) | 49 | Wire-compatible Go gob binary encoder and decoder for primitives, slices, arrays, maps and structs with stateful type-descriptor reuse. |
| [text/gzip](text/gzip.md) | 7 | Whole-buffer gzip member encoding, checked decompression and concatenated members. |
| [text/hex](text/hex.md) | 14 | SIMD hexadecimal text/byte codecs, prefix-preserving decoding, append and destination operations, and formatted byte dumps. |
| [text/html](text/html.md) | 9 | HTML text/byte escaping, complete HTML5 character references, exact escaped sizing and SIMD/SWAR scanning. |
| [text/html-template](text/html-template.md) | 30 | Context-aware auto-escaping HTML template engine over text/template and text/html with typed safe content wrappers for HTML, attributes, URLs, JS, CSS and srcset. |
| [text/html/document](text/html/document.md) | 15 | Native HTML5 document and fragment parsing and serialization. |
| [text/html/rewriter](text/html/rewriter.md) | 14 | Native incremental HTML rewriting over the original byte stream. |
| [text/html/selector](text/html/selector.md) | 9 | Parse and match CSS selectors against the native HTML DOM. |
| [text/html/tokenizer](text/html/tokenizer.md) | 8 | Byte-oriented HTML5 tokenizer ported from Wireform's fused tokenizer. |
| [text/http](text/http.md) | 187 | Pure HTTP/1.1 wire parsing/rendering, chunked transfer coding, status texts, canonical headers, forms and Go 1.22 ServeMux pattern routing. |
| [text/json](text/json.md) | 31 | JSON parsing and rendering over data/json, with explicit errors and builder-based output. |
| [text/json/aeson](text/json/aeson.md) | 191 | Aeson-style JSON serialization and deserialization facade (mirrors Haskell's `data/aeson`). |
| [text/json/binary32](text/json/binary32.md) | 2 | Exact decimal rounding and shortest finite binary32 JSON coefficients, with preserved signed zero and midpoint comparisons. |
| [text/json/codec](text/json/codec.md) | 137 | Typed JSON codecs for records, persistent maps, explicit key capabilities, machine integers, binary buffers and exact binary32/binary64 values. |
| [text/json/dynamic](text/json/dynamic.md) | 24 | Owned dynamic JSON trees, separate encoding and decoding descriptors, typed payloads and bounded construction. |
| [text/json/generic](text/json/generic.md) | 24 | JSON deriving options, label modifiers, and flat O(N) runtime helpers (mirrors Haskell's `data/aeson/options` / `SumEncoding` + Rust serde attributes). |
| [text/json/legacy](text/json/legacy.md) | 3 | Explicit legacy codec policy and descriptor bridges over owned dynamic values. |
| [text/json/types](text/json/types.md) | 119 | Aeson-mirrored JSON value model, key-map, streaming `Encoding`/`Series`, `Parser` with JSONPath tracking, `ToJSON`/`FromJSON`/`ToJSONKey`/`FromJSONKey` type classes, RFC 8259 parser/printer, and all standard manual instances. |
| [text/json/value](text/json/value.md) | 144 | Owned JSON documents and navigation tapes, raw number spellings, exact numeric values and input-bearing errors, resumable lexical state and byte-preserving formatting. |
| [text/lex](text/lex.md) | 25 | Lexer toolkit: tokens, spans, and lexical errors for grammar and parser clients. |
| [text/lex/layout](text/lex/layout.md) | 1 | The deterministic layout pass. |
| [text/lex/token](text/lex/token.md) | 21 | The token vocabulary and its renderings. |
| [text/log/slog](text/log/slog.md) | 49 | Pure structured logging (structured log records and classic line formatting). |
| [text/lz4](text/lz4.md) | 15 | * Raw LZ4 Block format (fast hash-table encoder + LZ4-HC hash-chain encoder) * Complete LZ4 Frame Format v1.6.4 (magic `0x184D2204`, 64 KiB..4 MiB blocks, independent & linked blocks with 64 KiB prefix window, header/block/content XXH32 checksums, content size, skippable frames, and multi-frame streams) |
| [text/lzw](text/lzw.md) | 7 | Variable-width-code LZW compression and decompression in either bit order, as used by GIF, TIFF and PDF. |
| [text/mail](text/mail.md) | 19 | Parse and format RFC 5322 mail addresses, read message header blocks and parse header dates, with SIMD atom scanning. |
| [text/md5](text/md5.md) | 16 | MD5 for legacy interoperability, with persistent states, little-endian digests and checked binary checkpoints. |
| [text/mime](text/mime.md) | 36 | Byte-preserving media types, encoded words, immutable parameter maps and explicit extension registries. |
| [text/multipart](text/multipart.md) | 29 | Multipart wire primitives over arbitrary bytes, exact multi-value headers and explicit delimiter observations. |
| [text/murmur](text/murmur.md) | 10 | MurmurHash2 (32-bit), MurmurHash64A (64-bit), MurmurHash3 x86_32, and MurmurHash3 x64_128. |
| [text/option-parser](text/option-parser.md) | 23 | Declarative option specifications, short/long forms, conversion, positionals, usage, and named parse errors. |
| [text/otlp](text/otlp.md) | 5 | OTLP/JSON record construction/rendering for structured log/trace data and trace-context helpers. |
| [text/parse](text/parse.md) | 52 | Parser combinator toolkit over the lexer/scanner vocabulary. |
| [text/path](text/path.md) | 13 | Portable slash-path lexical operations and checked shell patterns with reusable compiled matchers and exact SIMD scans. |
| [text/pem](text/pem.md) | 20 | Owned byte-preserving envelope blocks, persistent headers, exact malformed-input recovery and bounded payload encoding. |
| [text/pretty](text/pretty.md) | 20 | text/pretty: Wadler-Lindig layout algebra (Doc) backed by linear data/string/Builder (text/string-builder). |
| [text/punycode](text/punycode.md) | 5 | Punycode (RFC 3492) encoding and decoding, and ASCII-compatible host names with xn-- labels. |
| [text/quoted-printable](text/quoted-printable.md) | 24 | Quoted-printable byte encoding and decoding with checked line wrapping, escape and malformed-input policies. |
| [text/regex](text/regex.md) | 22 | Regular-expression parsing/matching and replacement under the module's admitted regex language. |
| [text/rpc](text/rpc.md) | 71 | Pure JSON-RPC 1.0/2.0 (single, notification, batch) and length-prefixed gob-RPC wire codecs, envelopes, and standard error codes. |
| [text/scan](text/scan.md) | 31 | Scanning primitives over input text and the shared position/error vocabulary. |
| [text/sha1](text/sha1.md) | 16 | SHA-1 for legacy interoperability, with a four-lane SIMD schedule, persistent states and checked binary checkpoints. |
| [text/sha256](text/sha256.md) | 21 | Portable SHA-224/SHA-256 with generated SIMD schedules, persistent states, network-order digests and checked binary checkpoints. |
| [text/sha3](text/sha3.md) | 37 | SHA3-224/256/384/512, SHAKE128/256 and cSHAKE128/256 over a register-resident Keccak permutation, with persistent sponges, output readers and checkpoints. |
| [text/sha512](text/sha512.md) | 25 | Portable SHA-384, SHA-512, SHA-512/224 and SHA-512/256 with two-lane SIMD schedules, native rotates, persistent states and checked binary checkpoints. |
| [text/shellwords](text/shellwords.md) | 5 | Shell-style word splitting/joining; this is data parsing, not execution of a shell command. |
| [text/show](text/show.md) | 7 | Rendering values as String. The concrete formatting helpers are re-exported by Prelude; import this module for Show itself. |
| [text/smtp](text/smtp.md) | 19 | SMTP without a connection: reply state machine, command validation, extensions, dot-stuffing and PLAIN/CRAM-MD5 exchanges. |
| [text/snappy](text/snappy.md) | 15 | * Raw Snappy block format * Official Snappy Framing Format (`sNaPpY` stream identifier + masked CRC-32C) * Xerial Snappy Framing (`\x82SNAPPY\0`, used by Kafka / Hadoop / Spark) |
| [text/strconv](text/strconv.md) | 55 | Explicit-base and width-aware integer codecs, exact decimal and hexadecimal float parsing and formatting, complex parsing/formatting and Go string/rune quoting. |
| [text/string-builder](text/string-builder.md) | 63 | High-level linear `Builder`, composable linear-CPS `StringDoc`, and handle and file-descriptor streaming `Sink` adapters. |
| [text/tab-writer](text/tab-writer.md) | 14 | Elastic tabstops: align tab-separated cells into padded columns, with escapes, HTML-aware widths, right alignment and incremental flushing. |
| [text/tar](text/tar.md) | 50 | Read V7, USTAR, PAX and GNU tape archives and write USTAR or PAX archives, with SIMD header checksums. |
| [text/template](text/template.md) | 23 | Data-driven text templates: pipelines, control actions, definitions, builtins and printf over dynamic values. |
| [text/text-proto](text/text-proto.md) | 33 | Text-protocol framing: lines, canonical MIME headers, status responses and dot encoding for HTTP, SMTP and mail. |
| [text/time/duration](text/time/duration.md) | 35 | ISO 8601 and friendly duration text for spans and exact durations, printing and parsing. |
| [text/time/iso](text/time/iso.md) | 43 | ISO 8601 extended format and RFC 3339 printing and parsing for dates, times, date-times and timestamps. |
| [text/time/rfc2822](text/time/rfc2822.md) | 8 | RFC 2822/5322 internet-message date-time printing and parsing. |
| [text/time/rfc9557](text/time/rfc9557.md) | 34 | RFC 9557 date-time text with bracketed time zone annotations for zoned values. |
| [text/time/scan](text/time/scan.md) | 20 | Shared byte cursor, digit readers and digit writers for the time text modules. |
| [text/time/strtime](text/time/strtime.md) | 63 | POSIX strftime/strptime-style formatting and parsing over broken-down time fields. |
| [text/time/zoned](text/time/zoned.md) | 18 | Offset and zoned-value text functions. |
| [text/toml](text/toml.md) | 11 | The module's supported TOML parsing/rendering surface and explicit unsupported/malformed cases. |
| [text/uri](text/uri.md) | 17 | URI parsing, rendering, components, and validation/error vocabulary. |
| [text/url](text/url.md) | 92 | Immutable byte-preserving URLs, percent escaping, query multimaps, parsing and reference resolution. |
| [text/url/codec](text/url/codec.md) | 12 | Checked percent codecs for URL components, exact escaped sizing and optional UTF-8 text views. |
| [text/url/error](text/url/error.md) | 18 | Structured URL failures with original byte offsets, context, diagnostics and explicit causes. |
| [text/url/ip](text/url/ip.md) | 1 | URL host IP-literal and port validation with explicit IPv6 and zone rules. |
| [text/url/model](text/url/model.md) | 31 | Immutable URL components, raw encoding hints, rendering and independent copied observations. |
| [text/url/parser](text/url/parser.md) | 4 | Checked general and request URL parsing with precise scheme, host, port and escape rules. |
| [text/url/query](text/url/query.md) | 16 | Persistent byte-preserving query multimaps with deterministic encoding, checked parsing and copied observations. |
| [text/url/resolve](text/url/resolve.md) | 5 | URL reference resolution, lexical path joining and copied persistent URL updates. |
| [text/url/scan](text/url/scan.md) | 9 | Private portable SIMD byte scanning shared by URL parsing, queries and path traversal. |
| [text/url/userinfo](text/url/userinfo.md) | 6 | Immutable copied URL user information with explicit password presence and checked percent encoding. |
| [text/user](text/user.md) | 27 | Pure Unix /etc/passwd and /etc/group parsers, user/group lookup tables, and supplementary group resolution. |
| [text/utf16](text/utf16.md) | 10 | UTF-16 scalar and surrogate operations, code-unit sequences and explicit-order byte codecs with SWAR ASCII blocks. |
| [text/utf8](text/utf8.md) | 35 | Raw UTF-8 and immutable-text decoding, validation, scalar counts, replacement encoding and checked atomic buffer writes. |
| [text/xml](text/xml.md) | 51 | Decode XML into namespace-aware tokens or element trees and encode tokens with escaping and indentation. |
| [text/xml/binary](text/xml/binary.md) | 0 | Base64Binary instances, using the prelude's Base64 codec. |
| [text/xml/code-gen](text/xml/code-gen.md) | 2 | Generate native Cinch data declarations and typed XML codecs from XSD. |
| [text/xml/codec](text/xml/codec.md) | 20 | Typed XML codecs, including the field operations used by generated codecs. |
| [text/xml/derive](text/xml/derive.md) | 14 | Derive typed codecs from a constructor and field projections. |
| [text/xml/dsl](text/xml/dsl.md) | 25 | Combinators for traversing and filtering XML cursors. |
| [text/xml/fast-dom](text/xml/fast-dom.md) | 15 | Source-backed XML trees. |
| [text/xml/literal](text/xml/literal.md) | 3 | Entry points for XML literals and XSD source generation in ordinary Cinch builds. |
| [text/xml/path](text/xml/path.md) | 15 | Wireform's XPath subset and context-preserving XML cursors. |
| [text/xml/schema](text/xml/schema.md) | 8 | XML Schema declarations used by Wireform's schema-to-type generator. |
| [text/xml/stream](text/xml/stream.md) | 7 | Effectful XML SAX folds and a scoped producer with a bounded event queue. |
| [text/xml/value](text/xml/value.md) | 15 | Wireform's XML value tree with a preserved declaration, qualified names and CDATA. |
| [text/xml/xslt](text/xml/xslt.md) | 5 | Wireform's XSLT subset over XML value trees. |
| [text/xx-hash](text/xx-hash.md) | 19 | XXH32, XXH64, XXH3-64, and XXH3-128. |
| [text/yaml](text/yaml.md) | 9 | The module's supported YAML subset, structured values, and named parse errors; not an assertion of every YAML feature. |
| [text/zip](text/zip.md) | 35 | Read stored, deflated and Zip64 zip archives with CRC-32 verification and write stored or text/flate-compressed deflated archives. |
| [text/zlib](text/zlib.md) | 12 | RFC 1950 zlib and raw DEFLATE compression (backed by text/flate LZ77 + dynamic Huffman) and decompression with named error results. |
| [text/zstd](text/zstd.md) | 10 | Full RFC 8878 Zstandard (Zstd) compression and decompression in pure Cinch. |

## effect

| Module | Exports | Purpose |
| --- | --- | --- |
| [effect/adler32](effect/adler32.md) | 3 | Inspectable scalar checksum sinks, generic byte writers and bounded reader-to-Adler-32 copying with advanced source continuations. |
| [effect/allocator](effect/allocator.md) | 18 | Zig-style explicit allocator capabilities (`Allocator r`). |
| [effect/arena](effect/arena.md) | 5 | Region-delimited bump arenas with O(1) fast escape (with-arena, abort) and typed byte-budget boundaries (with-arena-budget, BudgetError). |
| [effect/ascii85](effect/ascii85.md) | 6 | ASCII85 encoding writers and decoding byte readers with explicit finalization, bounded read-ahead and sticky stream errors. |
| [effect/base32](effect/base32.md) | 6 | Explicitly finalized Base32 encoding writers and bounded decoding readers with precise errors, retained cursors and sticky failures. |
| [effect/base64](effect/base64.md) | 6 | Explicitly finalized Base64 writers and bounded decoding readers with sticky errors and isolated output chunks. |
| [effect/benchmark](effect/benchmark.md) | 106 | Benchmark case execution and timing/reporting helpers over runtime clocks. |
| [effect/binary](effect/binary.md) | 9 | Explicit fixed and variable binary stream codecs preserving progress and advanced handles after failures. |
| [effect/buffered](effect/buffered.md) | 6 | Buffered input and output components with explicit independent advanced handles. |
| [effect/buffered/core](effect/buffered/core.md) | 27 | Byte-stream events with signed progress, simultaneous failures, shared advanced continuations and explicit transfer capabilities. |
| [effect/buffered/internal/cell](effect/buffered/internal/cell.md) | 4 | Initialized opaque continuation cells whose allocation, observation and replacement require their I/O region. |
| [effect/buffered/internal/scan](effect/buffered/internal/scan.md) | 3 | Exact bounded byte scans shared by buffered input and token splitters. |
| [effect/buffered/reader](effect/buffered/reader.md) | 27 | Buffered byte reading with explicit advanced handles and independently owned observations. |
| [effect/buffered/writer](effect/buffered/writer.md) | 31 | Buffered byte output with sticky failures, exact partial progress and independently owned reservations. |
| [effect/channel](effect/channel.md) | 69 | Typed bounded channels (`effect/channel`), atomic multi-channel `select`, and structured task `race` combinators. |
| [effect/clock](effect/clock.md) | 8 | Runtime monotonic and wall-clock readings under an I/O capability. Clocks are not ambient compile-time inputs. |
| [effect/concurrent](effect/concurrent.md) | 6 | Shipped task/worker vocabulary supplementing the compiler-installed structured scope and join operations. |
| [effect/concurrent/atomic](effect/concurrent/atomic.md) | 42 | Native lock-free 64-bit hardware atomic cells (`AtomicI64`, `AtomicU64`, `AtomicBool`). |
| [effect/concurrent/mvar](effect/concurrent/mvar.md) | 15 | Native single-place shared variables with FIFO handoff, blocking take/put/read/swap, nonblocking operations, and cancellable waits through the task scheduler. |
| [effect/concurrent/rwlock](effect/concurrent/rwlock.md) | 7 | A native reader-writer lock box (`RwLock a`). |
| [effect/coverage](effect/coverage.md) | 7 | Coverage collection/reporting utilities with explicit runtime and source metadata. |
| [effect/crc32](effect/crc32.md) | 3 | CRC-32 stream writers and bounded copying into an inspectable checksum state. |
| [effect/crc64](effect/crc64.md) | 3 | Inspectable CRC-64 states, generic byte writers and bounded reader-to-checksum copying with advanced source continuations. |
| [effect/crypto](effect/crypto.md) | 16 | Ed25519, X25519 and AES key generation and random-nonce GCM over the operating system random source. |
| [effect/csv](effect/csv.md) | 27 | Bounded CSV readers and writers with explicit continuation, record counts, position tracking and advanced handles after failures. |
| [effect/det](effect/det.md) | 4 | Deterministic shared parallelism (monotonic / LVar model). |
| [effect/dispose](effect/dispose.md) | 2 | The Dispose class behind `using` bindings: release a resource exactly once on every exit where it is still live. |
| [effect/env](effect/env.md) | 11 | Process environment variable access and expansion under `[IO r]`. |
| [effect/evolution](effect/evolution.md) | 48 | First-class runtime hotpatching, live state migration, versioned bundle dispatch, and authorized rollback. |
| [effect/expvar](effect/expvar.md) | 46 | Region-scoped live metrics registry (Int, Float, String, Map, Func) with deterministic sorted JSON snapshots and /debug/vars HTTP response adapter. |
| [effect/file](effect/file.md) | 44 | Streaming file handles, extended file metadata (stat/lstat), symbolic links, permissions (`chmod`), working directory (`getwd`/`chdir`), and `effect/stream` / `effect/stream/section` adapters under `[IO r]`. |
| [effect/file-path](effect/file-path.md) | 3 | Effectful filesystem path resolution and shell-pattern globbing over `effect/file`, `effect/fs`, and `text/path`. |
| [effect/file-utils](effect/file-utils.md) | 9 | Convenience filesystem operations built on the lower-level filesystem API. |
| [effect/find](effect/find.md) | 4 | Filesystem walking/search utilities with the module's traversal and error policy. |
| [effect/flate](effect/flate.md) | 11 | Incremental raw DEFLATE streaming readers and writers over effect/stream with sync flush and preset dictionaries. |
| [effect/fnv](effect/fnv.md) | 6 | Inspectable FNV hashing sinks, generic byte-writer composition and bounded reader-to-hash copying with advanced continuations. |
| [effect/fs](effect/fs.md) | 17 | Filesystem reads/writes, directory and metadata operations, with Path values and named Result errors. |
| [effect/gob](effect/gob.md) | 14 | Streaming Go gob encoders and decoders over effect/stream preserving type IDs across multi-message streams. |
| [effect/hex](effect/hex.md) | 11 | Hexadecimal encoding writers, decoding readers and formatted dump sinks with explicit continuations and sticky errors. |
| [effect/http](effect/http.md) | 42 | Bounded HTTP/1.1 and TLS 1.3 HTTPS client operations with response framing, header helpers, and named errors. |
| [effect/http-test](effect/http-test.md) | 23 | In-memory HTTP ResponseRecorder, request builder and loopback wire/socket testing helpers. |
| [effect/http/server](effect/http/server.md) | 44 | HTTP/1.1 and TLS 1.3 HTTPS listener/socket servers with keep-alive, size limits and ServeMux dispatch, plus a TLS/CookieJar/redirect-aware HTTP client. |
| [effect/http/util](effect/http/util.md) | 21 | HTTP/1.1 wire request/response dumping, strict chunked codecs, hop-by-hop header stripping, and HTTP/HTTPS ReverseProxy forwarding. |
| [effect/io](effect/io.md) | 5 | A worked configuration-reading API over real filesystem bytes; parse-config treats a nonempty payload as configuration. |
| [effect/json](effect/json.md) | 16 | Incremental streaming JSON decoder and encoder over `effect/stream` (`ByteReader r` and `ByteWriter r`), providing incremental `NewDecoder` / `NewEncoder` semantics for concatenated JSON values and NDJSON. |
| [effect/log](effect/log.md) | 21 | Structured log operations and records with runtime capability/effect accounting. |
| [effect/log/slog](effect/log/slog.md) | 36 | Effectful structured logging (`log/slog`) and classic `log.Logger` writers over `effect/stream/ByteWriter r`, with clock-sourced timestamps, `TextHandler`, `JSONHandler`, multi-handler fanout, nested groups, and an algebraic bridge from `effect/log`. |
| [effect/map-hash](effect/map-hash.md) | 1 | Operating-system entropy seed generation for data/map-hash. |
| [effect/md5](effect/md5.md) | 3 | Inspectable MD5 states, generic digest sinks and bounded reader-to-hash copying for legacy formats. |
| [effect/mime](effect/mime.md) | 20 | Encoded-word and header decoding with explicit charset reader capabilities, typed errors and advanced writer continuations. |
| [effect/multipart](effect/multipart.md) | 79 | Explicit shared multipart sessions with borrowed byte I/O capabilities. |
| [effect/net](effect/net.md) | 53 | TCP client sockets, TCP listeners (listen/accept), UDP send, address values, named errors, and runtime effects. |
| [effect/parallel](effect/parallel.md) | 3 | Ordered rounds of pure work. |
| [effect/pem](effect/pem.md) | 3 | Validated envelope output through explicit advanced writer continuations, bounded chunks and linear short-write draining. |
| [effect/process](effect/process.md) | 17 | One-shot and live subprocesses, command arguments/environment additions, pipes, exit codes, and this process's arguments. |
| [effect/pty](effect/pty.md) | 19 | Pseudo-terminal-backed child processes, terminal I/O, and lifecycle operations. |
| [effect/quoted-printable](effect/quoted-printable.md) | 13 | Incremental quoted-printable readers and writers with explicit binary policy, partial progress and sticky errors. |
| [effect/rand](effect/rand.md) | 2 | Pseudorandom sources seeded from operating-system entropy. |
| [effect/random](effect/random.md) | 7 | Runtime entropy/random utilities with explicit effectful access. |
| [effect/reader](effect/reader.md) | 12 | Zero-overhead lexical reader capabilities (Read and TaggedRead), with ask, asks, local, and type-changing with-reader scoping that preserve purity. |
| [effect/resolv](effect/resolv.md) | 6 | Hostname/address resolution through the runtime, with named failure results. |
| [effect/rpc](effect/rpc.md) | 33 | Effectful JSON-RPC and gob-RPC TCP listener servers, clients, and HTTP POST JSON-RPC handler over effect/net and effect/http/server. |
| [effect/scanner](effect/scanner.md) | 12 | Advanced byte-stream tokenization with bounded buffers, fresh tokens and explicit checked protocol failures. |
| [effect/scanner/split](effect/scanner/split.md) | 11 | Byte-preserving token splitters with explicit absent, empty and final token states. |
| [effect/sequencing](effect/sequencing.md) | 6 | The direct, Result, and Option do providers. One lexical provider/container is selected per definition. |
| [effect/sha1](effect/sha1.md) | 3 | Inspectable SHA-1 states, generic digest sinks and bounded reader-to-hash copying for legacy formats. |
| [effect/sha256](effect/sha256.md) | 3 | Inspectable SHA-224/SHA-256 states, generic digest sinks and bounded reader-to-hash copying with advanced source continuations. |
| [effect/sha3](effect/sha3.md) | 4 | Inspectable SHA-3/SHAKE states, generic digest sinks, bounded reader-to-hash copying and SHAKE output as a generic reader. |
| [effect/sha512](effect/sha512.md) | 3 | Inspectable SHA-384/SHA-512/SHA-512/t states, generic digest sinks and bounded reader-to-hash copying with advanced source continuations. |
| [effect/signal](effect/signal.md) | 5 | Operating-system signal vocabulary and runtime operations with explicit error/effect handling. |
| [effect/smtp](effect/smtp.md) | 32 | An SMTP client over sockets and TLS 1.3 (implicit SMTPS and RFC 3207 STARTTLS) with explicit client state, HELO fallback, PLAIN/CRAM-MD5 authentication, envelope, data, quit and send-mail. |
| [effect/sql](effect/sql.md) | 86 | Capability-explicit SQL driver protocol, STM-backed connection pooling, prepared statements, transactions, retries and an in-memory transactional driver. |
| [effect/sql/backend](effect/sql/backend.md) | 49 | High-performance, zero-copy binary SQL backend protocol (`Ops`), composable `Codec d a` and `RowDecoder d a` (`Functor`, `Applicative`, `Monad`) over `ByteView` wire cells, bounded per-connection LRU prepared-statement caching with `schema-epoch` invalidation, formally verified STM connection pooling (wired directly to `data/sql/kernel`'s `decide-checkin` and `step-tx`), out-of-band query cancellation, savepoints, multi-resultset streaming, and causal primary/replica tokens. |
| [effect/state](effect/state.md) | 8 | State threaded through one mutable cell in a private region. |
| [effect/stm](effect/stm.md) | 18 | Software transactional memory: TVar cells, composable STM transactions run by atomically, retry and or-else for blocking and choice, and the STM do provider. The transaction algorithm is Cinch source over inline target IR. |
| [effect/stm/tbqueue](effect/stm/tbqueue.md) | 11 | A bounded first-in first-out queue for transactions: a write waits while the queue is at capacity, a read waits while it is empty. |
| [effect/stm/tmap](effect/stm/tmap.md) | 11 | A 64-shard transactional hash map over `effect/stm`. |
| [effect/stm/tmvar](effect/stm/tmvar.md) | 13 | A transactional variable that is either empty or full: take waits while empty, put waits while full. The building block for handoff and mutual exclusion inside transactions. |
| [effect/stm/tqueue](effect/stm/tqueue.md) | 10 | An unbounded first-in first-out queue for transactions, as two lists so that writers and readers touch different variables. |
| [effect/stm/tsem](effect/stm/tsem.md) | 8 | A counting semaphore for transactions: wait takes a permit or retries, signal returns one. |
| [effect/stream](effect/stream.md) | 27 | Composable byte readers and writers with explicit continuation state, memory and descriptor adapters, limits, mirrors, and exact or bulk transfers. |
| [effect/stream/offset](effect/stream/offset.md) | 12 | Positional byte writers, signed cursor movement and streaming at a base offset. |
| [effect/stream/section](effect/stream/section.md) | 14 | Positional byte sources, immutable bounded sections, signed seeks and sequential reader adapters. |
| [effect/syslog](effect/syslog.md) | 38 | RFC 3164 and RFC 5424 syslog message formatting, facility/severity priorities, effect/log sink bridge, and UDP/TCP network writers. |
| [effect/tar](effect/tar.md) | 14 | Incremental streaming tar reader and writer over `effect/stream` (`ByteReader r` and `ByteWriter r`), providing streaming reader and `NewWriter` so archives larger than memory stream entry by entry. |
| [effect/test](effect/test.md) | 24 | A subprocess-based test runner and named test-result/report vocabulary. |
| [effect/test/fs](effect/test/fs.md) | 33 | Immutable in-memory MapFs with synthesized directories, path validation, globbing, subtrees and filesystem conformance checks. |
| [effect/test/io](effect/test/io.md) | 13 | Stream fault-injection, logging and conformance-testing adapters over effect/stream. |
| [effect/test/mutate](effect/test/mutate.md) | 32 | Pure native plugins over checked Core, with defining identities and carrier-specific evidence. |
| [effect/test/property](effect/test/property.md) | 65 | Choice-stream property testing, type-directed value perturbation, algebraic law checking, and native-speed state-machine simulation with automatic integrated shrinking. |
| [effect/test/quick](effect/test/quick.md) | 23 | Deterministic property-based testing engine with Arbitrary instances over data/rand. |
| [effect/text-proto](effect/text-proto.md) | 22 | Streaming text-protocol reader, writer, and connection over `effect/stream` and `effect/net` (text-protocol `Reader`, `Writer`, and `Conn`). |
| [effect/throw](effect/throw.md) | 27 | Typed short-circuiting algebraic error effect (Throw e) with cross-call cooperative bubbling, throw, catch, and try-throw. |
| [effect/time](effect/time.md) | 15 | Typed readers for the system and monotonic clocks. |
| [effect/time/zone](effect/time/zone.md) | 15 | The system time zone database and the current system zone. |
| [effect/tls](effect/tls.md) | 18 | Effectful TLS 1.3 client and server connections over effect/net sockets with OS entropy and clock-checked certificate verification. |
| [effect/trace](effect/trace.md) | 6 | Scoped tracing/span vocabulary and context propagation tied to the runtime identity. |
| [effect/user](effect/user.md) | 11 | Operating-system user and group lookups (current user, by name/UID/GID, supplementary group IDs) over prim/sys and effect/process. |
| [effect/uuid](effect/uuid.md) | 5 | Secure UUID generation with explicit serialized version 7 ownership. |
| [effect/watch](effect/watch.md) | 28 | Watchman-class native file watching for Cinch. |
| [effect/zip](effect/zip.md) | 13 | Streaming Zip writer over `effect/stream/ByteWriter r` and positional Zip reader over `effect/stream/section/ByteReaderAt r` (streaming archive `NewWriter` / `NewReader`), enabling entry-at-a-time writing and random-access extraction without loading an entire archive into memory. |

## engine

| Module | Exports | Purpose |
| --- | --- | --- |
| [engine/audit](engine/audit.md) | 93 | Pure-Cinch LLVM IR hot-loop, cold-path outlining, and native Mach-O/ELF machine-code register-spill auditor. |
| [engine/mem/arena](engine/mem/arena.md) | 12 | Pre-allocated DMA-backed per-operation bump arena (`BumpArena`). |
| [engine/mem/dma-pool](engine/mem/dma-pool.md) | 22 | 4 KiB page-aligned DMA buffer pool with `%1` linear buffer ownership, zero-copy headroom/body/tailroom slice splitting, and `io_uring` `IORING_REGISTER_PBUF_RING` descriptor table export. |
| [engine/mem/slab](engine/mem/slab.md) | 25 | Zero-allocation generational slab allocators for the Cinch engine. |
| [engine/mem/slab/spec](engine/mem/slab/spec.md) | 17 | Compile-time formal TLA+-style model M1 (`SlabMachine`) for the generational slab allocator (`engine/mem/slab`). |
| [engine/reactor](engine/reactor.md) | 58 | Target-selected reactor facade (`engine/reactor`). |
| [engine/reactor/darwin](engine/reactor/darwin.md) | 61 | Live macOS `kqueue`, `writev`, `sendfile`, and `F_NOCACHE` reactor backend for the Cinch high-performance engine. |
| [engine/reactor/linux](engine/reactor/linux.md) | 63 | High-throughput Linux `io_uring` reactor backend (`engine/reactor/linux`). |
| [engine/reactor/spec](engine/reactor/spec.md) | 23 | Compile-time TLA+-style explicit-state verification of DMA buffer ownership across the Linux `io_uring` submission, async cancellation, completion, and reap lifecycle. |
| [engine/ring/disruptor](engine/ring/disruptor.md) | 32 | Lock-free LMAX Disruptor ring buffer supporting both Single-Producer and Multi-Producer modes, linear `%1` `ClaimToken` publish obligations, `SequenceBarrier` gating cursors, and pluggable `WaitStrategy` (including SeqCst Dekker `AdaptivePark`). |
| [engine/ring/shm](engine/ring/shm.md) | 15 | Shared-memory (`mmap`) zero-copy IPC SPSC ring buffer with a versioned, magic-tagged, cache-line-isolated header (`SHM_MAGIC = 0x43494E434852494E` `"CINCHRIN"`, `version = 1`). |
| [engine/ring/spec](engine/ring/spec.md) | 14 | Compile-time TLA+-style explicit-state model of the bounded (`cap = 4`) SPSC + LMAX Disruptor ring protocol with: |
| [engine/ring/spsc](engine/ring/spsc.md) | 41 | Lock-free, cache-line-isolated SPSC ring buffer and `C x (C - 1)` CoreMesh over 64-byte `MsgEnvelope` slots in page/DMA-aligned memory. |
| [engine/runtime](engine/runtime.md) | 78 | Share-nothing pinned worker runtime loop (`engine/runtime`) for the Cinch high-throughput engine. |
| [engine/security/dos](engine/security/dos.md) | 101 | Comprehensive, tunable, `#[no-alloc]` DoS Defense & Resource-Governance Shield (`engine/security/dos`) protecting L4/L7 servers against: |
| [engine/sim](engine/sim.md) | 58 | Single-threaded Deterministic Simulation Testing (DST) engine implementing the exact `engine/types` capability interface (`ReactorOps`, `ClockOps`, `EntropyOps`). |
| [engine/sim/faults](engine/sim/faults.md) | 22 | Fault-injection configuration, presets, asymmetric network partition helpers, and seedable deterministic PRNG for the Cinch single-threaded Deterministic Simulation Testing (DST) engine (`engine/sim`). |
| [engine/simd/crc32c](engine/simd/crc32c.md) | 7 | Zero-allocation (`#[no-alloc]`) hardware-accelerated Castagnoli CRC32C (RFC 3720, reflected polynomial `0x82F63B78`) built over LRAT-verified `prim/simd-ext/hw-crc32c-u64`, `hw-crc32c-u32`, and `hw-crc32c-u8`. |
| [engine/simd/mask](engine/simd/mask.md) | 5 | Zero-allocation (`#[no-alloc]`) 128-bit SIMD WebSocket (RFC 6455) in-place payload masking kernels over both `Bytes` buffers and raw DMA slabs. |
| [engine/simd/scan](engine/simd/scan.md) | 15 | Zero-allocation (`#[no-alloc]`) 128-bit SIMD byte, CRLF, RFC 9110 HTTP token / field-value, and ASCII case-insensitive scanning kernels. |
| [engine/timer](engine/timer.md) | 21 | O(1) 4-level hierarchical hashed timer wheel (`Wheel`) and cached 1-second RFC 9110 HTTP `Date:` formatter (`CoarseClockCache`). |
| [engine/timer/spec](engine/timer/spec.md) | 16 | Formal Model M4 (`TimerWheelMachine`) for `engine/timer`. |
| [engine/types](engine/types.md) | 118 | Frozen, unboxed core contract types for the Cinch high-performance engine. |

## foreign

| Module | Exports | Purpose |
| --- | --- | --- |
| [foreign/managed](foreign/managed.md) | 11 | Reference-counted handles for external memory, whose reclaimer runs when the last reference drops. |
| [foreign/ptr](foreign/ptr.md) | 2 | Zero-cost aliases for raw and managed external pointers. |

## image

| Module | Exports | Purpose |
| --- | --- | --- |
| [image/color](image/color.md) | 58 | Color representations, conversion models and immutable palettes with first-nearest lookup. |
| [image/color/palette](image/color/palette.md) | 2 | Immutable factories for the ordered 256-color Plan 9 and 216-color WebSafe palettes. |
| [image/decode](image/decode.md) | 20 | Format-sniffing image decoder and extensible format registry (image decoding, `image.DecodeConfig`, and `image.RegisterFormat`). |
| [image/draw](image/draw.md) | 7 | Composite rasters with Src and Over, masks and uniform colors, and dither onto palettes, with a vector Over kernel. |
| [image/geometry](image/geometry.md) | 42 | Signed 2D points, half-open rectangles, sub-raster clipping, and alpha-mask helpers with standard 2D image geometry contracts. |
| [image/gif](image/gif.md) | 29 | Decode and encode GIF images and animations: palettes, transparency, delays, disposal, looping and interlace. |
| [image/jpeg](image/jpeg.md) | 37 | Baseline and progressive JPEG decoding to YCbCr, gray, RGB or CMYK planes, and baseline encoding, with vector IDCT, FDCT, Huffman and colour kernels. |
| [image/png](image/png.md) | 24 | PNG decoding of every color type, depth and interlace method with SIMD scanline reconstruction, and PNG encoding. |
| [image/raster](image/raster.md) | 13 | Gray, gray-alpha, RGB, RGBA and paletted rasters at eight and sixteen bits with pixel access and RGBA conversion. |

## meta

| Module | Exports | Purpose |
| --- | --- | --- |
| [meta/ast](meta/ast.md) | 0 | Builders for the syntax a deriver assembles. |
| [meta/attr](meta/attr.md) | 4 | Zero-keyword typed attributes as sealed `Table Closed (Attached a)` values with target validation (`AttrTarget`) and optional record defaults (`attr-defaults`). |
| [meta/attr/json](meta/attr/json.md) | 6 | The `#[json(...)]` attribute: the options of the ToJSON and FromJSON derivers. |
| [meta/codemod](meta/codemod.md) | 19 | The contract for codemod plugins: syntax nodes in, edits out. |
| [meta/compiler](meta/compiler.md) | 9 | Row builders for the writable `compiler/*` sinks, so a rule writes `diag/warning` instead of spelling the eight columns of a diagnostic row. |
| [meta/derive](meta/derive.md) | 4 | Queries a deriver asks about the fields and constructors of a type. |
| [meta/derive/convert](meta/derive/convert.md) | 0 | The visibility- and refinement-aware deriver behind `#[derive(Convert)]` and `deriving (Convert)`. |
| [meta/derive/eq](meta/derive/eq.md) | 0 | The deriver behind `deriving (Eq)`. |
| [meta/derive/finite](meta/derive/finite.md) | 0 | The deriver behind `deriving (Finite)`. |
| [meta/derive/from-json](meta/derive/from-json.md) | 0 | The deriver behind `deriving (FromJSON)`. |
| [meta/derive/generic](meta/derive/generic.md) | 0 | The deriver behind `deriving (Generic)`. |
| [meta/derive/json-layout](meta/derive/json-layout.md) | 3 | How the ToJSON and FromJSON derivers lay out constructors under the `#[json(...)]` options. |
| [meta/derive/show](meta/derive/show.md) | 0 | The deriver behind `deriving (Show)`. |
| [meta/derive/to-json](meta/derive/to-json.md) | 0 | The deriver behind `deriving (ToJSON)`. |
| [meta/lint/arch](meta/lint/arch.md) | 5 | meta/lint/arch: standard architectural (arch/) diagnostic builders for project-local lint-rules/.cinch and meta lint rules (design/lint-and-deslop.md §4). |
| [meta/lint/hlint](meta/lint/hlint.md) | 2 | meta/lint/hlint: standard equational & structural idiom (idiom/) diagnostic builders (design/hlint-catalog.md). |
| [meta/lint/perf](meta/lint/perf.md) | 5 | meta/lint/perf: standard runtime-hazard (perf/, sql/, test/) diagnostic builders for lint-rules/.cinch (design/lint-and-deslop.md §5). |
| [meta/lint/slop](meta/lint/slop.md) | 5 | meta/lint/slop: standard AI-slop & verification integrity (slop/) diagnostic builders (design/lint-and-deslop.md §6). |
| [meta/tables](meta/tables.md) | 22 | First-class `Table Closed` compiler reflection tables (`modules`, `types`, `fields`, `ctors`, `functions`, `calls`), `Table Open` compiler sinks (`diagnostics`, `value-decls`, `instance-decls`), and declarative `foreign-key` referential integrity checks. |
| [meta/trace-registry](meta/trace-registry.md) | 0 | A rule that builds a typed trace registry from the codec instances a module declares. |

## net

| Module | Exports | Purpose |
| --- | --- | --- |
| [net/aeron/protocol](net/aeron/protocol.md) | 63 | Zero-allocation (`#[no-alloc]`) Aeron-inspired binary wire framing over raw DMA buffers (`net/aeron/protocol`). |
| [net/aeron/spec](net/aeron/spec.md) | 19 | Compile-time TLA+-style explicit-state model of Aeron's 3-partition rotating term buffer, Status-Message receiver flow control, NAK gap retransmission, and abstract reliable-log refinement (`net/aeron/spec`). |
| [net/aeron/transport](net/aeron/transport.md) | 78 | Zero-allocation (`#[no-alloc]`) reliable NAK-based UDP term-buffer transport and lock-free local-host Disruptor IPC bridge (`net/aeron/transport`). |
| [net/http/client](net/http/client.md) | 146 | Unified Multi-Protocol High-Throughput HTTP Client (`net/http/client`) mirroring `net/http/server`, combining HTTP/1.1 keep-alive pooling, HTTP/2 client multiplexing, HTTP/3 (QUIC + RFC 9297 H3 Datagrams), RFC 6455 WebSocket client handshake & SIMD masked frames, bounded DMA `Alt-Svc` H3 discovery caching, and defense-in-depth policy enforcement (`net/http/client/policy`: SSRF CIDR guard, RFC 9110 redirects with cross-origin credential stripping & downgrade rejection, idempotent-only retries, phase timeout budgets, and decompression bounds). |
| [net/http/client/compat](net/http/client/compat.md) | 4 | Tier-2 Client Compatibility Adapter (`net/http/client/compat`) bridging ergonomic `effect/http` (`Request` / `Response`) and `text/http` (`WireResponse`) values onto the zero-copy `net/http/v1/conn` and `net/http/v1/parser` DMA pipelines. |
| [net/http/client/policy](net/http/client/policy.md) | 77 | Defense-in-depth, zero-allocation-capable HTTP client security & resilience policy module (`net/http/client/policy`) with machine-checked `by bv_decide` LRAT `KernelCert` proofs. |
| [net/http/client/spec](net/http/client/spec.md) | 29 | Compile-time TLA+-style explicit-state model of the end-to-end HTTP client lifecycle across protocol selection (`H1` / `H2` / `H3`), bounded connection-pool slot ownership, wire transmission, HTTP/1.1 anti-smuggling response parsing, redirects (cross-origin credential stripping & HTTPS->HTTP downgrade rejection), safe retries (idempotent or pre-write only), phase deadlines / timeouts, absorbing terminal states, request termination liveness, and stuttering refinement onto `AbstractHttpExchange` (`net/http/client/spec`). |
| [net/http/compat](net/http/compat.md) | 7 | Tier-2 Compatibility Adapter (`net/http/compat`) bridging ergonomic `effect/http/server` / `text/http` (`WireRequest` -> `WireResponse`) handler functions onto the zero-copy `net/http/server` engine. |
| [net/http/grpc](net/http/grpc.md) | 114 | Zero-Copy, Zero-Allocation (`#[no-alloc]`) gRPC over HTTP/2 Wire Protocol (`PROTOCOL-HTTP2.md`) layered cleanly on net/http/v2. |
| [net/http/hpack/codec](net/http/hpack/codec.md) | 72 | RFC 7541 Zero-Allocation HPACK Header Compression Codec. |
| [net/http/hpack/huffman](net/http/hpack/huffman.md) | 19 | RFC 7541 Appendix B Canonical Huffman Codec & 2-Level 4-Bit Nibble DFA Decoder. |
| [net/http/hpack/static-table](net/http/hpack/static-table.md) | 17 | RFC 7541 Appendix A 61-entry HPACK Static Table with O(1) `#[no-alloc]` mapping to/from `net/http/types/known-header`, zero-allocation DMA serialization of static header names and values, fast exact `(name, value)` matching for common pseudo-headers and `accept-encoding`, and high-entropy sensitive header classification (`Authorization`, `Cookie`, `Set-Cookie`, `Proxy-Authorization`). |
| [net/http/priority](net/http/priority.md) | 19 | RFC 9218 Extensible Prioritization Scheme for HTTP (`StreamPriority`, `#[no-alloc]` Structured Fields `Priority` header parser, and O(1) DMA-backed 8-bucket intrusive ring `Scheduler`). |
| [net/http/proxy/forward](net/http/proxy/forward.md) | 43 | Zero-allocation (`#[no-alloc]`) L7 HTTP/1.1 Streaming Reverse Proxy Forwarder & L4 Zero-Copy Passthrough (`io_uring` `SPLICE` pair builder + portable/macOS DMA bidirectional relay with `SHUT_WR` half-close propagation and high/low watermark backpressure). |
| [net/http/proxy/maglev](net/http/proxy/maglev.md) | 39 | Zero-allocation (`#[no-alloc]`) Google Maglev Consistent Hashing engine with weighted backend support, bitmap health masking / deterministic skip-unhealthy fallback probing, and lock-free epoch-swapped double-buffered table publication (`EpochRouter`). |
| [net/http/proxy/pool](net/http/proxy/pool.md) | 50 | Zero-allocation (`#[no-alloc]`) per-core upstream connection pool, EWMA latency tracker, sliding-window circuit breaker (`Closed` / `Open` / `HalfOpen`), and Power-of-Two-Choices (P2C) + Maglev hybrid selector. |
| [net/http/proxy/spec](net/http/proxy/spec.md) | 21 | Compile-time TLA+-style explicit-state model of `net/http/proxy/pool`'s bounded keep-alive connection pool and 3-state circuit breaker (`CbClosed` / `CbOpen` / `CbHalfOpen`) (`net/http/proxy/spec`). |
| [net/http/qpack/codec](net/http/qpack/codec.md) | 78 | * Prefixed integers * Self-contained RFC 7541/9204 Huffman encoder + 256-state 4-bit nibble DFA decoder with strict EOS and trailing-padding validation * Field Section Prefix: Required Insert Count wraparound + Sign/Delta Base * Zero-HOL fast path (`max_table_cap == 0`, `0x00 0x00` prefix, `blocked_streams == 0`, never-indexed `N=1` protection for sensitive headers) * Bounded DMA-backed ring-buffer `DynamicTable` with full RFC 9204 §3.2, §4.3, §4.4, §4.5 encoder/decoder stream instructions and relative + post-base indexing. |
| [net/http/qpack/static-table](net/http/qpack/static-table.md) | 21 | Complete RFC 9204 Appendix A QPACK 99-entry static table (0-indexed: 0..98) with O(1) `#[no-alloc]` bidirectional `net/http/types/known-header` mapping, zero-copy DMA name/value writers, and exact `(name + value)` fast matchers. |
| [net/http/router](net/http/router.md) | 35 | Startup-frozen flat static-hash + cache-line-packed SIMD radix HTTP router. |
| [net/http/server](net/http/server.md) | 96 | Unified Multi-Protocol High-Throughput Server Facade (`net/http/server`) combining HTTP/1.1, HTTP/2 (H2C + TLS ALPN), HTTP/3 (QUIC + RFC 9297 H3 Datagrams), TLS 1.3 (`net/tls/fast` / `net/tls/ktls`), WebSockets (RFC 6455 HTTP/1.1 Upgrade + RFC 8441 H2/H3 Extended CONNECT + `net/http/web-socket/hub`), Static File Serving (`net/http/static` + Darwin `sendfile(2)`), and gRPC (`net/http/grpc`) on a SINGLE TCP+UDP port with a `#[no-alloc]` Tier-1 hot path. |
| [net/http/static](net/http/static.md) | 81 | High-speed static file serving engine (`net/http/static`) with strict lexical path confinement, `#[no-alloc]` MIME detection, pre-compressed variant negotiation (`.zst` > `.br` > `.gz` > identity), deterministic zero-alloc `ETag` + `If-None-Match` (`304 Not Modified`), RFC 9110 `Range` (`206 Partial Content` / `416 Range Not Satisfiable`), a flat DMA-backed per-core FD + stat + ETag + MIME LRU cache with TTL refresh and clean FD eviction, zero-alloc DMA header serialization, and zero-copy Darwin `sendfile(2)` delivery. |
| [net/http/types](net/http/types.md) | 137 | Unified H2O-style canonical HTTP/1.1 + HTTP/2 + HTTP/3 types, O(1) 61-header lookup tables with exact RFC 7541 (HPACK) & RFC 9204 (QPACK) static table indices, zero-copy `#[repr(C, value)]` POD request/header views, and a compile-time `%1` linear `ResponseWriter` state machine. |
| [net/http/uring](net/http/uring.md) | 12 | A share-nothing HTTP/1.1 server worker over Linux io_uring. |
| [net/http/v1/conn](net/http/v1/conn.md) | 128 | Zero-allocation (`#[no-alloc]`) HTTP/1.1 connection state machine, pipelined keep-alive / `Expect: 100-continue` / `Upgrade` handler, and coalesced DMA + `iovec` scatter-gather response serializer. |
| [net/http/v1/parser](net/http/v1/parser.md) | 85 | Zero-allocation (`#[no-alloc]`) incremental SIMD HTTP/1.1 request-line, header-block, chunked transfer-coding, and trailer parser compliant with RFC 9112 with strict anti-request-smuggling enforcement. |
| [net/http/v1/spec](net/http/v1/spec.md) | 20 | Compile-time TLA+-style explicit-state model of the RFC 9112 HTTP/1.1 connection state machine, request-smuggling impossibility, FIFO pipelining, body framing consistency, absorbing error / closed states, response liveness, and abstract request-response pipe stuttering refinement (`net/http/v1/spec`). |
| [net/http/v2/conn](net/http/v2/conn.md) | 60 | RFC 9113 Zero-Allocation HTTP/2 Server & Client Multiplexing Connection Engine. |
| [net/http/v2/frame](net/http/v2/frame.md) | 77 | RFC 9113 HTTP/2 Binary Framing Layer (`#[no-alloc]`). |
| [net/http/v2/spec](net/http/v2/spec.md) | 30 | Compile-time TLA+-style explicit-state model of RFC 9113 HTTP/2 multiplexing, strict `CONTINUATION` locking, flow-control window safety, monotonic stream-IDs (no closed-stream reopen), CVE-2023-44487 Rapid-Reset flood defense, absorbing `GOAWAY`/`Closed` states, stream completion liveness, and abstract multiplexed HTTP refinement (`net/http/v2/spec`). |
| [net/http/v2/stream](net/http/v2/stream.md) | 65 | RFC 9113 §5.1 Flat DMA-Backed HTTP/2 Stream Table & Flow-Control Engine. |
| [net/http/v3/conn](net/http/v3/conn.md) | 86 | Zero-allocation (`#[no-alloc]` steady-state) RFC 9114 HTTP/3 connection engine (`H3Conn`) layered cleanly over `net/quic/conn` + `net/http/qpack/codec` + `net/http/priority` + `net/http/v3/frame` (`net/http/v3/conn`). |
| [net/http/v3/frame](net/http/v3/frame.md) | 72 | Zero-allocation (`#[no-alloc]`) RFC 9114 HTTP/3 frame & unidirectional stream header codecs, RFC 9218 `PRIORITY_UPDATE`, RFC 9297 HTTP/3 Datagram quarter-stream-id varint prefix codec, and `Alt-Svc` formatter over `net/quic/varint` and raw DMA buffers (`net/http/v3/frame`). |
| [net/http/v3/spec](net/http/v3/spec.md) | 27 | Compile-time TLA+-style explicit-state model of RFC 9114 HTTP/3 critical unidirectional streams, `SETTINGS`-first control-stream discipline, QPACK zero-HOL invariant, critical-stream closure error handling, monotonic request-stream acceptance with `GOAWAY` drain, absorbing `H3Error`/`Closed` states, request completion liveness, and stuttering refinement onto `AbstractMultiplexedHttp` (`net/http/v3/spec`). |
| [net/http/web-socket/frame](net/http/web-socket/frame.md) | 64 | Zero-allocation (`#[no-alloc]`) RFC 6455 / RFC 8441 WebSocket handshake, incremental frame parser, in-place 128-bit SIMD unmasking, strict streaming UTF-8 validator, and zero-copy headroom frame encoder. |
| [net/http/web-socket/hub](net/http/web-socket/hub.md) | 32 | Zero-allocation (`#[no-alloc]`) share-nothing per-core WebSocket Topic Pub/Sub Hub (`Hub`) with intrusive O(1) subscribe/unsubscribe, O(K) local fanout, lock-free cross-core `engine/ring/spsc` (`CoreMesh`) broadcast, and automatic `Ping`/`Pong` and `Close` control-frame echo helpers. |
| [net/http/web-socket/spec](net/http/web-socket/spec.md) | 23 | Compile-time TLA+-style explicit-state model of RFC 6455 / RFC 8441 WebSocket connection lifecycle, fragmented message ordering, interleaved control-frame admissibility, masking/UTF-8 protocol-error rejection, close-handshake absorption, and abstract channel refinement (`net/http/web-socket/spec`). |
| [net/quic/ack-map](net/quic/ack-map.md) | 18 | Zero-allocation 256-bit sliding-window QUIC receive packet-number tracker (`AckMap`) and RFC 9000 Section 19.3 ACK range extractor. |
| [net/quic/bbr](net/quic/bbr.md) | 57 | Zero-allocation **BBRv2** (`State`) and **CUBIC** (RFC 9438 + HyStart++, `CubicState`) QUIC congestion controllers. |
| [net/quic/conn](net/quic/conn.md) | 75 | Zero-allocation (`#[no-alloc]` steady-state) RFC 9000 / RFC 9001 / RFC 9002 / RFC 9221 QUIC v1 connection state machine (`net/quic/conn`). |
| [net/quic/endpoint](net/quic/endpoint.md) | 34 | Zero-allocation (`#[no-alloc]` steady-state) per-core QUIC `Endpoint`, flat DMA DCID hash-table demultiplexer, core-routable SCID allocator, Stateless Retry generator/validator, `UDP_GSO` burst packetizer, and `engine/sim` UDP driver (`net/quic/endpoint`). |
| [net/quic/frame](net/quic/frame.md) | 64 | Zero-allocation RFC 9000 §19 & RFC 9221 QUIC frame codec (`net/quic/frame`). |
| [net/quic/pacer](net/quic/pacer.md) | 15 | Zero-allocation token-bucket & `SO_TXTIME` (EDT) QUIC packet pacer (`State`) with `UDP_GSO` burst coalescing. |
| [net/quic/packet](net/quic/packet.md) | 33 | Zero-allocation RFC 9000 / RFC 9001 QUIC Packet Header Codec, Packet Number Encoding/Reconstruction, In-Place Header & Packet Protection, and Retry Integrity Tag (`net/quic/packet`). |
| [net/quic/recovery](net/quic/recovery.md) | 65 | RFC 9002 QUIC Loss Detection, RTT Estimation, and power-of-two DMA-backed `SentPacketRing` (fixed 48-byte stride `SentPacketEntry`). |
| [net/quic/spec](net/quic/spec.md) | 32 | Compile-time TLA+-style explicit-state model of the RFC 9000 / RFC 9001 / RFC 9002 QUIC connection state machine, strict 3x anti-amplification enforcement, NAT connection migration (`PATH_CHALLENGE` / `PATH_RESPONSE`), out-of-order stream reassembly with packet loss & retransmission, draining/closed absorption, and abstract ordered byte-stream refinement (`net/quic/spec`). |
| [net/quic/stream](net/quic/stream.md) | 83 | Zero-allocation (`#[no-alloc]`) DMA-backed QUIC RFC 9000 §2-§4 bidirectional & unidirectional stream manager (`net/quic/stream`). |
| [net/quic/types](net/quic/types.md) | 97 | Frozen, unboxed QUIC RFC 9000 / RFC 9001 / RFC 9369 core types (`net/quic/types`). |
| [net/quic/varint](net/quic/varint.md) | 10 | Zero-allocation RFC 9000 section 16 variable-length integer codec (`net/quic/varint`). |
| [net/tls/fast](net/tls/fast.md) | 82 | Zero-copy, in-place TLS 1.3 AEAD record layer over DMA buffers (`net/tls/fast`). |
| [net/tls/fast/spec](net/tls/fast/spec.md) | 46 | Compile-time TLA+-style explicit-state model of the TLS 1.3 server handshake, key-level monotonicity, 0-RTT anti-replay guard, fatal alert absorption, and abstract secure-channel refinement (`net/tls/fast/spec`). |
| [net/tls/ktls](net/tls/ktls.md) | 24 | Linux kernel TLS (`kTLS`) socket offload helper (`net/tls/ktls`). |
| [net/tls/quic-bridge](net/tls/quic-bridge.md) | 22 | RFC 9001 QUIC-TLS cryptographic bridge, RFC 9000/9221 transport parameter codec, and zero-allocation 0-RTT anti-replay rotating Bloom filter (`net/tls/quic-bridge`). |

## store

| Module | Exports | Purpose |
| --- | --- | --- |
| [store/kv/engine](store/kv/engine.md) | 63 | Zero-allocation (`#[no-alloc]` hot-path) Core-Sharded SwissTable + Slab Key-Value Engine (`store/kv/engine`) with integrated hierarchical `engine/timer/timer-wheel` TTL expiration and optional `store/wal/engine` binary AOF durability & crash recovery. |
| [store/kv/resp](store/kv/resp.md) | 110 | Zero-allocation (`#[no-alloc]`) SIMD pipelined RESP2 & RESP3 protocol parser and coalesced DMA response encoder for the Cinch High-Throughput KV Engine (`store/kv/resp`). |
| [store/kv/server](store/kv/server.md) | 33 | Share-nothing multi-core RESP2/RESP3 KV Server (`store/kv/server`) combining `store/kv/engine` (`Shard`), `store/kv/resp` (SIMD zero-alloc pipelined RESP parser/encoder), `engine/ring/spsc` (`CoreMesh`), and `engine/reactor/darwin` (live macOS loopback TCP). |
| [store/kv/spec](store/kv/spec.md) | 21 | Formal Model M11 (`KvMeshMachine`) and abstract reference specification (`AbstractAtomicKv`) proving cross-core **linearizability** of share-nothing SPSC key-partitioned KV routing (`store/kv/spec`). |
| [store/lsm/bloom](store/lsm/bloom.md) | 27 | Zero-allocation (`#[no-alloc]`) 512-bit (64-byte) cache-line-aligned Blocked Bloom Filter (`store/lsm/bloom`) for the Cinch LSM storage engine. |
| [store/lsm/buffer-pool](store/lsm/buffer-pool.md) | 66 | Zero-allocation (`#[no-alloc]`) S3-FIFO `O_DIRECT` 4 KiB Page Buffer Pool and Prefix-Compressed SSTable 4 KiB Block Codec (`store/lsm/buffer-pool`). |
| [store/lsm/compaction](store/lsm/compaction.md) | 99 | SSTable 4 KiB-aligned on-disk format, durable double-buffered `VersionManifest`, MemTable-to-L0 flush (`from-lsm-flush-memtable`), and leveled K-way merge compaction (`Planner`, `Runner`, `compact-tables`) for the Cinch NVMe-native LSM storage engine (`store/lsm/compaction`). |
| [store/lsm/engine](store/lsm/engine.md) | 51 | Full NVMe-Native LSM Storage Engine (`store/lsm/engine`) combining `store/wal/engine`, a 4 KiB-aligned hash-chained Castagnoli CRC32C group-commit write-ahead log that commits before every MemTable mutation. |
| [store/lsm/mem-table](store/lsm/mem-table.md) | 43 | Zero-allocation (`#[no-alloc]` hot-path) 4 KiB-aligned DMA-backed ordered MemTable (`store/lsm/mem-table`) for the Cinch NVMe-native LSM storage engine. |
| [store/wal/engine](store/wal/engine.md) | 31 | Zero-allocation (`#[no-alloc]` hot-path) 4 KiB-aligned `O_DIRECT` / `F_NOCACHE` Group-Commit Write-Ahead Log engine (`store/wal/engine`). |
| [store/wal/format](store/wal/format.md) | 42 | Zero-allocation (`#[no-alloc]`) 4 KiB-aligned on-disk Write-Ahead Log (WAL) format with hash-chained, hardware-accelerated LRAT-verified Castagnoli CRC32C integrity protection (`store/wal/format`). |
| [store/wal/spec](store/wal/spec.md) | 22 | Compile-time formal TLA+-style model M10 (`WalMachine`) and abstract specification (`AbstractDurableLog`) for the 4 KiB-aligned group-commit WAL (`store/wal/engine`). |

## stream

| Module | Exports | Purpose |
| --- | --- | --- |
| [stream/fold](stream/fold.md) | 10 | Consume a list, producer or state machine one item at a time, with early exit. |
| [stream/log/broker](stream/log/broker.md) | 85 | Share-Nothing Partitioned Streaming Broker (`stream/log/broker`) built over `stream/log/partition`, `store/wal/engine`, `engine/ring/spsc` (`CoreMesh`), and `engine/simd/crc32c`. |
| [stream/log/partition](stream/log/partition.md) | 60 | Zero-allocation (`#[no-alloc]` hot-path) Append-Only Partition Log (`stream/log/partition`) backed by `store/wal/engine` and a flat 4 KiB-aligned DMA `SparseIndex`. |

## prim

| Module | Exports | Purpose |
| --- | --- | --- |
| [prim/atomic](prim/atomic.md) | 38 | Inline LLVM atomic operations, memory fences, CPU spin-wait hints, cache prefetch instructions, and raw DMA/shared-memory loads and stores over raw 64-bit byte addresses. |
| [prim/machine](prim/machine.md) | 356 | Leaf inline-LLVM scalar machine primitives (fixed-width wrapping/saturating/overflow/bitwise/shift/rotate/bitscan/comparison/conversion operations and word-size bridges), re-exported through data/machine and shared directly by data/char, data/bytes, and data/string. |
| [prim/rel](prim/rel.md) | 85 | Compiler-internal relational representations, static index probes, and fixed-point solver primitives backing data/table, data/query, and meta/attr. |
| [prim/simd-ext](prim/simd-ext.md) | 7 | Extended 128-bit SIMD byte-shuffle, bitwise lane, and hardware Castagnoli CRC32C primitives. |
| [prim/sys](prim/sys.md) | 18 | The syscall layer for the compile target under one name: conditional imports and re-exports select prim/sys/darwin on a Darwin target, prim/sys/linux on a Linux target, and the portable floor everywhere else, so a caller imports one module and never names an operating system. |
| [prim/sys/bsd](prim/sys/bsd.md) | 18 | Direct inline-assembly syscalls for FreeBSD, NetBSD, and DragonFlyBSD (`freebsd`, `netbsd`, `dragonfly`). |
| [prim/sys/darwin](prim/sys/darwin.md) | 19 | The Darwin half of the syscall layer: libSystem calls bound with foreign import ccall (open, read, write, close, lseek, fstat, mkdir, unlink, rename, fsync, getpid), with the -1 result mapped to a named error read from the thread error slot. |
| [prim/sys/io](prim/sys/io.md) | 157 | Target-selected OS I/O syscall facade. |
| [prim/sys/io/darwin](prim/sys/io/darwin.md) | 80 | High-throughput Darwin OS I/O bindings over `libSystem`. |
| [prim/sys/io/linux](prim/sys/io/linux.md) | 157 | High-throughput Linux OS I/O syscalls, in Cinch, on the `syscall` / `svc #0` instructions. |
| [prim/sys/io/portable](prim/sys/io/portable.md) | 59 | Portable fallback for `prim/sys/io` on targets without a native Linux or Darwin syscall backend (e.g. |
| [prim/sys/io/posix](prim/sys/io/posix.md) | 74 | POSIX OS I/O bindings over libc for BSDs, illumos, Solaris, and AIX (`freebsd`, `openbsd`, `netbsd`, `dragonfly`, `illumos`, `solaris`, `aix`). |
| [prim/sys/linux](prim/sys/linux.md) | 18 | The Linux half of the syscall layer: prim bodies that issue syscall with the pinned number per architecture (x86_64 and aarch64), with the kernel negative result mapped to the same named errors as the Darwin module. |
| [prim/sys/portable](prim/sys/portable.md) | 11 | The floor under prim/sys: the same entry names and the same named errors as the real backends, with every entry point answering Err IoError. It is what a target with no backend yet gets, and it keeps the prelude surface from being empty there. |
| [prim/sys/posix](prim/sys/posix.md) | 19 | POSIX libc filesystem calls for BSDs, illumos, Solaris, and AIX. |
| [prim/sys/windows](prim/sys/windows.md) | 19 | Windows UCRT/MSVCRT filesystem calls, in Cinch. |
| [prim/wide](prim/wide.md) | 81 | Leaf inline-LLVM 128-bit SIMD lane primitives and target-guarded hardware AES/CLMUL instructions (AES-NI, ARMv8 AES, PCLMULQDQ, PMULL) with portable fallbacks, re-exported through data/wide and shared directly by data/string. |

# Regeneration and verification

Every module page is generated from checked interfaces and source comments, with clickable type links, cross-module instance indices, and line-numbered source views. Regenerate after changing `packages/stdlib/` with `node website/scripts/generate-library-reference.mjs --compiler /path/to/cinch` and check for drift with `--check`.
