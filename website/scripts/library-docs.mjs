/** Attach documentation comments to the declarations of one Cinch module.
 *
 * Checked interfaces carry names, types and instances but neither comments nor
 * source lines. This reader finds the line of each declaration head and the
 * comment that belongs to it, following
 * specifications/documentation-comments-specification.md. It reads heads only:
 * every type on a page comes from the interface.
 *
 * `cinch doc extract` cannot supply this yet. It skips signatures, methods,
 * constructors, fields, operators and primitives, and gives the comment of a
 * skipped declaration to the next one it recognises.
 */
const TYPE_HEAD = /^(?:(?:opaque|open)\s+)*(?:data|codata|record|signature|class|type family|type|effects?|shape)\s+(?:%\w+\s+)?([A-Z][\w']*)/;
const INSTANCE_HEAD = /^(?:named\s+)?instance\s+(?:([\w'-]+)(?:\s[^:]*)?:)?/;
const FOREIGN_HEAD = /^foreign\s+import\s+\w+\s+"[^"]*"\s+([\w'-]+[!?]?)\s*:/;
const NAME = String.raw`([A-Za-z_][\w'-]*[!?]?|\([^\w\s()]+\))`;
const MODIFIER = '(?:(?:prim|meta|spec|proof|corec|total|stage|private|unsafe)\\s+)?';
const VALUE_HEAD = new RegExp(String.raw`^${MODIFIER}${NAME}\s*:(?!:)`);
const EQUATION_HEAD = new RegExp(String.raw`^${MODIFIER}${NAME}(?:\s[^:=]*)?\s=(?:\s|$)`);
const MEMBER_HEAD = new RegExp(String.raw`^(?:[|=]\s*([A-Z][\w']*)|(?:law\s+)?${NAME}\s*:(?!:))`);
const OPENS_MODULE = /^(?:import|export)\s/;
const TAG = /^\s*@([A-Za-z]+)(?:\s+(.*))?$/;
const NAMED_TAGS = { param: 'params', arg: 'params', typeparam: 'typeParams', field: 'fields' };
const LISTED_TAGS = { law: 'laws', effect: 'effects' };
const PLAIN_TAGS = new Set(['returns', 'safety', 'errors', 'since', 'deprecated', 'experimental']);

const bare = (name) => name.startsWith('(') ? name.slice(1, -1) : name;
const isComment = (line) => /^\s*--/.test(line);

/** The lines that hold only attributes, including one that spans lines. */
function attributeLines(lines) {
  const marked = new Set();
  let depth = 0;
  lines.forEach((line, index) => {
    if (!depth && !/^\s*#\[/.test(line)) return;
    let at = 0;
    for (; at < line.length; at++) {
      if (line[at] === '[') depth++;
      else if (line[at] === ']') depth--;
      else if (!depth && !/[\s#]/.test(line[at])) break;
    }
    if (at === line.length) marked.add(index);
  });
  return marked;
}

/** Split runs of `--` lines into blocks; a marker outside a code fence starts a new block. */
function commentBlocks(lines) {
  const blocks = [];
  let block, fenced = false;
  lines.forEach((line, index) => {
    const comment = /^\s*--(?:\s*([|^])\s?|\s?)(.*)$/.exec(line);
    if (!comment) { block = undefined; fenced = false; return; }
    const marker = fenced ? undefined : comment[1];
    if (!block || marker) blocks.push(block = { kind: marker ?? 'plain', start: index, end: index, text: [] });
    const text = marker ? comment[2] : line.replace(/^\s*--\s?/, '');
    if (/^\s*```/.test(text)) fenced = !fenced;
    block.text.push(text);
    block.end = index;
  });
  return blocks;
}

function parseDoc(block) {
  const body = [], tags = {};
  let fenced = false;
  for (const line of block.text) {
    if (/^\s*```/.test(line)) fenced = !fenced;
    if (!fenced && block.kind === 'plain' && /^[-= ]+$/.test(line)) continue;
    const [, tag, text = ''] = (!fenced && TAG.exec(line)) || [];
    if (NAMED_TAGS[tag]) {
      const [, name, note] = /^(\S*)\s*(.*)$/.exec(text);
      (tags[NAMED_TAGS[tag]] ??= []).push({ name, text: note });
    } else if (LISTED_TAGS[tag]) (tags[LISTED_TAGS[tag]] ??= []).push(text);
    else if (PLAIN_TAGS.has(tag)) tags[tag] = text || 'yes';
    else body.push(line.trimEnd());
  }
  const markdown = body.join('\n').replace(/\n{3,}/g, '\n\n').replace(/^\n+|\n+$/g, '');
  return markdown || Object.keys(tags).length ? { markdown, tags, line: block.start + 1, plain: block.kind === 'plain' } : null;
}

/** Map each declaring line to the keys it declares (`type:List`, `value:map`,
 * `instance:Eq_List`, and `member:List.Cons` for constructors, fields and methods). */
function declarationLines(lines, attributes) {
  const byLine = new Map(), known = new Set();
  let container, memberIndent, operations;
  const add = (index, key) => { if (!known.has(key)) { known.add(key); byLine.set(index, [...(byLine.get(index) ?? []), key]); } };
  lines.forEach((raw, index) => {
    if (!raw.trim() || isComment(raw) || attributes.has(index)) return;
    const line = raw.replace(/^(\s*)(?:#\[[^\]]*\]\s*)+/, '$1');
    if (/^\s/.test(line)) {
      if (!container) return;
      const indent = line.search(/\S/), member = MEMBER_HEAD.exec(line.trim());
      if (!member || indent > (memberIndent ??= indent)) return;
      const name = bare(member[1] ?? member[2]);
      add(index, `member:${container}.${name}`);
      // An effect's operations are also exported as ordinary values.
      if (operations) add(index, `value:${name}`);
      return;
    }
    if (/^[}\])]/.test(line)) return;
    container = memberIndent = undefined;
    if (OPENS_MODULE.test(line) || /^type instance\b/.test(line)) return;
    let head;
    if ((head = TYPE_HEAD.exec(line))) {
      container = head[1];
      operations = line.startsWith('effect ');
      add(index, `type:${container}`);
      for (const [, name] of line.slice(head[0].length).matchAll(/[|=]\s*([A-Z][\w']*)\s*:/g)) add(index, `member:${container}.${name}`);
      for (const [, name] of (/=\s*\{(.*)\}/.exec(line)?.[1] ?? '').matchAll(/(?:^|,)\s*([a-z][\w'-]*)\s*:/g)) add(index, `member:${container}.${name}`);
    // The compiler names an anonymous instance after its line.
    } else if ((head = INSTANCE_HEAD.exec(line))) add(index, `instance:${head[1] ?? `_inst_${index + 1}_1`}`);
    else if ((head = FOREIGN_HEAD.exec(line) ?? VALUE_HEAD.exec(line) ?? EQUATION_HEAD.exec(line))) add(index, `value:${bare(head[1])}`);
  });
  return byLine;
}

/** Read one module: its own documentation, `{ line, doc }` per declaration
 * key, and the diagnostics the specification names. */
export function readDocs(text) {
  const lines = text.split('\n'), attributes = attributeLines(lines), byLine = declarationLines(lines, attributes);
  const declarations = new Map(), diagnostics = [];
  for (const [index, keys] of byLine) for (const key of keys) declarations.set(key, { line: index + 1, doc: null });
  const skippable = (index) => !lines[index].trim() || isComment(lines[index]) || attributes.has(index);
  const firstCode = lines.findIndex((_, index) => !skippable(index));
  const starts = [...byLine.keys()].sort((a, b) => a - b);
  let moduleDoc = null;
  const report = (code, message, line) => diagnostics.push({ code, message, line });
  for (const block of commentBlocks(lines)) {
    const doc = parseDoc(block);
    if (!doc) continue;
    let target;
    if (block.kind === '^') target = starts.findLast((line) => line < block.start);
    else {
      target = block.end + 1;
      while (target < lines.length && skippable(target)) target++;
      const detached = lines[block.end + 1] !== undefined && !lines[block.end + 1].trim();
      // The comment that opens the file documents the module, whether imports
      // or a blank line separate it from the first declaration.
      if (target === firstCode && (OPENS_MODULE.test(lines[target]) || detached)) {
        if (!moduleDoc || (moduleDoc.plain && !doc.plain)) { moduleDoc = doc; continue; }
        if (OPENS_MODULE.test(lines[target])) {
          if (!doc.plain) report('duplicate-doc', 'the module already has a documentation block', doc.line);
          continue;
        }
      }
      // An unmarked comment counts only when it touches its declaration.
      if (doc.plain && (detached || isComment(lines[block.end + 1] ?? ''))) continue;
    }
    const keys = byLine.get(target);
    if (!keys) {
      if (!doc.plain) report('orphan-doc', summaryLine(doc), doc.line);
      continue;
    }
    for (const key of keys) {
      const entry = declarations.get(key);
      if (entry.doc && !entry.doc.plain) {
        if (doc.plain) continue;
        report('duplicate-doc', `${key.slice(key.indexOf(':') + 1)} already has a documentation block`, doc.line);
      }
      entry.doc = doc;
    }
  }
  return { module: moduleDoc, declarations, diagnostics };
}
const summaryLine = (doc) => doc.markdown.split('\n', 1)[0].slice(0, 80);
