// Export CatRig animal data + JS hook fingerprints for the native C++ rig.
//
//   node export_animals.cjs                 regenerate animals_gen.h + port-manifest.json
//   node export_animals.cjs --check         verify generated files are current and all hook families are known
//   node export_animals.cjs --out <dir>     write somewhere else (port-manifest.json goes there too)
//
// Local skins use Resources/cat.js + calico.js + golden.js + native/skins.cjs.
// The upstream golden retriever lives in Resources/animals.js and is loaded in
// an isolated VM so its own CatRig globals never mix with the local fork.
'use strict';
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const crypto = require('crypto');

const args = process.argv.slice(2);
const CHECK = args.includes('--check');
const arg = (name, def) => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : def; };
const ROOT = path.resolve(__dirname, '../../../..');
const SRC = path.resolve(arg('--src', path.join(ROOT, 'Resources')));
const OUT = path.resolve(arg('--out', path.join(__dirname, '..')));
const KNOWN_FILE = path.join(__dirname, 'known_hooks.json');

// Hook bit order must match enum HookBit in rig_engine.h.
const HOOKS = ['face', 'faceUnder', 'ears', 'skull', 'paint', 'pose', 'lumps'];
// lumps is an extra capability; breeds sharing the core hooks belong to the
// same family (upstream golden = canine + lumps).
const FAMILY_CORE = ['face', 'faceUnder', 'ears', 'skull', 'paint', 'pose'];
const HEX = v => typeof v === 'string' && /^#[0-9a-fA-F]{6}$/.test(v) ? parseInt(v.slice(1), 16) : null;
const fnSrc = f => Function.prototype.toString.call(f);
const fnHash = f => crypto.createHash('sha1').update(fnSrc(f)).digest('hex').slice(0, 12);

function loadLocal() {
    for (const rel of ['cat.js', 'calico.js', 'golden.js']) {
        const p = path.join(SRC, rel);
        try { delete require.cache[require.resolve(p)]; } catch {}
    }
    globalThis.window = globalThis;
    try {
        const canvas = require(path.join(ROOT, 'Windows/native/node_modules/@napi-rs/canvas'));
        globalThis.CatCalicoCanvas = canvas.createCanvas;
    } catch { globalThis.CatCalicoCanvas = function () {}; }
    require(path.join(SRC, 'cat.js'));
    require(path.join(SRC, 'calico.js'));
    require(path.join(SRC, 'golden.js'));
    require(path.join(ROOT, 'Windows/native/skins.cjs'));
    return { CatRig: globalThis.CatRig, CatClips: globalThis.CatClips };
}
function loadUpstream() {
    const ctx = { console };
    ctx.globalThis = ctx;
    vm.createContext(ctx);
    vm.runInContext(fs.readFileSync(path.join(SRC, 'animals.js'), 'utf8'), ctx, { filename: 'animals.js' });
    return { CatRig: ctx.CatRig, CatClips: ctx.CatClips };
}

function hashHooks(animal) {
    const out = {};
    for (const h of HOOKS) if (typeof animal[h] === 'function') out[h] = fnHash(animal[h]);
    return out;
}
function hookMask(hooks) {
    let m = 0;
    for (let i = 0; i < HOOKS.length; i++) if (hooks[HOOKS[i]]) m |= 1 << i;
    return m;
}
function coreSignature(hooks) {
    return FAMILY_CORE.map(h => hooks[h] ? `${h}:${hooks[h]}` : '').join('|');
}
function classifyOwner(name, animal, hooks, rig, known) {
    const sig = coreSignature(hooks);
    const entry = known.families[sig];
    if (entry) return { family: entry.family, signature: sig, known: true, cppStatus: entry.cppStatus, cppSupports: entry.cppSupports || 0 };
    const nKeys = Object.keys(hooks).length;
    const guessed = nKeys === 0 ? 'standard'
        : animal.kind === 'dog' ? 'canine'
        : animal.kind === 'rabbit' ? 'rabbit'
        : name === 'hamster' ? 'hamster'
        : name === 'calicoCat' ? 'calico'
        : name === 'golden' ? 'golden_shaded'
        : name === 'panda' ? 'panda'
        : name === 'maodie' ? 'maodie' : name;
    return { family: nKeys === 0 ? 'standard' : 'unmapped_' + crypto.createHash('sha1').update(sig).digest('hex').slice(0, 6), suggested: guessed, signature: sig, known: nKeys === 0, cppStatus: 'pending', cppSupports: 0 };
}

function colorFields(coat) {
    const c = coat || {};
    const out = {};
    for (const k of ['fur','rim','eye','lid','mouth','stripe','ear','tan','cream','pink','light','nose','tongue','back','tip']) {
        const v = HEX(c[k]);
        if (v !== null) out[k] = v;
    }
    if (HEX(c.pupil) !== null) { out.hasPupil = true; out.pupil = HEX(c.pupil); }
    if (out.stripe !== undefined) out.hasStripe = true;
    if (c.socks) out.socks = true;
    if (Array.isArray(c.spin) && c.spin.length >= 2) {
        const rgb = a => ((a[0] << 16) | (a[1] << 8) | a[2]) >>> 0;
        out.spin0 = rgb(c.spin[0]); out.spin1 = rgb(c.spin[1]);
    }
    return out;
}

