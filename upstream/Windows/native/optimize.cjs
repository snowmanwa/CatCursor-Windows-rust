/* Lossless post-processing for the baked frame atlas.
   Stores byte-identical frames once and points every table row at the same
   blob. Decoded pixels, cache keys and runtime behaviour are unchanged.
   Run after bake.cjs; safe to run more than once.
   (Re-deflating every PNG with zlib level 9 was measured at ~5-10% smaller
   but costs hundreds of ms per frame, so it is deliberately not done here.) */
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');

const dir = process.argv[2];
if (!dir) throw Error('usage: node optimize.cjs <dist/native>');
const header = fs.readFileSync(path.join(dir, 'clips.h'), 'utf8');
let total = 0;
for (const [, , start, dirs, count] of header.matchAll(/Clip (\w+)\{(\d+),(\d+),(\d+)\}/g))
    total = Math.max(total, +start + +dirs * +count);
if (!total) throw Error('no clips in clips.h');

const file = path.join(dir, 'frames.bin');
const src = fs.readFileSync(file);
const tableBytes = total * 24;
const rows = [];
for (let i = 0; i < total; i++) {
    const base = i * 24;
    rows.push({
        x: src.readInt32LE(base), y: src.readInt32LE(base + 4),
        w: src.readInt32LE(base + 8), h: src.readInt32LE(base + 12),
        off: src.readInt32LE(base + 16), len: src.readInt32LE(base + 20)
    });
}
const started = Date.now();
const byHash = new Map();
const entries = [];
const frameEntry = new Array(total);
let saved = 0;
for (let id = 0; id < total; id++) {
    const r = rows[id];
    if (r.off < tableBytes || r.off + r.len > src.length) throw Error('bad frame table row ' + id);
    const png = src.subarray(r.off, r.off + r.len);
    const key = crypto.createHash('sha1').update(png).digest('hex');
    let entry = byHash.get(key);
    if (entry) {
        saved += r.len;
    } else {
        entry = { offset: 0, data: png };
        byHash.set(key, entry);
        entries.push(entry);
    }
    frameEntry[id] = entry;
}
if (entries.length === total) {
    console.log('optimized', total, 'frames: no duplicates, atlas unchanged in', ((Date.now() - started) / 1000).toFixed(1), 's');
    process.exit(0);
}
const out = Buffer.alloc(tableBytes + entries.reduce((n, e) => n + e.data.length, 0));
let cursor = tableBytes;
for (const e of entries) {
    e.offset = cursor;
    e.data.copy(out, cursor);
    cursor += e.data.length;
}
for (let id = 0; id < total; id++) {
    const r = rows[id], e = frameEntry[id], base = id * 24;
    out.writeInt32LE(r.x, base); out.writeInt32LE(r.y, base + 4);
    out.writeInt32LE(r.w, base + 8); out.writeInt32LE(r.h, base + 12);
    out.writeInt32LE(e.offset, base + 16); out.writeInt32LE(e.data.length, base + 20);
}
const tmp = file + '.tmp';
fs.writeFileSync(tmp, out);
fs.renameSync(tmp, file);
console.log('optimized', total, 'frames:', entries.length, 'unique,',
    (src.length / 1048576).toFixed(2), 'MiB ->', (out.length / 1048576).toFixed(2), 'MiB, saved',
    (saved / 1048576).toFixed(2), 'MiB in', ((Date.now() - started) / 1000).toFixed(1), 's');