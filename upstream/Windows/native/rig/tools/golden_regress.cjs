// Golden-frame regression: render every sample with the JS CatRig (truth) and
// with the native C++ rig, then compare pixels.
//
//   node golden_regress.cjs [--skin black] [--exe <rig_test.exe>] [--json out.json]
//                            [--quick] [--max-mae 1.5] [--min-psnr 34]
//
// The JS side mirrors bake.cjs (local rig + upstream VM for the retriever).
// Add a new skin adapter in animal_hooks.h and this script can verify it
// automatically as soon as `rig_test --list-skins` marks it renderable.
'use strict';
const fs = require('fs');
const os = require('os');
const path = require('path');
const vm = require('vm');
const cp = require('child_process');

const args = process.argv.slice(2);
const arg = (name, def) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : def; };
const has = name => args.includes(name);
const ROOT = path.resolve(__dirname, '../../../..');
const SRC = path.join(ROOT, 'Resources');
const NATIVE = path.join(ROOT, 'Windows/native');
const EXE = path.resolve(arg('--exe', path.join(__dirname, '..', 'tests', 'build', 'rig_test.exe')));
const SKIN_KEY = arg('--skin', 'black');
const QUICK = has('--quick');
const JSON_OUT = arg('--json', null);
const ARTIFACTS = arg('--artifacts', null);
const MAX_MAE = Number(arg('--max-mae', '1.5'));
const MIN_PSNR = Number(arg('--min-psnr', '34'));
const MAX_WORST = Number(arg('--max-worst', '3.0'));
const canvasPkg = require(path.join(NATIVE, 'node_modules/@napi-rs/canvas'));
const { createCanvas, loadImage } = canvasPkg;

const CLIPS = [
    ['walk',16,24],['run',16,20],['idle',16,6],['stretch',16,8],
    ['pawLeft',8,15],['pawRight',8,15],['pawBoth',8,18],
    ['sit',1,18],['lieDown',1,40],['sleep',1,36],['wake',1,26],
    ['roll',1,26],['spinFall',1,74],['purr360',1,56],['meow',1,28],
];
const skins = JSON.parse(fs.readFileSync(path.join(__dirname, '..', 'skins.json'), 'utf8'));
const skinDef = skins.find(s => s.key === SKIN_KEY);
if (!skinDef) { console.error('unknown skin', SKIN_KEY); process.exit(2); }
if (!fs.existsSync(EXE)) { console.error('missing native exe', EXE, '(build tests/build_test.cmd first)'); process.exit(2); }

// ---- load JS truth rigs exactly like bake.cjs ----
globalThis.window = globalThis;
globalThis.CatCalicoCanvas = createCanvas;
require(path.join(SRC, 'cat.js'));
const { stylePose } = require(path.join(NATIVE, 'skins.cjs'));
require(path.join(SRC, 'calico.js'));
require(path.join(SRC, 'golden.js'));
const local = { CatRig: globalThis.CatRig, CatClips: globalThis.CatClips };
const upstream = { console };
upstream.globalThis = upstream;
vm.createContext(upstream);
vm.runInContext(fs.readFileSync(path.join(SRC, 'animals.js'), 'utf8'), upstream, { filename: 'animals.js' });

const listOut = cp.spawnSync(EXE, ['--list-skins'], { encoding: 'utf8' });
if (listOut.status !== 0) { console.error(listOut.stderr || listOut.stdout); process.exit(2); }
const nativeLine = listOut.stdout.split(/\r?\n/).find(l => l.startsWith(SKIN_KEY.padEnd(10)));
if (!nativeLine || !/renderable=1/.test(nativeLine)) {
    console.error(`skin ${SKIN_KEY} is not renderable natively yet:\n${nativeLine || '(missing)'}`);
    process.exit(3);
}

const isUp = skinDef.rig === 'upstream';
const rig = isUp ? upstream : local;
const animal = rig.CatRig.ANIMALS[skinDef.animal] || rig.CatRig.ANIMALS[skinDef.coat];
const animalScale = Number(animal && animal.scale) || 1;
rig.CatRig.coat = skinDef.coat;
rig.CatClips.animal = skinDef.animal;
const truthCanvas = createCanvas(600, 600);
const tctx = truthCanvas.getContext('2d');

function renderTruth(clip, dirs, count, yawIdx, f) {
    const c = rig.CatClips.clips[clip];
    const yaw = dirs === 1 ? -Math.PI / 4 : 2 * Math.PI * yawIdx / dirs;
    const t = f / (c.loop ? count : count - 1);
    const pose = clip === 'stretch' ? rig.CatClips.stretchAt(t, 24) : c.pose(t, yaw);
    pose.root.yaw += yaw;
    if (clip === 'sleep') pose.fx.phase = t;
    if (!isUp) stylePose(skinDef.coat, clip, t, pose);
    tctx.resetTransform();
    tctx.clearRect(0, 0, 600, 600);
    tctx.save();
    tctx.translate(300, 300);
    tctx.scale(2 * animalScale, 2 * animalScale);
    rig.CatRig.draw(tctx, pose, { coat: skinDef.coat });
    tctx.restore();
    return new Uint8ClampedArray(tctx.getImageData(0, 0, 600, 600).data);
}
async function rgbaPng(file) {
    const img = await loadImage(file);
    const c = createCanvas(600, 600), g = c.getContext('2d');
    g.clearRect(0, 0, 600, 600); g.drawImage(img, 0, 0);
    return g.getImageData(0, 0, 600, 600).data;
}
function compare(a, b) {
    let union = 0, sum = 0, sumSq = 0, max = 0, gt16 = 0;
    for (let i = 0; i < a.length; i += 4) {
        const aa = a[i + 3], ab = b[i + 3];
        if (!aa && !ab) continue;
        union++;
        let pm = 0;
        for (let k = 0; k < 3; k++) {
            const d = Math.abs(a[i + k] * aa / 255 - b[i + k] * ab / 255);
            sum += d; sumSq += d * d; if (d > max) max = d; if (d > pm) pm = d;
        }
        const da = Math.abs(aa - ab);
        sum += da; sumSq += da * da; if (da > max) max = da; if (da > pm) pm = da;
        if (pm > 16) gt16++;
    }
    const n = union * 4, rmse = Math.sqrt(sumSq / Math.max(n, 1));
    return { mae: sum / Math.max(n, 1), rmse, psnr: sumSq === 0 ? 99 : 20 * Math.log10(255 / rmse), max, gt16: 100 * gt16 / Math.max(union, 1) };
}

