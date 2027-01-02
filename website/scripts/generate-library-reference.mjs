#!/usr/bin/env node
/** Generate the standard library reference from checked interfaces.
 *
 * The module list comes from packages/stdlib/package.toml. One compiler check
 * of a program that imports every module gives a package holding the whole
 * checked closure, and "tooling/bootstrap.sh inspect-package" unpacks it. Names,
 * types and instances come from those interfaces; library-docs.mjs adds comments
 * and source lines. The page of data/list is library/data/list.md.
 *
 * The temporary project and private package store leave repository caches alone.
 * Run: node scripts/generate-library-reference.mjs --compiler /path/to/rust/cinch
 */
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, rmdirSync } from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { ROOT, SITE, filesUnder, readText, readJson, digest, escapeHtml as esc_html, asciiJson, run, which } from './website-tools.mjs';
import * as ctf from './cinch-type-format.mjs';
import { readDocs } from './library-docs.mjs';
import { DESCRIPTIONS } from './library-descriptions.mjs';

const LIBRARY = path.join(ROOT, 'packages/stdlib');
const PACKAGE = path.join(LIBRARY, 'package.toml');
const OUTPUT = path.join(ROOT, 'library');
const DOWNLOADS = path.join(SITE, 'public/reference-sources');
const MANIFEST = path.join(SITE, 'src/data/library-sources.json');
const REDIRECTS = path.join(SITE, 'src/data/stdlib-redirects.json');
const SEARCH_INDEX = path.join(SITE, 'public/stdlib-search-index.json');
const FACADE = 'prelude';
const FAMILIES = [FACADE, 'algebra', 'category', 'relation', 'function', 'consensus', 'crypto', 'data', 'text', 'effect', 'engine', 'foreign', 'image', 'meta', 'net', 'store', 'stream', 'prim'];
const STDLIB_BASE = '/packages/stdlib';
const SEARCH_URL = '/packages/search/';
const BUILTIN_TYPE_LINKS = {
  ...Object.fromEntries(['Int', 'Nat', 'Bool', 'Char', 'Bytes', 'Array', 'Symbol', 'Tensor'].map((name) => [name, `${STDLIB_BASE}/data/${name.toLowerCase()}/`])),
  ...Object.fromEntries(['I8', 'I16', 'I32', 'I64', 'Isize', 'U8', 'U16', 'U32', 'U64', 'Usize', 'F32', 'F64'].map((name) => [name, `${STDLIB_BASE}/data/machine/`])),
  ...Object.fromEntries(['I128', 'U128'].map((name) => [name, `${STDLIB_BASE}/data/wide/`])),
  Unit: '/reference/04-types-and-kinds/', IO: '/reference/09-effects-and-capabilities/', Diverge: '/reference/09-effects-and-capabilities/',
  Mut: '/reference/10-ownership-and-memory/', Ref: '/reference/10-ownership-and-memory/', Async: '/reference/13-concurrency-and-runtime/', Cancel: '/reference/13-concurrency-and-runtime/',
  STM: `${STDLIB_BASE}/effect/stm/`, TVar: `${STDLIB_BASE}/effect/stm/`, MVar: `${STDLIB_BASE}/effect/concurrent/mvar/`, Throw: `${STDLIB_BASE}/effect/throw/`,
};
export function summarize(markdown) {
  const text = markdown.replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replace(/[`*_]/g, '').trim().split(/\s+/).join(' ');
  const summary = /^(.+?[.!?])(?:\s|$)/.exec(text)?.[1] ?? text;
  return [...summary].slice(0, 220).join('').trimEnd() + ([...summary].length > 220 ? '…' : '');
}
/** The package manifest: its name, version and module list. A module is named by
 * its path without ".cinch" unless the entry gives a name. */
function readPackage() {
  const text = readText(PACKAGE), start = text.search(/^modules\s*=/m);
  const field = (source, name) => new RegExp(`\\b${name}\\s*=\\s*"([^"]+)"`).exec(source)?.[1];
  const modules = [...text.slice(start).matchAll(/\{([^{}]*)\}/g)].map(([, entry]) => {
    const file = field(entry, 'path');
    return [field(entry, 'name') ?? file.replace(/\.cinch$/, ''), path.join(LIBRARY, file)];
  });
  assert(start >= 0 && modules.length, `${PACKAGE}: no modules`);
  return { name: field(text.slice(0, start), 'name'), version: field(text.slice(0, start), 'version'), modules };
}
export const sources = () => Object.fromEntries(readPackage().modules.sort(([a], [b]) => (a < b ? -1 : 1)));
export function anchor(kind, name) {
  const prefix = { type: 't', ctor: 'k', class: 'c', method: 'm', value: 'v', instance: 'i' }[kind] ?? 'v';
  if (/^[A-Za-z0-9_-]+$/.test(name)) return `${prefix}-${name}`;
  const dash = name.indexOf('-');
  if (dash >= 0) {
    const head = name.slice(0, dash), tail = name.slice(dash + 1);
    if (/^[A-Za-z0-9_]+$/.test(head) && tail && !/[A-Za-z0-9]/.test(tail)) return `${prefix}-${head}-op-${Buffer.from(tail).toString('hex')}`;
  }
  if (!/[A-Za-z0-9]/.test(name)) return `${prefix}-op-${Buffer.from(name).toString('hex')}`;
  const safe = name.replace(/[^A-Za-z0-9_-]/gu, (character) => `_${Buffer.from(character).toString('hex')}_`).replace(/^_+|_+$/g, '');
  return `${prefix}-${safe}`;
}
function alloc_anchor(used, kind, name) {
  const base = anchor(kind, name);
  let candidate = base, number = 2;
  while (used.has(candidate)) candidate = `${base}-${number++}`;
  used.add(candidate);
  return candidate;
}
const isPublicClass = (item) => Boolean(item.exports?.length) || item.methods.some((method) => method.exports?.length);
const markdown_text = (text) => text.replaceAll('|', '\\|').replaceAll('\n', ' ');
/** An operator is written in parentheses wherever its type follows it. */
export const declared_name = (name) => /^[\p{L}_]/u.test(name) ? name : `(${name})`;
/** Comment prose is Markdown but not HTML, and its headings sit below the page's. */
export function comment_prose(markdown) {
  let fenced = false;
  return markdown.split('\n').map((line) => {
    if (/^\s*```/.test(line)) { fenced = !fenced; return line; }
    if (fenced) return line;
    return line.replace(/^(#{1,3})(?=\s)/, '###$1').split(/(`+[^`]*`+)/).map((part, index) => index % 2 ? part : part.replace(/<(?=[A-Za-z/!?])/g, '&lt;')).join('');
  }).join('\n');
}
export function resolve_symbol_links(markdown, links) {
  return markdown.replace(/\[([^\]]+)\]\(symbol:([^)\s]+)\)/g, (_, label, target) => links[target] ? `[${label}](${links[target]})` : label);
}
/** The compiler's content hash of a source file (64-bit FNV-1a). */
function sourceHash(file) {
  let hash = 0xcbf29ce484222325n;
  for (const byte of readFileSync(file)) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  return String(hash);
}
const interfaceFile = (directory, name) => path.join(directory, name + '.cinchif');
function collect_interfaces(compiler, output, work) {
  const allNames = Object.keys(sources()).filter((name) => name !== FACADE);
  const isSpec = (name) => name.endsWith('/spec') || name === 'data/sql/kernel' || name === 'engine/security/dos';
  const isHeavy = (name) => isSpec(name) || /^(net|store|engine|consensus|stream|crypto)\//.test(name);
  const ordered = [
    ...allNames.filter((name) => !isHeavy(name)),
    ...allNames.filter((name) => isHeavy(name) && !isSpec(name)),
    ...allNames.filter(isSpec),
  ];
  const env = { ...process.env, CINCH_ROOT: ROOT, CINCH_BASE: LIBRARY, CINCH_STORE: path.join(work, 'store'), RUST_MIN_STACK: '268435456' };
  mkdirSync(output, { recursive: true });
  let batchNum = 0;
  while (true) {
    const remaining = ordered.filter((name) => !existsSync(interfaceFile(output, name)));
    if (!remaining.length) break;
    const limit = isSpec(remaining[0]) ? 1 : isHeavy(remaining[0]) ? 2 : 40;
    const batch = [];
    for (const name of remaining) {
      if (batch.length >= limit) break;
      if (batch.length > 0 && (isSpec(name) !== isSpec(batch[0]) || isHeavy(name) !== isHeavy(batch[0]))) break;
      batch.push(name);
    }
    batchNum++;
    const cpkPath = path.join(work, 'build/main.cpk');
    rmSync(cpkPath, { force: true });
    writeFileSync(path.join(work, 'main.cinch'), batch.map((name, index) => `import ${name} as m${index}\n`).join('') + '\nmain: Int\nmain = 0\n');
    console.log(`Checking stdlib batch ${batchNum} (${batch.length} roots, ${remaining.length} remaining of ${allNames.length + 1})`);
    const checked = process.platform === 'linux'
      ? run('bash', ['-c', 'ulimit -s unlimited 2>/dev/null || true; exec "$@"', '--', compiler, 'check', 'main.cinch'], { cwd: work, env })
      : run(compiler, ['check', 'main.cinch'], { cwd: work, env });
    if (checked.status) throw new Error(`The compiler rejected stdlib batch ${batchNum} (${batch[0]}…):\n${checked.stderr}`);
    const unpacked = run('bash', [path.join(ROOT, 'tooling/bootstrap.sh'), 'inspect-package', cpkPath, 'editable', output], { env, stdio: ['ignore', 'ignore', 'pipe'] });
    if (unpacked.status) throw new Error(`Cannot unpack checked interfaces (batch ${batchNum}):\n${unpacked.stderr}`);
  }
}
function load_interfaces(directory) {
  return Object.fromEntries(Object.entries(sources()).map(([name, file]) => {
    assert(existsSync(interfaceFile(directory, name)), `${name}: no checked interface in ${directory}`);
    const iface = readJson(interfaceFile(directory, name));
    assert.equal(iface.source_hash, sourceHash(file), `${name}: the checked interface is for a different source`);
    return [name, iface.exports];
  }));
}
/** The types a page documents. Aliases are listed apart from other types, and an
 * alias that is also a refinement appears in both lists. */
