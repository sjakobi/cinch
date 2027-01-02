#!/usr/bin/env node
/** Verify complete marked book examples with a real Cinch compiler. All package
 * stores, generated IR and executables stay in a disposable workspace.
 */
import { parseArgs, inspect } from 'node:util';
import { spawn } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync, readdirSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { ROOT, readText, digest, sha256, sourceJson, asciiJson, which } from './website-tools.mjs';

// POSIX shlex.split semantics: marker options are data, never shell commands.
export function shellwords(text) {
  const words = [];
  let word = '', quote, started = false;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (quote === "'") {
      if (ch === quote) quote = undefined; else word += ch;
    } else if (ch === '\\') {
      if (++i >= text.length) throw new Error('No escaped character in example marker');
      const next = text[i];
      if (quote === '"' && next !== '"' && next !== '\\') word += '\\';
      word += next;
      started = true;
    } else if (quote) {
      if (ch === quote) quote = undefined; else word += ch;
    } else if (ch === "'" || ch === '"') { quote = ch; started = true; }
    else if (' \t\r\n'.includes(ch)) {
      if (started) { words.push(word); word = ''; started = false; }
    } else { word += ch; started = true; }
  }
  if (quote) throw new Error('No closing quotation in example marker');
  if (started) words.push(word);
  return words;
}
function examples() {
  const cases = [], projects = new Map();
  for (const family of ['learn', 'reference']) {
    for (const name of readdirSync(path.join(ROOT, family)).filter((name) => name.endsWith('.md')).sort()) {
      const relative = `${family}/${name}`;
      const fence = /(?:(?<marker><!-- cinch:(?<meta>.*?) -->\s*))?```cinch\n(?<source>.*?)\n```/gs;
      let index = 0;
      for (const match of readText(path.join(ROOT, relative)).matchAll(fence)) {
        index++;
        const { source, meta } = match.groups;
        if (!meta) {
          if (source.startsWith('module ')) throw new Error(`${relative}: complete module has no verification marker`);
          continue;
        }
        const [mode, ...args] = shellwords(meta);
        const opts = {};
        for (const arg of args) {
          const equal = arg.indexOf('=');
          if (equal < 0) throw new Error(`Expected key=value marker option: ${arg}`);
          opts[arg.slice(0, equal)] = arg.slice(equal + 1);
        }
        const caseName = `${path.basename(name, '.md')}-${index}`;
        if (mode === 'project') {
          const { group, file } = opts;
          if (group === undefined || file === undefined) throw new Error(`${relative}: project marker needs group and file`);
          delete opts.group;
          delete opts.file;
          if (!projects.has(group)) projects.set(group, { files: {}, mode: 'run', exit: '0', case: group });
          const project = projects.get(group);
          project.files[file] = source;
          Object.assign(project, opts);
        } else cases.push({ case: caseName, page: relative, mode, files: { 'Main.cinch': source }, ...opts });
      }
    }
  }
  return [...cases, ...projects.values()];
}
const { values } = parseArgs({ options: {
  compiler: { type: 'string' }, report: { type: 'string' }, match: { type: 'string' }, jobs: { type: 'string', default: '1' }, timeout: { type: 'string', default: '300' }, help: { type: 'boolean' },
} });
if (values.help) {
  console.log('Usage: node scripts/verify-doc-examples.mjs --compiler /path/to/cinch [--report FILE] [--match TEXT] [--jobs N] [--timeout SECONDS]');
  process.exit(0);
}
const selectedCompiler = values.compiler ?? which('cinch');
if (!selectedCompiler) throw new Error('supply --compiler with a built Rust cinch executable');
const compiler = path.resolve(selectedCompiler);
if (!/^[+-]?\d+$/.test(values.jobs) || !/^[+-]?\d+$/.test(values.timeout)) throw new Error('--jobs and --timeout require integer values');
const jobs = Math.max(1, Number(values.jobs));
const timeout = Number(values.timeout);
const cases = examples().filter((example) => !values.match || example.case.includes(values.match));
if (!cases.length) throw new Error('no documentation examples matched');
const workspace = mkdtempSync(path.join(os.tmpdir(), 'cinch-book-'));
class InvocationTimeout extends Error {}
function invoke(command, args, directory, env) {
  return new Promise((resolve, reject) => {
    const child = spawn(command, args, { cwd: directory, env, stdio: ['ignore', 'pipe', 'pipe'] });
    const stdout = [], stderr = [];
    let timedOut = false;
    const timer = setTimeout(() => { timedOut = true; child.kill('SIGKILL'); }, Math.max(0, timeout * 1000));
    child.stdout.on('data', (chunk) => stdout.push(chunk));
    child.stderr.on('data', (chunk) => stderr.push(chunk));
    child.on('error', (error) => { clearTimeout(timer); reject(error); });
    child.on('close', (status, signal) => {
      clearTimeout(timer);
      if (timedOut) { reject(new InvocationTimeout()); return; }
      const normalize = (chunks) => Buffer.concat(chunks).toString('utf8').replaceAll('\r\n', '\n').replaceAll('\r', '\n');
      // Only successful exit statuses are admitted below; a signal is a failure.
      resolve({ status: status ?? -(os.constants.signals[signal] ?? 1), stdout: normalize(stdout), stderr: normalize(stderr) });
    });
  });
}
async function runCase(example, worker) {
  const directory = path.join(workspace, example.case);
  mkdirSync(directory);
  for (const [name, source] of Object.entries(example.files)) {
    const diskName = name === 'main.cinch' && !Object.hasOwn(example.files, 'Main.cinch') ? 'Main.cinch' : name;
    writeFileSync(path.join(directory, diskName), source + '\n');
  }
  const env = { ...process.env, CINCH_STORE: path.join(workspace, `store-${worker}`), CINCH_HEAP_LIMIT: '512M' };
  const result = { case: example.case, mode: example.mode, passed: false, source_sha256: sha256(sourceJson(example.files)) };
  try {
    const check = await invoke(compiler, ['check', 'Main.cinch'], directory, env);
    let passed, detail = check.stderr.trim();
    if (example.mode === 'reject') {
      if (example.contains === undefined) throw new Error(`${example.case}: reject marker needs contains`);
      passed = check.status === 1 && check.stderr.includes(example.contains);
    } else {
      passed = check.status === 0;
      if (passed && example.mode === 'run') {
        const build = await invoke(compiler, ['build', 'Main.cinch', '-o', 'example'], directory, env);
        passed = build.status === 0;
        detail = build.stderr.trim();
        if (passed) {
          const run = await invoke(path.join(directory, 'example'), [], directory, env);
          const expected = JSON.parse('"' + (example.stdout ?? '').replaceAll('"', '\\"') + '"');
          passed = run.status === Number(example.exit ?? 0) && run.stdout === expected;
          detail = `exit=${run.status}, stdout=${inspect(run.stdout)}, stderr=${inspect(run.stderr)}`;
        }
      }
    }
    result.passed = passed;
    return [result, [(passed ? 'PASS ' : 'FAIL ') + example.case, ...(!passed ? [detail] : [])]];
  } catch (error) {
    if (!(error instanceof InvocationTimeout)) throw error;
    return [result, ['FAIL ' + example.case, `timed out after ${timeout}s`]];
  }
}
const results = [], slots = new Map();
let nextCase = 0, nextPrint = 0;
let failure;
async function worker(index) {
  // A worker owns its store for its entire lifetime. Ordered output remains
  // independent of completion order, including when one invocation times out.
  while (!failure && nextCase < cases.length) {
    const current = nextCase++;
    try { slots.set(current, await runCase(cases[current], index)); }
    catch (error) { failure ??= error; return; }
    while (slots.has(nextPrint)) {
      const [result, lines] = slots.get(nextPrint);
      slots.delete(nextPrint++);
      results.push(result);
      for (const line of lines) console.log(line);
    }
  }
}
try {
  await Promise.all(Array.from({ length: Math.min(jobs, cases.length) }, (_, index) => worker(index)));
  if (failure) throw failure;
} finally {
  rmSync(workspace, { recursive: true, force: true });
}
const report = { compiler_sha256: digest(compiler), examples: results };
if (values.report) writeFileSync(values.report, asciiJson(report, 2) + '\n');
const failed = results.filter((result) => !result.passed).length;
console.log(`${results.length - failed}/${results.length} documentation examples passed`);
process.exitCode = failed ? 1 : 0;