const skinsPath = path.join(__dirname, '..', 'skins.json');
const skinsSrc = JSON.parse(fs.readFileSync(skinsPath, 'utf8'));
const local = loadLocal();
const upstream = loadUpstream();
const rigs = { local, upstream };
const known = fs.existsSync(KNOWN_FILE) ? JSON.parse(fs.readFileSync(KNOWN_FILE, 'utf8')) : { families: {} };
const warnings = [];

const manifest = {
    schema: 2,
    generator: 'Windows/native/rig/tools/export_animals.cjs',
    source: 'Resources/cat.js + calico.js + golden.js + native/skins.cjs; Resources/animals.js (upstream VM)',
    arrays: ['black','orange','calico','golden','panda','maodie','dog','pug','dachshund','retriever','hamster','rabbit'],
    rigs: {},
};
for (const [rigName, rig] of Object.entries(rigs)) {
    const rigOut = { animals: {} };
    for (const [name, a] of Object.entries(rig.CatRig.ANIMALS || {})) {
        const hooks = hashHooks(a);
        const cls = classifyOwner(name, a, hooks, rigName, known);
        const coats = Object.entries(rig.CatRig.COATS || {})
            .filter(([cn, c]) => c.animal === name || (name === 'cat' && !c.animal))
            .map(([cn]) => cn);
        rigOut.animals[name] = {
            kind: a.kind || '', word: a.word || '', dim: a.dim || {}, body: a.body || {},
            hooks, hookMask: hookMask(hooks),
            family: cls.family, signature: cls.signature, known: cls.known, cppStatus: cls.cppStatus, cppSupports: cls.cppSupports,
            suggestedFamily: cls.suggested || '', coats,
        };
        if (!cls.known) warnings.push(`${rigName}:${name} has unmapped hook family ${cls.family} (suggest "${cls.suggested}")`);
    }
    manifest.rigs[rigName] = rigOut;
}

// Resolve each user-facing skin against the two rigs.
const skins = [];
for (const s of skinsSrc) {
    const rig = rigs[s.rig];
    if (!rig) throw Error(`unknown rig ${s.rig} for skin ${s.key}`);
    const coat = (rig.CatRig.COATS || {})[s.coat];
    if (!coat) throw Error(`coat ${s.coat} not found in ${s.rig} for skin ${s.key}`);
    const owner = coat.animal || (s.rig === 'local' && rig.CatRig.ANIMALS[s.coat] ? s.coat : s.animal);
    const animal = (rig.CatRig.ANIMALS || {})[owner];
    if (!animal) throw Error(`owner animal ${owner} not found for skin ${s.key}`);
    const info = manifest.rigs[s.rig].animals[owner];
    if (!info) throw Error(`animal ${owner} missing from manifest for skin ${s.key}`);
    skins.push({ ...s, owner, animalScale: Number(animal.scale) || 1, coatObj: coat, animalObj: animal, hookMask: info.hookMask, hooks: info.hooks, family: info.family, signature: info.signature, known: info.known, cppStatus: info.cppStatus });
}
if (skins.length !== skinsSrc.length) throw Error('skin count mismatch');

manifest.skins = skins.map(s => ({
    key: s.key, title: s.title, rig: s.rig, coat: s.coat, animationAnimal: s.animal, owner: s.owner,
    animalScale: s.animalScale, family: s.family, signature: s.signature, known: s.known, cppStatus: s.cppStatus,
    hookMask: s.hookMask, hooks: s.hooks,
}));
const famMap = new Map();
for (const s of manifest.skins) {
    const k = s.signature || '(standard)';
    if (!famMap.has(k)) famMap.set(k, { signature: k, family: s.family, known: s.known, cppStatus: s.cppStatus, skins: [], rigs: {}, suggested: manifest.rigs[s.rig].animals[s.owner].suggestedFamily });
    const f = famMap.get(k);
    if (!f.skins.includes(s.key)) f.skins.push(s.key);
    f.rigs[s.rig] = true;
}
manifest.families = [...famMap.values()];

