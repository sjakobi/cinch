#!/usr/bin/env node
// Compare Stage 3 checkers on identical source and base interfaces.
// node tooling/bench_compiler_checking.mjs --baseline /path/to/old/cinch --workers 1,4 --samples 7
// Add --alloc-stats --samples 1 for a separate, leak-checked measurement.
// --time-check-types measures resolution through diagnostics as check_ns.
// By default CINCH_THREADS sets the runtime budget. Pass --explicit-jobs
// to tune compiler batches with -j too. That CLI only reports wall time.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { parseArgs } from 'node:util';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const cases = ['facts', 'callbacks', 'lattice', 'skewed', 'positivity'];

function source(name, count) {
  function rows(make) {
    return Array.from({ length: count }, (_, i) => make(i)).join('\n');
  }
  function tuple(value, width, end) {
    return '(' + [...Array(width).fill(value), end].join(', ') + ')';
  }
  // The Yes branch checks a tuple with live evidence. Its final
  // component uses the bound obtained before checking the local reads.
  function row(i, width) {
    return `row${i}: Nat -> ${tuple('Nat', width, 'Option (Fin 5)')}
row${i} x = case decide (x < 5) of
  Yes bound -> ${tuple('x', width, 'Some (Fin x bound)')}
  No _ -> ${tuple('0', width, 'None')}
`;
  }
  let body;
  switch (name) {
    case 'facts':
      body = rows(i => row(i, 24));
      break;
    case 'skewed':
      // Cluster the expensive definitions to exercise work distribution.
      body = rows(i => i < Math.ceil(count / 8) ? row(i, 24) : `id${i}: Nat -> Nat\nid${i} x = x\n`);
      break;
    case 'callbacks':
      body = `import data/list as list
import data/list (map)

data Person = { name: String, span: Int }
data Pet = { name: String, legs: Int }

` + rows(i => `names${i}: list/List Person -> list/List String
names${i} people = map (\\p -> p.name) people
`);
      break;
    case 'positivity':
      // Strict positivity must follow the checked List parameter.
      body = 'import data/list as list\n\n' + rows(i => `data Rose${i}
  | Tip${i}: Rose${i}
  | Branch${i}: list/List Rose${i} -> Rose${i}
`);
      break;
    case 'lattice':
      // Repeated implications in independent scopes. Distinct local
      // binders must still get evidence checked against their own facts.
      body = `type Inner = { n: Nat | n > 1 && n < 9 }
type Outer = { n: Nat | n > 0 && n < 10 }

` + rows(i => `down${i}: Inner -> Int
down${i} v =
  let w = v: Outer in
  0
`);
      break;
    default:
      throw new Error('unknown case ' + name);
  }
  return body + '\nmain: Int\nmain = 0\n';
}

function positive(value) {
  if (!/^[1-9][0-9]*$/.test(value) || !Number.isSafeInteger(Number(value))) {
    throw new Error('expected a positive integer, got ' + value);
  }
  return Number(value);
}

function measure(compiler, interfaces, cwd, workers, stats, jobs) {
  const env = { ...process.env, CINCH_THREADS: String(workers) };
  delete env.CINCH_ALLOC_STATS;
  delete env.CINCH_LEAK_CHECK;
  if (stats) Object.assign(env, { CINCH_ALLOC_STATS: '1', CINCH_LEAK_CHECK: '1' });
  const errors = path.join(cwd, 'client.ll.diagnostics');
  fs.rmSync(errors, { force: true });
  const mode = jobs ? ['--check-types', '--jobs', String(workers)] : ['--time-check-types'];
  const start = process.hrtime.bigint();
  const run = spawnSync(compiler, [...mode, '--interfaces', interfaces, 'Main.cinch', 'client.ll'],
    { cwd, env, encoding: 'utf8' });
  const wall = process.hrtime.bigint() - start;
  if (run.error) throw run.error;
  if (run.status !== 0) {
    const details = fs.existsSync(errors) ? fs.readFileSync(errors, 'utf8') : '';
    throw new Error(`${compiler} failed (${run.signal ?? run.status})\n${run.stderr}${details}`);
  }
  if (stats) {
    const counts = /^cinch-alloc: blocks=(\d+) bytes=(\d+) peak=(\d+) /m.exec(run.stderr);
    if (!counts || !/^cinch-leak: live=\d+ immortal=\d+ leaked=0$/m.test(run.stderr)) {
      throw new Error('missing statistics or leaked allocations\n' + run.stderr);
    }
    return counts.slice(1);
  }
  if (jobs) return [wall.toString()];
  const timed = JSON.parse(run.stdout);
  const fields = ['open_ns', 'decode_ns', 'validate_ns', 'parse_ns', 'check_ns'];
  return [wall.toString(), ...fields.map(key => {
    if (!Number.isSafeInteger(timed[key]) || timed[key] < 0) throw new Error('invalid ' + key);
    return timed[key];
  })];
}

function main() {
  const { values } = parseArgs({ options: {
    stage: { type: 'string', default: path.join(root, 'build/bootstrap/stage3') },
    baseline: { type: 'string' },
    case: { type: 'string' },
    count: { type: 'string', default: '96' },
    workers: { type: 'string', default: '1,4' },
    samples: { type: 'string', default: '3' },
    'alloc-stats': { type: 'boolean' },
    'explicit-jobs': { type: 'boolean' },
  } });
  const workers = values.workers.split(',').map(positive);
  const samples = positive(values.samples);
  const count = positive(values.count);
  const stats = values['alloc-stats'];
  const jobs = values['explicit-jobs'];
  const interfaces = path.resolve(values.stage, 'base.cpk');
  const compilers = [['current', path.resolve(values.stage, 'cinch')]];
  if (values.baseline) compilers.unshift(['baseline', path.resolve(values.baseline)]);
  const timing = jobs ? 'wall_ns' : 'wall_ns,open_ns,decode_ns,validate_ns,parse_ns,check_ns';
  const columns = stats ? 'blocks,bytes,peak' : timing;
  console.log('case,generated_definitions,compiler,workers,sample,' + columns);
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'cinch-check-'));
  try {
    for (const name of values.case ? [values.case] : cases) {
      fs.writeFileSync(path.join(dir, 'Main.cinch'), source(name, count));
      // Alternate the order for each worker count across samples.
      // Warm each pair once before recording time. Allocation counts
      // already describe an independent process and need only one run.
      for (let trial = stats ? 0 : -1; trial < samples; trial++) {
        const counts = trial % 2 ? [...workers].reverse() : workers;
        for (const threads of counts) {
          const order = trial % 2 ? [...compilers].reverse() : compilers;
          for (const [label, binary] of order) {
            const row = measure(binary, interfaces, dir, threads, stats, jobs);
            if (trial >= 0) console.log([name, count, label, threads, trial + 1, ...row].join(','));
          }
        }
      }
    }
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

main();
