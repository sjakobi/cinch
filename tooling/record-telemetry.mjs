#!/usr/bin/env node
/**
 * Record a completed Stage 0..3 bootstrap telemetry run into:
 *   - compiler/evidence/other/bootstrap-telemetry-baseline.json
 *   - compiler/evidence/other/bootstrap-telemetry-history.jsonl
 *
 * Usage:
 *   node tooling/record-telemetry.mjs [--dir build/bootstrap] [--revision <sha>] [--label "..."]
 */
import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

function printHelp() {
  console.log(`Usage: node tooling/record-telemetry.mjs [options]

Record Stage 0..3 build/bootstrap/stageN/telemetry.json files into the
repository baseline JSON and append-only JSONL history ledger.

Options:
  --dir <path>       Bootstrap output directory (default: build/bootstrap)
  --revision <sha>   Compiler source commit SHA (default: @- if empty WC, else HEAD)
  --label <text>     Human-readable summary label stored in history
  --baseline <path>  Output baseline JSON path
  --history <path>   Output history JSONL path
  --no-baseline      Only append/update history JSONL; leave baseline file untouched
  -h, --help         Show this help text`);
}

function parseArgs(argv) {
  const opts = {
    dir: path.join(REPO_ROOT, 'build/bootstrap'),
    revision: '',
    label: '',
    baseline: path.join(REPO_ROOT, 'compiler/evidence/other/bootstrap-telemetry-baseline.json'),
    history: path.join(REPO_ROOT, 'compiler/evidence/other/bootstrap-telemetry-history.jsonl'),
    writeBaseline: true,
    help: false,
  };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '-h' || arg === '--help') {
      opts.help = true;
      continue;
    }
    if (arg === '--no-baseline') {
      opts.writeBaseline = false;
      continue;
    }
    const next = argv[i + 1];
    if (arg === '--dir') {
      if (!next) throw new Error('--dir requires a path');
      opts.dir = path.resolve(REPO_ROOT, next);
      i++;
    } else if (arg === '--revision') {
      if (!next) throw new Error('--revision requires a SHA');
      opts.revision = next.trim();
      i++;
    } else if (arg === '--label') {
      if (next === undefined) throw new Error('--label requires a value');
      opts.label = next.trim();
      i++;
    } else if (arg === '--baseline') {
      if (!next) throw new Error('--baseline requires a path');
      opts.baseline = path.resolve(REPO_ROOT, next);
      i++;
    } else if (arg === '--history') {
      if (!next) throw new Error('--history requires a path');
      opts.history = path.resolve(REPO_ROOT, next);
      i++;
    } else {
      throw new Error(`Unknown option: ${arg}`);
    }
  }
  return opts;
}

function resolveDefaultRevision() {
  try {
    const empty = execFileSync('jj', ['--ignore-working-copy', 'log', '-r', '@', '--no-graph', '-T', 'empty'], {
      cwd: REPO_ROOT,
      encoding: 'utf8',
    }).trim();
    const targetRev = empty === 'true' ? '@-' : '@';
    const commitId = execFileSync(
      'jj',
      ['--ignore-working-copy', 'log', '-r', targetRev, '--no-graph', '-T', 'commit_id'],
      { cwd: REPO_ROOT, encoding: 'utf8' },
    ).trim();
    if (commitId) return commitId;
  } catch {
    // Fall back to git below when jj is unavailable.
  }
  return execFileSync('git', ['rev-parse', 'HEAD'], { cwd: REPO_ROOT, encoding: 'utf8' }).trim();
}

function sortKeys(value) {
  if (Array.isArray(value)) return value.map(sortKeys);
  if (value && typeof value === 'object') {
    const out = {};
    for (const key of Object.keys(value).sort()) {
      out[key] = sortKeys(value[key]);
    }
    return out;
  }
  return value;
}

function readStage(dir, stage) {
  const file = path.join(dir, `stage${stage}`, 'telemetry.json');
  if (!fs.existsSync(file)) {
    throw new Error(`Missing telemetry file: ${file}`);
  }
  return JSON.parse(fs.readFileSync(file, 'utf8'));
}

function main() {
  const opts = parseArgs(process.argv.slice(2));
  if (opts.help) {
    printHelp();
    return;
  }

  const stage0 = readStage(opts.dir, 0);
  const stage1 = readStage(opts.dir, 1);
  const stage2 = readStage(opts.dir, 2);
  const stage3 = readStage(opts.dir, 3);
  const revision = opts.revision || resolveDefaultRevision();
  const recordedAt = stage3.timestamp_utc || stage2.timestamp_utc || new Date().toISOString().replace(/\.\d+Z$/, 'Z');

  const baselinePayload = sortKeys({
    schema: 1,
    recorded_at: recordedAt,
    revision,
    stage0,
    stage1,
    stage2,
    stage3,
  });

  if (opts.writeBaseline) {
    // Keep independently measured performance references when refreshing the
    // canonical ladder. A new measurement on the same setup supersedes them.
    const profiles = fs.existsSync(opts.baseline)
      ? JSON.parse(fs.readFileSync(opts.baseline, 'utf8')).performance_profiles ?? []
      : [];
    const retained = profiles.filter(({ stage, host, config }) => {
      const current = baselinePayload[`stage${stage}`];
      return !isDeepStrictEqual(host, current?.host) || !isDeepStrictEqual(config, current?.config);
    });
    const reference = retained.length
      ? sortKeys({ ...baselinePayload, performance_profiles: retained })
      : baselinePayload;
    fs.mkdirSync(path.dirname(opts.baseline), { recursive: true });
    fs.writeFileSync(opts.baseline, JSON.stringify(reference, null, 2) + '\n');
  }

  const historyEntry = opts.label
    ? sortKeys({ ...baselinePayload, label: opts.label })
    : baselinePayload;

  const existing = [];
  if (fs.existsSync(opts.history)) {
    const rawLines = fs.readFileSync(opts.history, 'utf8').split(/\r?\n/);
    for (const line of rawLines) {
      const trimmed = line.trim();
      if (!trimmed) continue;
      existing.push(JSON.parse(trimmed));
    }
  }

  const deduped = new Map();
  for (const row of existing) {
    const key = `${row.revision}::${row.recorded_at}`;
    deduped.set(key, row);
  }
  const key = `${historyEntry.revision}::${historyEntry.recorded_at}`;
  const prior = deduped.get(key);
  deduped.set(key, prior?.label && !historyEntry.label ? { ...historyEntry, label: prior.label } : historyEntry);

  const ordered = Array.from(deduped.values()).sort((a, b) =>
    String(a.recorded_at).localeCompare(String(b.recorded_at)) || String(a.revision).localeCompare(String(b.revision)),
  );

  fs.mkdirSync(path.dirname(opts.history), { recursive: true });
  fs.writeFileSync(opts.history, ordered.map((row) => JSON.stringify(sortKeys(row))).join('\n') + '\n');

  console.log(
    `Recorded telemetry snapshot ${revision.slice(0, 12)} (${recordedAt}) — ${ordered.length} total snapshot(s) in ${path.relative(REPO_ROOT, opts.history)}.`,
  );
}

main();