// ------------------------- header generation -------------------------
const fmt = v => {
    if (typeof v !== 'number') throw Error('bad number ' + v);
    return Number.isInteger(v) ? `${v}.0` : String(v);
};
function emitSpec(s) {
    const L = [];
    const a = s.animalObj;
    const dim = a.dim || {}, body = a.body || {};
    L.push('    s.skull = {' + dim.skull.map(fmt).join(', ') + '};');
    for (const k of ['thigh','shin','upper','fore','tailN','tailLen','tailR0','tailR1','outline','eyeAz','eyeEl','eyeR','eyeW','spinEl','spinR','spokeL','spokeW']) {
        if (dim[k] !== undefined) L.push(`    s.${k} = ${fmt(dim[k])};`);
    }
    for (const k of ['pelvis','mid','chest','neck','front']) if (body[k]) L.push(`    s.${k}R[0] = ${fmt(body[k][0])}; s.${k}R[1] = ${fmt(body[k][1])};`);
    if (body.back) for (let i = 0; i < 2; i++) L.push(`    s.backR[${i}][0] = ${fmt(body.back[i][0])}; s.backR[${i}][1] = ${fmt(body.back[i][1])};`);
    if (body.paw !== undefined) L.push(`    s.pawR = ${fmt(body.paw)};`);
    if (body.foot) L.push(`    s.footR[0] = ${fmt(body.foot[0])}; s.footR[1] = ${fmt(body.foot[1])}; s.footR[2] = ${fmt(body.foot[2])};`);
    L.push(`    s.scale = ${fmt(s.animalScale)};`);
    L.push(`    s.headScale = ${fmt(a.head === undefined ? 1 : a.head)}; s.headPull = ${fmt(a.headPull === undefined ? 1 : a.headPull)};`);
    L.push(`    s.earMelt = ${fmt(a.earMelt === undefined ? 0 : a.earMelt)};`);
    L.push(`    s.earLoose = ${a.earLoose ? 'true' : 'false'}; s.bubble = ${fmt(a.bubble || 0)};`);
    L.push(`    s.eyes = ${a.eyes === false ? 'false' : 'true'}; s.mouth = ${a.mouth === false ? 'false' : 'true'};`);
    L.push(`    s.word = ${JSON.stringify(a.word || '')}; s.kind = ${JSON.stringify(a.kind || '')};`);
    const cf = colorFields(s.coatObj);
    for (const [k, v] of Object.entries(cf)) {
        if (typeof v === 'boolean') L.push(`    s.colors.${k} = ${v ? 'true' : 'false'};`);
        else L.push(`    s.colors.${k} = 0x${v.toString(16).toUpperCase().padStart(6,'0')}u;`);
    }
    return L.join('\n');
}
let hdr = `// AUTO-GENERATED by Windows/native/rig/tools/export_animals.cjs\n// Source: Resources/cat.js + calico.js + golden.js + native/skins.cjs (local), Resources/animals.js (upstream VM).\n// Do not edit by hand. Re-run the exporter after changing animals/coats/hooks.\n#pragma once\n#include <cstdint>\n#include "rig_engine.h"\n\nnamespace ccgen {\n\n`;
hdr += `struct SkinDef {\n    const char* key;\n    const char* title;\n    const char* rig;\n    const char* animal;       // animation species passed to CatClips\n    const char* coat;\n    const char* owner;        // CatRig animal that owns the coat and hooks\n    const char* family;       // reusable C++ hook family\n    double animalScale;\n    uint32_t jsHooks;         // required hooks (HookBit mask)\n    cc::AnimalSpec spec;\n};\n\n`;
skins.forEach((s, i) => {
    hdr += `inline cc::AnimalSpec makeSpec_${i}() {\n    cc::AnimalSpec s;\n${emitSpec(s)}\n    return s;\n}\n\n`;
});
hdr += `inline const SkinDef* allSkins() {\n    static const SkinDef skins[] = {\n`;
let hdrEntries = '';
skins.forEach((s, i) => {
    hdrEntries += `        { ${JSON.stringify(s.key)}, ${JSON.stringify(s.title)}, ${JSON.stringify(s.rig)}, ${JSON.stringify(s.animal)}, ${JSON.stringify(s.coat)}, ${JSON.stringify(s.owner)}, ${JSON.stringify(s.family)}, ${fmt(s.animalScale)}, ${s.hookMask}u, makeSpec_${i}() },\n`;
});
hdr += hdrEntries + `    };\n    return skins;\n}\ninline constexpr int kSkinCount = ${skins.length};\n\n} // namespace ccgen\n`;

const manifestTxt = JSON.stringify(manifest, null, 2) + '\n';
const headerPath = path.join(OUT, 'animals_gen.h');
const manifestPath = path.join(OUT, 'port-manifest.json');

let drift = false;
if (CHECK) {
    const curH = fs.existsSync(headerPath) ? fs.readFileSync(headerPath, 'utf8') : '';
    const curM = fs.existsSync(manifestPath) ? fs.readFileSync(manifestPath, 'utf8') : '';
    if (curH !== hdr) { console.error('DRIFT animals_gen.h differs; re-run export_animals.cjs'); drift = true; }
    if (curM !== manifestTxt) { console.error('DRIFT port-manifest.json differs; re-run export_animals.cjs'); drift = true; }
    for (const w of warnings) { console.error('WARN ' + w); drift = true; }
    if (drift) process.exit(1);
    console.log(`export check OK: ${skins.length} skins, ${manifest.families.length} hook families`);
    process.exit(0);
}
fs.mkdirSync(OUT, { recursive: true });
fs.writeFileSync(headerPath, hdr);
fs.writeFileSync(manifestPath, manifestTxt);
console.log(`exported ${skins.length} skins / ${manifest.families.length} hook families -> ${headerPath}`);
for (const f of manifest.families) console.log(`  family ${f.family.padEnd(14)} ${f.known ? f.cppStatus.padEnd(12) : 'UNMAPPED     '} skins=${f.skins.join(',')}`);
for (const w of warnings) console.warn('  WARN ' + w);