async function main() {
    const jobs = [];
    for (const [clip, dirs, count] of CLIPS) {
        if (QUICK && !['walk', 'sit', 'pawLeft', 'sleep', 'spinFall', 'meow'].includes(clip)) continue;
        const yaws = dirs === 1 ? [0] : [0, Math.floor(dirs / 4), Math.floor(dirs / 2), dirs - 1];
        const frames = QUICK ? [Math.floor(count * 0.53)] : [Math.floor(count * 0.13), Math.floor(count * 0.53), Math.max(0, count - 1)];
        for (const y of new Set(yaws)) for (const f of new Set(frames)) jobs.push({ clip, dirs, count, yawIdx: y, f });
    }
    const outDir = ARTIFACTS ? path.resolve(ARTIFACTS) : fs.mkdtempSync(path.join(os.tmpdir(), 'cc-rig-golden-'));
    fs.mkdirSync(outDir, { recursive: true });
    const results = [];
    let sumMae = 0, sumPsnr = 0, sumGt = 0, worst = { mae: -1 };
    for (let i = 0; i < jobs.length; i++) {
        const j = jobs[i];
        const name = `${j.clip}_${j.yawIdx}_${j.f}`;
        const png = path.join(outDir, name + '.png');
        const r = cp.spawnSync(EXE, ['render', png, j.clip, String(j.yawIdx), String(j.dirs), String(j.f), String(j.count), '600', '2', '--skin', SKIN_KEY], { encoding: 'utf8' });
        if (r.status !== 0) throw Error(r.stderr || r.stdout);
        const live = await rgbaPng(png);
        const truth = renderTruth(j.clip, j.dirs, j.count, j.yawIdx, j.f);
        if (ARTIFACTS) {
            const tc = createCanvas(600, 600), tg = tc.getContext('2d');
            const im = tg.createImageData(600, 600); im.data.set(truth); tg.putImageData(im, 0, 0);
            fs.writeFileSync(path.join(outDir, name + '.truth.png'), tc.toBuffer('image/png'));
        }
        const m = compare(truth, live);
        const row = { ...j, ...m };
        results.push(row);
        sumMae += m.mae; sumPsnr += m.psnr; sumGt += m.gt16;
        if (m.mae > worst.mae) worst = row;
        if (!ARTIFACTS) fs.unlinkSync(png);
        if ((i + 1) % 12 === 0 || i === jobs.length - 1) console.log(`progress ${i + 1}/${jobs.length} worst MAE=${worst.mae.toFixed(3)} (${worst.clip} y${worst.yawIdx} f${worst.f})`);
    }
    const n = jobs.length;
    const avgMae = sumMae / n, avgPsnr = sumPsnr / n, avgGt = sumGt / n;
    const byClip = {};
    for (const r of results) {
        const b = (byClip[r.clip] ??= { n: 0, mae: 0, psnr: 0, maxMae: 0 });
        b.n++; b.mae += r.mae; b.psnr += r.psnr; b.maxMae = Math.max(b.maxMae, r.mae);
    }
    console.log(`\nskin=${SKIN_KEY} samples=${n}  avgMAE=${avgMae.toFixed(3)}  avgPSNR=${avgPsnr.toFixed(2)}dB  >16=${avgGt.toFixed(2)}%  worst=${worst.mae.toFixed(3)} (${worst.clip} yaw=${worst.yawIdx} f=${worst.f})`);
    for (const [clip, b] of Object.entries(byClip)) console.log(`  ${clip.padEnd(10)} n=${String(b.n).padStart(2)} avgMAE=${(b.mae / b.n).toFixed(3)} maxMAE=${b.maxMae.toFixed(3)} avgPSNR=${(b.psnr / b.n).toFixed(2)}dB`);
    const pass = avgMae <= MAX_MAE && avgPsnr >= MIN_PSNR && worst.mae <= MAX_WORST;
    console.log(`GOLDEN ${pass ? 'PASS' : 'FAIL'} (limits: avgMAE<=${MAX_MAE} avgPSNR>=${MIN_PSNR} worstMAE<=${MAX_WORST})`);
    if (JSON_OUT) {
        fs.mkdirSync(path.dirname(path.resolve(JSON_OUT)), { recursive: true });
        fs.writeFileSync(JSON_OUT, JSON.stringify({ skin: SKIN_KEY, samples: n, avgMae, avgPsnr, avgGt, worst, limits: { MAX_MAE, MIN_PSNR, MAX_WORST }, pass, results }, null, 2));
    }
    if (!pass) process.exit(1);
}
main().catch(e => { console.error(e.stack || String(e)); process.exit(1); });