function publicTypes(exports) {
  const types = exports.types.filter((type) => type.kind !== 'signature');
  const named = new Set(types.map((type) => type.name));
  const aliases = (exports.type_aliases ?? []).filter((alias) => !named.has(alias.name));
  return [...types, ...aliases.map((alias) => ({ ...alias, kind: 'type', ctors: [], fields: [], parameters: alias.params.map((name, index) => ({ name, kind: alias.param_kinds[index] })) }))];
}
/** Where each declaration is documented. A type that data/core declares for its
 * home module (List for data/list) links to that home. */
function link_tables(interfaces) {
  const pages = new Map(), symbols = Object.create(null);
  for (const [module, exports] of Object.entries(interfaces)) {
    if (module === FACADE) continue;
    const declare = (identity, id) => { if (!pages.has(identity)) pages.set(identity, new Map()); pages.get(identity).set(module, id); };
    for (const type of publicTypes(exports)) declare(type.identity, anchor('type', type.name));
    for (const item of exports.signatures.filter(isPublicClass)) declare(item.identity, anchor('class', item.name));
    for (const value of exports.values) symbols[value.symbol] ??= `${STDLIB_BASE}/${ctf.split_identity(value.symbol).module}/#${anchor('value', value.name)}`;
  }
  const PRIM_REL_HOMES = { Open: 'data/table', Closed: 'data/table', Equiv: 'data/table', Table: 'data/table', TotalTable: 'data/table', WritableTable: 'data/table', Query: 'data/query', ProofStep: 'data/query', ProofTrace: 'data/query' };
  const links = { ...BUILTIN_TYPE_LINKS }, shared = new Map();
  for (const [identity, modules] of pages) {
    const { module, name } = ctf.split_identity(identity), home = module === 'prim/rel' ? PRIM_REL_HOMES[name] : 'data/' + name.toLowerCase();
    const page = (module === 'data/core' || module === 'prim/rel') && home && modules.has(home) ? home : modules.has(module) ? module : [...modules.keys()][0];
    links[identity] = symbols[identity] = `${STDLIB_BASE}/${page}/#${modules.get(page)}`;
    shared.set(name, [...(shared.get(name) ?? []), identity]);
  }
  // The search page shows short names. One that several modules declare is
  // resolved by the entry that uses it.
  const ambiguous = new Set(), searchLinks = { ...links };
  for (const [name, identities] of shared) {
    if (identities.length > 1 || Object.hasOwn(BUILTIN_TYPE_LINKS, name)) identities.forEach((identity) => ambiguous.add(identity));
    else searchLinks[name] = links[identities[0]];
  }
  return { links, symbols, searchLinks, ambiguous };
}
function instance_tables(interfaces) {
  const byClass = new Map(), byType = new Map(), seen = new Set();
  for (const [module, exports] of Object.entries(interfaces)) {
    if (module === FACADE) continue;
    for (const { id, target, implicit } of exports.instances) {
      if (seen.has(id)) continue;
      seen.add(id);
      const [cls, type] = ctf.extract_instance_heads(target);
      for (const [table, key] of [[byClass, cls], [byType, type]]) if (key) table.set(key, [...(table.get(key) ?? []), { module, target, implicit }]);
    }
  }
  return { byClass, byType };
}
function render_instances_drawer(rows, links) {
  if (!rows?.length) return '';
  const items = rows.map((row) => `<li><code>${ctf.scheme_to_html(row.target, links)}</code> <span class="doc-inst-meta">${row.implicit ? 'implicit' : 'explicit'} · <a href="${STDLIB_BASE}/${row.module}/#instances">${row.module}</a></span></li>`);
  return `<details class="doc-instances"><summary>Instances (${rows.length})</summary><ul>${items.join('')}</ul></details>`;
}
export function render_entry_block(id, signature, body, module, line, extra = '') {
  const links = [`<a href="#${esc_html(id)}" title="Permalink">#</a>`];
  if (module) links.push(`<a href="${STDLIB_BASE}/${esc_html(module)}/source/${line ? `#L${line}` : ''}" title="${line ? `View source at line ${line}` : 'View source'}">Source</a>`);
  const bar = `<div class="doc-sig-bar"><code class="doc-sig">${signature}</code><span class="doc-sig-links">${links.join('')}</span></div>`;
  const parts = [`<article class="doc-entry" id="${esc_html(id)}">`, bar];
  if (body.trim() || extra.trim()) {
    parts.push('<div class="doc-body">');
    if (body.trim()) parts.push('', body.trim(), '');
    if (extra.trim()) parts.push(extra.trim());
    parts.push('</div>');
  }
  parts.push('</article>', '');
  return parts.join('\n');
}
function generate(interfaces) {
  const allSources = sources(), names = Object.keys(allSources), stdlib = readPackage();
  const docs = Object.fromEntries(names.map((name) => [name, readDocs(readText(allSources[name]))]));
  const { links, symbols, searchLinks, ambiguous } = link_tables(interfaces), { byClass, byType } = instance_tables(interfaces);
  const describe = (name) => DESCRIPTIONS[name] ?? (docs[name].module ? summarize(docs[name].module.markdown) : `The ${name} module.`);
  const prose = (text) => resolve_symbol_links(comment_prose(text), symbols);
  /** The module, line and comment of a declaration. A few identities belong to
   * modules the compiler embeds, which have no source here. */
  function info(kind, identity, page) {
    const { module, name } = ctf.split_identity(identity), known = Object.hasOwn(docs, module);
    const found = known ? docs[module].declarations.get(`${kind}:${name}`) : undefined;
    return { module: known ? module : page, line: found?.line ?? 0, doc: found?.doc ?? null };
  }
  const summaryOf = (doc) => doc ? summarize(doc.markdown) : '';
  function format_body(doc) {
    if (!doc) return '';
    const { markdown, tags } = doc, parts = [], extras = [];
    if (markdown) parts.push(prose(markdown));
    for (const [label, key] of [['Parameters', 'params'], ['Type parameters', 'typeParams'], ['Fields', 'fields']]) {
      if (tags[key]) extras.push(`**${label}**`, '', ...tags[key].map((row) => `- \`${row.name}\`: ${prose(row.text)}`), '');
    }
    for (const [label, key] of [['Returns', 'returns'], ['Safety', 'safety'], ['Errors', 'errors']]) if (tags[key]) extras.push(`**${label}:** ${prose(tags[key])}`, '');
    for (const [label, key] of [['Laws', 'laws'], ['Effects', 'effects']]) if (tags[key]) extras.push(`**${label}**`, '', ...tags[key].map((row) => `- ${prose(row)}`), '');
    const meta = [];
    if (tags.since) meta.push(`Since \`${tags.since}\``);
    if (tags.deprecated) meta.push(`Deprecated: ${tags.deprecated}`);
    if (tags.experimental) meta.push(`Experimental: ${tags.experimental}`);
    if (meta.length) extras.push(meta.join(' · '), '');
    if (extras.length) parts.push(extras.join('\n').trim());
    return parts.join('\n\n');
  }
  const child_prose = (doc) => doc ? `<div class="doc-child-prose">${esc_html(summaryOf(doc))}</div>` : '';
  const typed = (name, scheme, kind) => `<strong class="${kind}">${esc_html(declared_name(name))}</strong>: ${ctf.scheme_to_html(scheme, links)}`;
  const typed_plain = (name, scheme) => `${declared_name(name)}: ${ctf.pretty_scheme(scheme)}`;
  const headed = (keyword, name, params) => `<span class="tok-keyword">${keyword}</span> <strong class="doc-decl-name tok-constructor">${esc_html(name)}</strong>${params && ` ${params}`}`;
  const synopsisRow = (id, symbol, signature, sub = false) => `<li${sub ? ' class="syn-sub"' : ''}><a class="syn-name" href="#${esc_html(id)}">${esc_html(symbol)}</a><code class="syn-sig">${signature}</code></li>`;
  const entries = [], searchEntries = [], pages = new Map(), downloads = new Map();
  let totalValues = 0, totalMethods = 0;

  for (const name of names) {
    const exports = interfaces[name], text = readText(allSources[name]), facade = name === FACADE;
    const pageLink = (target, fragment = '') => path.posix.relative(path.posix.dirname(name), target + '.md') + fragment;
    const guide = (chapter) => `${'../'.repeat(name.split('/').length)}reference/${chapter}.md`;
    const imports = [...new Set([...text.matchAll(/^import ([\w/-]+)/gm)].map((match) => match[1]))].sort();
    const used = new Set(['synopsis', 'types', 'signatures', 'values', 'operator-fixities', 'instances', 'dependencies']);
    const importNote = facade ? 'Implicitly in scope.' : `<code>import ${name}</code>`;
    const lines = [`# ${name}`, '', describe(name), '', `<div class="doc-mod-bar"><div class="doc-mod-bar-primary"><span class="support-tag support-tag--current">cinch/stdlib</span> ${importNote}</div><div class="doc-mod-bar-links"><a href="${STDLIB_BASE}/${name}/source/">View source</a><a href="${SEARCH_URL}?q=%2B${name}">Search module</a><a href="/reference-sources/${name}.cinch" download="${path.posix.basename(name)}.cinch">Download .cinch</a><a href="${STDLIB_BASE}/">All stdlib modules</a></div></div>`, ''];
    if (imports.length) lines.push(`**Dependencies:** ${imports.map((module) => Object.hasOwn(allSources, module) ? `[${module}](${pageLink(module)})` : `\`${module}\``).join(', ')}.`, '');
    if (docs[name].module) lines.push('<details class="doc-notes"><summary>Module notes</summary>', '', prose(docs[name].module.markdown), '', '</details>', '');
    const synopsis = [], typesMd = [], signaturesMd = [], valuesMd = [];
    function addSearch(symbol, kind, signature, description, id, { line, module }, scheme = '') {
      if (facade) return;
      const targets = [...ctf.type_names(scheme)].filter((identity) => ambiguous.has(identity)).map((identity) => [ctf.short_name(identity), identity]);
      searchEntries.push({ m: name, n: symbol, k: kind, s: signature, d: description, h: id, l: line, ...(module !== name ? { sm: module } : {}), ...(targets.length ? { t: Object.fromEntries(targets) } : {}) });
    }

    const types = publicTypes(exports);
    for (const type of types) {
      const id = alloc_anchor(used, 'type', type.name), item = info('type', type.identity, name), children = [];
      const [params, paramsHtml] = ctf.format_type_params(type.parameters);
      const { refinement } = type, body = refinement ? `{ ${refinement.binder}: ${refinement.carrier} | ${refinement.predicate} }` : type.rhs;
      const keyword = body ? 'type' : type.kind === 'record' ? 'data' : type.kind;
      const plain = `${keyword} ${type.name} ${params}`.trimEnd() + (body ? ` = ${ctf.pretty_scheme(body)}` : '');
      const signature = headed(keyword, type.name, paramsHtml) + (body ? ` = ${ctf.scheme_to_html(body, links)}` : '');
      const member = (symbol) => { const found = info('member', `${type.identity}.${symbol}`, name); return found.line ? found : { ...found, line: item.line }; };
      typesMd.push('');
      synopsis.push(synopsisRow(id, type.name, signature));
      addSearch(type.name, 't', plain, summaryOf(item.doc), id, item, body);
      const constructors = type.ctors.filter((ctor) => !ctor.private);
      if (constructors.length) {
        children.push(`<div class="doc-children"><h4>Constructors</h4><ul>${constructors.map((ctor) => {
          const ctorId = alloc_anchor(used, 'ctor', ctor.name), found = member(ctor.name);
          addSearch(ctor.name, 'k', typed_plain(ctor.name, ctor.scheme), summaryOf(found.doc) || `Constructor of ${type.name}.`, ctorId, found, ctor.scheme);
          return `<li id="${esc_html(ctorId)}"><code>${typed(ctor.name, ctor.scheme, 'tok-constructor')}</code>${child_prose(found.doc)}</li>`;
        }).join('')}</ul></div>`);
      }
      // A record's fields are public only when its constructor is.
      if (type.fields.length && (type.kind === 'effect' || constructors.length)) {
        const fieldTypes = type.kind === 'effect' ? exports.values.filter((value) => type.fields.includes(value.name)) : [];
        children.push(`<div class="doc-children"><h4>${type.kind === 'effect' ? 'Operations' : 'Fields'}</h4><ul>${type.fields.map((field, index) => {
          const scheme = type.kind === 'effect' ? fieldTypes.find((value) => value.name === field)?.scheme : constructors[0].fields[index];
          return `<li><code><span class="tok-variable">${esc_html(field)}</span>${scheme ? `: ${ctf.scheme_to_html(scheme, links)}` : ''}</code>${child_prose(member(field).doc)}</li>`;
        }).join('')}</ul></div>`);
      }
      const instances = render_instances_drawer(byType.get(type.identity), links);
      if (instances) children.push(instances);
      typesMd[typesMd.length - 1] = render_entry_block(id, signature, format_body(item.doc), item.module, item.line, children.join('\n'));
    }

    const classes = exports.signatures.filter(isPublicClass);
    for (const item of classes) {
      const id = alloc_anchor(used, 'class', item.name), found = info('type', item.identity, name), extra = [];
      const [params, paramsHtml] = ctf.format_type_params(item.parameters), signature = headed('signature', item.name, paramsHtml);
      synopsis.push(synopsisRow(id, item.name, signature));
      const methods = item.methods.filter((method) => method.exports?.length).map((method) => {
        totalMethods++;
        const methodId = alloc_anchor(used, 'method', `${item.name}-${method.name}`), html = typed(method.name, method.scheme, 'tok-variable');
        const own = info('member', `${item.identity}.${method.name}`, name), line = own.line || found.line;
        synopsis.push(synopsisRow(methodId, method.name, html, true));
        addSearch(method.name, 'm', typed_plain(method.name, method.scheme), summaryOf(own.doc) || `Method of ${item.name}.`, methodId, { ...own, line }, method.scheme);
        return `<li id="${esc_html(methodId)}"><div class="doc-method-row"><code>${html}</code><span class="doc-sig-links"><a href="#${esc_html(methodId)}" title="Permalink">#</a><a href="${STDLIB_BASE}/${own.module}/source/${line ? `#L${line}` : ''}">Source</a></span></div>${child_prose(own.doc)}</li>`;
      });
      if (methods.length) extra.push(`<div class="doc-children"><h4>Methods</h4><ul>${methods.join('')}</ul></div>`);
      const instances = render_instances_drawer(byClass.get(item.identity), links);
      if (instances) extra.push(instances);
      signaturesMd.push(render_entry_block(id, signature, format_body(found.doc), found.module, found.line, extra.join('\n')));
      addSearch(item.name, 'c', `signature ${item.name} ${params}`.trimEnd(), summaryOf(found.doc), id, found);
    }

    totalValues += exports.values.length;
    if (!facade) for (const value of exports.values) {
      const id = alloc_anchor(used, 'value', value.name), item = info('value', value.symbol, name), signature = typed(value.name, value.scheme, 'doc-decl-name tok-variable');
      valuesMd.push(render_entry_block(id, signature, format_body(item.doc), item.module, item.line));
      synopsis.push(synopsisRow(id, value.name, signature));
      addSearch(value.name, 'v', typed_plain(value.name, value.scheme), summaryOf(item.doc), id, item, value.scheme);
    }

    if (synopsis.length) lines.push(`<details class="doc-synopsis"${synopsis.length <= 18 ? ' open' : ''}><summary>Synopsis (${synopsis.length} declarations)</summary>`, `<ul class="doc-synopsis-list">${synopsis.join('')}</ul>`, '</details>', '');
    if (typesMd.length) lines.push('# Types', '', ...typesMd);
    if (signaturesMd.length) lines.push('# Signatures', '', ...signaturesMd);
    if (facade) {
      lines.push('# Re-exported values', '', `The \`prelude\` facade re-exports a curated subset of the standard library. Follow the defining module link for documentation, or use [API Search](/packages/search/) to query by type signature. Compiler-installed forms such as \`ioWrite\` are documented in [compiler vocabulary](${guide('20-compiler-vocabulary')}).`, '', '| Value | Signature | Defining module |', '| --- | --- | --- |');
      for (const value of exports.values) {
        const { module, name: symbol } = ctf.split_identity(value.symbol), documented = interfaces[module]?.values.some((item) => item.name === symbol);
        const home = Object.hasOwn(allSources, module) ? `[${module}](${pageLink(module, documented ? `#${anchor('value', symbol)}` : '')})` : `\`${module}\``;
        lines.push(`| \`${markdown_text(value.name)}\` | \`${markdown_text(ctf.pretty_scheme(value.scheme))}\` | ${home} |`);
      }
      lines.push('');
    } else if (valuesMd.length) lines.push('# Values', '', ...valuesMd);
    if (exports.fixities.length) {
      lines.push('# Operator fixities', '', '| Operator | Associativity | Precedence |', '| --- | --- | --- |');
      for (const { op, assoc, prec } of exports.fixities) lines.push(`| \`${markdown_text(op)}\` | \`${{ left: 'infixl', right: 'infixr', none: 'infix' }[assoc]}\` | \`${prec}\` |`);
      lines.push('');
    }
    if (exports.instances.length) {
      lines.push('# Instances', '', `Exported checked instances declared in this module. For law checking, see [rewrites and optimization](${guide('12-rewrites-and-optimization')}).`, '', '<ul class="doc-module-instances">');
      for (const instance of exports.instances) {
        const short = ctf.short_name(instance.id), id = alloc_anchor(used, 'instance', short), item = info('instance', instance.id, name);
        const resolution = instance.implicit ? 'Implicit' : 'Explicit';
        lines.push(`<li id="${esc_html(id)}"><code>${ctf.scheme_to_html(instance.target, links)}</code> <span class="doc-inst-meta">${resolution} · <code>${esc_html(instance.id)}</code></span>${child_prose(item.doc)}</li>`);
        addSearch(short, 'i', ctf.pretty_scheme(instance.target), summaryOf(item.doc) || `${resolution} instance in ${name}.`, id, item, instance.target);
      }
      lines.push('</ul>', '');
    }
    pages.set(name + '.md', lines.join('\n'));
    downloads.set(name + '.cinch', readFileSync(allSources[name]));
    entries.push({ module: name, family: name.split('/')[0], description: describe(name), path: path.relative(ROOT, allSources[name]), sha256: digest(allSources[name]), imports, types: types.length, signatures: classes.length, values: exports.values.length, public_methods: classes.reduce((sum, item) => sum + item.methods.filter((method) => method.exports?.length).length, 0), instances: exports.instances.length });
  }
  assert.deepEqual(entries.filter((entry) => !FAMILIES.includes(entry.family)), [], 'A module family has no place in the index');

  const widget = `<form class="doc-hoogle-box" action="${SEARCH_URL}" method="get" role="search">\n<label for="lib-index-search">Search by symbol name or type signature</label>\n<div class="doc-hoogle-row">\n<input id="lib-index-search" name="q" type="search" placeholder="e.g. (a -> b) -> List a -> List b, Result e a -> Option a, or +data/map" autocomplete="off" />\n<button type="submit">Search API</button>\n</div>\n<div class="doc-hoogle-chips">\n<a href="${SEARCH_URL}?q=%28a+-%3E+b%29+-%3E+List+a+-%3E+List+b">(a -&gt; b) -&gt; List a -&gt; List b</a>\n<a href="${SEARCH_URL}?q=Result+e+a+-%3E+Option+a">Result e a -&gt; Option a</a>\n<a href="${SEARCH_URL}?q=Ord+a+%3D%3E+List+a+-%3E+List+a">Ord a =&gt; List a -&gt; List a</a>\n<a href="${SEARCH_URL}?q=Bytes+-%3E+Result">Bytes -&gt; Result</a>\n<a href="${SEARCH_URL}?q=is%3Aclass">is:class</a>\n</div>\n</form>`;
  const index = ['# Standard library (`cinch/stdlib`)', '', `Standard library API reference extracted from checked compiler interfaces across **${entries.length} modules** and **${searchEntries.length.toLocaleString('en-US')} indexed declarations**. Published under [\`/packages/stdlib/\`](/packages/stdlib/) alongside the [package catalogue](/packages/).`, '', widget, '', '# Using `cinch/stdlib`', '', '- Every module in `cinch/stdlib` resolves directly through the toolchain package manifest (`import data/rational`, `import text/json`, `import crypto/aes`) and checks against its `.cpk` interface closure.', '- `prelude` is implicitly in scope unless a package sets `prelude = "none"` or names a custom prelude in `package.toml`. Compiler-installed special forms live in [compiler vocabulary](../reference/20-compiler-vocabulary.md).', '- Inspect the resolved target surface with `cinch pkg info cinch/stdlib`, or link precompiled package objects via `cinch emit-object` and `--package-object` (see [packages, manifests, and the registry](../reference/29-package-management.md)).', '', '# Module directory', ''];
  for (const family of FAMILIES) {
    const subset = entries.filter((entry) => entry.family === family);
    if (!subset.length) continue;
    index.push(`## ${family}`, '', '| Module | Exports | Purpose |', '| --- | --- | --- |');
    for (const entry of subset) index.push(`| [${entry.module}](${entry.module}.md) | ${entry.types + entry.values + entry.public_methods} | ${markdown_text(entry.description)} |`);
    index.push('');
  }
  index.push('# Regeneration and verification', '', 'Every module page is generated from checked interfaces and source comments, with clickable type links, cross-module instance indices, and line-numbered source views. Regenerate after changing `packages/stdlib/` with `node website/scripts/generate-library-reference.mjs --compiler /path/to/cinch` and check for drift with `--check`.', '');
  pages.set('00-index.md', index.join('\n'));
  replace_tree(OUTPUT, '.md', pages);
  replace_tree(DOWNLOADS, '.cinch', downloads);
  writeFileSync(MANIFEST, asciiJson({ format: 4, package: stdlib.name, version: stdlib.version, stdlib_manifest_sha256: digest(PACKAGE), search_entry_count: searchEntries.length, modules: entries }, 2) + '\n');
  writeFileSync(SEARCH_INDEX, asciiJson({ schema: 3, package: 'cinch/stdlib', moduleCount: entries.length, typeLinks: searchLinks, entries: searchEntries }) + '\n');
  console.log(`Generated ${entries.length} module pages, ${totalValues} value exports, ${totalMethods} public methods, ${searchEntries.length} Hoogle index entries`);
}
/** Write a set of generated files and remove every other one of that kind. */
function replace_tree(directory, suffix, files) {
  for (const file of filesUnder(directory, suffix)) if (!files.has(path.relative(directory, file).split(path.sep).join('/'))) rmSync(file);
  for (const [name, content] of files) {
    const file = path.join(directory, name);
    mkdirSync(path.dirname(file), { recursive: true });
    writeFileSync(file, content);
  }
  for (const entry of readdirSync(directory, { recursive: true, withFileTypes: true }).filter((item) => item.isDirectory()).reverse()) {
    const inner = path.join(entry.parentPath, entry.name);
    if (!readdirSync(inner).length) rmdirSync(inner);
  }
}
function validate_docs() {
  const read = Object.entries(sources()).map(([name, file]) => [name, file, readText(file)]).map(([name, file, text]) => ({ name, file, text, docs: readDocs(text) }));
  const known = new Set(read.flatMap(({ name, docs }) => [...docs.declarations.keys()].map((key) => `${name}.${key.slice(key.indexOf(':') + 1)}`)));
  let count = 0;
  for (const { file, text, docs } of read) {
    const unresolved = text.split('\n').flatMap((line, index) => /^\s*--/.test(line) ? [...line.matchAll(/\]\(symbol:([^)\s]+)\)/g)].filter(([, target]) => !known.has(target)).map(([, target]) => ({ line: index + 1, code: 'unresolved-symbol', message: target })) : []);
    for (const item of [...docs.diagnostics, ...unresolved]) { count++; console.log(`${path.relative(ROOT, file)}:${item.line}: ${item.code}: ${item.message}`); }
  }
  console.log(`Validated documentation comments in ${read.length} module sources: ${count} diagnostics`);
  return count ? 1 : 0;
}
function check() {
  const recorded = readJson(MANIFEST), actual = sources();
  assert.deepEqual(new Set(Object.keys(actual)), new Set(recorded.modules.map((entry) => entry.module)), 'Library source set changed; regenerate reference');
  assert.equal(recorded.stdlib_manifest_sha256, digest(PACKAGE), 'Stdlib manifest changed; regenerate reference');
  for (const entry of recorded.modules) {
    assert.equal(entry.sha256, digest(actual[entry.module]), `${entry.module}: source changed; regenerate reference`);
    assert(existsSync(path.join(OUTPUT, entry.module + '.md')), `Missing module page: ${entry.module}`);
    assert(readFileSync(path.join(DOWNLOADS, entry.module + '.cinch')).equals(readFileSync(actual[entry.module])), `Stale source download: ${entry.module}`);
  }
  for (const [retired, module] of Object.entries(readJson(REDIRECTS))) assert(Object.hasOwn(actual, module), `${retired} redirects to ${module}, which is not a module`);
  assert(existsSync(SEARCH_INDEX), 'Missing Hoogle search index: website/public/stdlib-search-index.json');
  console.log(`Standard library (cinch/stdlib) reference matches all ${recorded.modules.length} module sources, stdlib manifest, and Hoogle search index`);
  return 0;
}
function main() {
  const { values } = parseArgs({ options: {
    compiler: { type: 'string' }, interfaces: { type: 'string' }, 'save-interfaces': { type: 'string' }, check: { type: 'boolean' }, 'validate-docs': { type: 'boolean' }, help: { type: 'boolean' },
  } });
  if (values.help) {
    console.log('Usage: node scripts/generate-library-reference.mjs [--compiler PATH] [--interfaces DIR | --save-interfaces DIR] [--check | --validate-docs]\n\n--compiler is the Rust compiler (seed), or the "cinch" on PATH. --interfaces reuses a directory from --save-interfaces.');
    return 0;
  }
  if (values['validate-docs']) return validate_docs();
  if (values.check) return check();
  if (values.interfaces) { generate(load_interfaces(path.resolve(values.interfaces))); return 0; }
  const compiler = values.compiler ?? which('cinch');
  if (!compiler) throw new Error('supply --compiler with a built Rust cinch executable');
  const work = mkdtempSync(path.join(os.tmpdir(), 'cinch-library-'));
  try {
    const directory = path.resolve(values['save-interfaces'] ?? path.join(work, 'interfaces'));
    collect_interfaces(path.resolve(compiler), directory, work);
    generate(load_interfaces(directory));
  } finally { rmSync(work, { recursive: true, force: true }); }
  return 0;
}
if (process.argv[1] === fileURLToPath(import.meta.url)) process.exitCode = main();
