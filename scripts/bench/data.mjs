// Loads benchmark JSON lines and reduces them to medians per cell. The single source for the
// README tables, the charts and every number quoted elsewhere.
import { readFileSync } from 'node:fs';

export function loadRecords(files) {
  const records = files.flatMap((file) =>
    readFileSync(file, 'utf8')
      .split('\n')
      .filter((line) => line.trim() !== '')
      .map((line) => JSON.parse(line)),
  );
  const machines = new Set(records.map((r) => `${r.cpu}, ${r.cores} logical cores, ${r.ramGB} GB, ${r.os}, ${r.rustc}`));
  if (machines.size !== 1) throw new Error(`results mix machines: ${[...machines].join(' | ')}`);
  return { records, machine: [...machines][0] };
}

export function median(values) {
  const s = [...values].sort((a, b) => a - b);
  const mid = Math.floor(s.length / 2);
  return s.length % 2 === 1 ? s[mid] : (s[mid - 1] + s[mid]) / 2;
}

/** One workload and library over all repetitions. */
export function cell(records, workload, library) {
  const found = records.filter((r) => r.workload === workload && r.library === library);
  if (found.length === 0) throw new Error(`no measurement for ${workload} ${library}`);
  const ns = median(found.map((r) => r.ns));
  return { ns, millionsPerSecond: 1e3 / ns, count: found.length };
}

export const digits = (v) => v.toFixed(v >= 100 ? 0 : v >= 10 ? 1 : 2);
export const fmtNs = (v) => `${digits(v)} ns`;
export const fmtRatio = (ours, theirs) => `${(theirs / ours).toFixed(2)}×`;
