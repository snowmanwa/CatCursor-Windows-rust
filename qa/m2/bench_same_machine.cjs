#!/usr/bin/env node
'use strict';
// Run the official eval-pack workload on both adapters on one machine,
// then apply spec-v1.0 historical baseline limits separately. Do not confuse
// this process benchmark with physical Win11 desktop/render or memory QA.
const fs=require('node:fs'),path=require('node:path'),cp=require('node:child_process'),os=require('node:os'),crypto=require('node:crypto');
const args=process.argv.slice(2);
function opt(name,fallback=null){const i=args.indexOf(name);if(i<0)return fallback;if(!args[i+1]||args[i+1].startsWith('--'))throw Error('missing '+name+' value');return args[i+1]}
const rust=path.resolve(opt('--rust')||(()=>{throw Error('--rust is required')})());
const upstream=path.resolve(opt('--upstream')||(()=>{throw Error('--upstream is required')})());
const cppPath=opt('--cpp');
const cpp=cppPath?path.resolve(cppPath):null;
const pack=path.resolve(opt('--pack',path.join(upstream,'spec','generated','animals.ccpack')));
const out=path.resolve(opt('--out','m2-bench-same-machine.json'));
const rounds=Number(opt('--runs','3')), iterations=Number(opt('--iterations','60'));
if(rounds!==3||iterations!==60)throw Error('formal gate requires exactly 3 rounds x 60 iterations');
const keys=['firstFrameMs','singleFrameMsP50','singleFrameMsP95','skinSwitchMs','fps','memoryMiB'];
const baseline=JSON.parse(fs.readFileSync(path.join(upstream,'spec','tools','bench-baseline.json'),'utf8'));
const packBytes=fs.readFileSync(pack);
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const officialPack=JSON.parse(fs.readFileSync(path.join(upstream,'spec','generated','animals.manifest.json'),'utf8')).pack;
const officialPackMatches=packBytes.length===officialPack.sizeBytes&&sha(packBytes)===officialPack.sha256;
function version(cmd,argv){const r=cp.spawnSync(cmd,argv,{encoding:'utf8',timeout:30000});return r.status===0?r.stdout.trim():null}
const specCommit=version('git',['-C',upstream,'rev-parse','HEAD']);
if(specCommit!=='583fa37d7279e24d60183fed1085a0430729fefe')throw Error('unexpected spec commit '+specCommit);
const rustVersion=version('rustc',['-Vv']),cargoVersion=version('cargo',['-V']);
function run(adapter,kind){
  // Reference gate sends the minimal envelope; include protocolVersion and
  // command too for validation without changing the eval-pack workload.
  const input=JSON.stringify({protocolVersion:1,command:'bench',packPath:pack,request:{iterations}});
  const res=cp.spawnSync(adapter,['bench'],{input,encoding:'utf8',cwd:upstream,timeout:90000,env:{...process.env,CC_PROTOCOL_DISABLE_CAPABILITIES:''}});
  if(res.error||res.status!==0)throw Error(kind+' adapter bench failed: '+(res.error||res.stderr||res.stdout));
  const response=JSON.parse(res.stdout);
  if(response.protocolVersion!==1||response.command!=='bench'||response.ok!==true)throw Error(kind+' invalid bench envelope: '+res.stdout);
  const r=response.result,w=r?.workloads;
  if(!r?.engine||!['name','version','stack'].every(k=>typeof r.engine[k]==='string')||r.packBytes!==packBytes.length)throw Error(kind+' engine/pack mismatch');
  if(!Array.isArray(w)||w.length!==1||w[0].name!=='eval-pack'||w[0].iterations!==iterations)throw Error(kind+' workload mismatch');
  for(const k of keys)if(!Number.isFinite(r.summary?.[k])||r.summary[k]<=0||w[0].metrics?.[k]!==r.summary[k])throw Error(kind+' invalid metric '+k);
  // Validate all metric values per bench.schema.json, not only gate keys.
  for(const m of [r.summary,w[0].metrics])for(const [k,v] of Object.entries(m))
    if(typeof v!=='number'||!Number.isFinite(v)||v<0)throw Error(kind+' invalid metric '+k);
  return response;
}
function metadata(exe){
  return {path:exe,bytes:fs.statSync(exe).size,sha256:sha(fs.readFileSync(exe))};
}
function validateSchema(responses){
  const schema=path.join(upstream,'spec','schemas','bench.schema.json');
  const py=opt('--python','python'), code=[
    'import json,sys,jsonschema',
    'schema=json.load(open(sys.argv[1],encoding="utf-8"))',
    'v=jsonschema.Draft202012Validator(schema)',
    'results=json.load(sys.stdin)',
    'errors=[{"response":i,"path":list(e.path),"error":e.message} for i,r in enumerate(results) for e in v.iter_errors(r["result"])]',
    'print(json.dumps({"validated":len(results),"errors":errors,"ok":not errors}))',
    'sys.exit(1 if errors else 0)'
  ].join('\n');
  const r=cp.spawnSync(py,['-c',code,schema],{input:JSON.stringify(responses),encoding:'utf8',timeout:60000});
  try {return {...JSON.parse(r.stdout),schema,exitCode:r.status}} catch(e){return {schema,validated:0,ok:false,exitCode:r.status,error:String(r.error||r.stderr||e)}}
}
function median(runs){
  return Object.fromEntries(keys.map(k=>[k,runs.map(r=>r.result.summary[k]).sort((a,b)=>a-b)[1]]));
}
function gate(actual,base){
  const limits={},checks={};
  for(const k of keys){limits[k]=k==='fps'?base[k]*baseline.minFpsFraction:base[k]*baseline.maxRegressionFactor;checks[k]=k==='fps'?actual[k]>=limits[k]:actual[k]<=limits[k]}
  return {baseline:base,limits,checks,ok:Object.values(checks).every(Boolean)};
}
const report={
  schema:1,generatedAt:new Date().toISOString(),specTag:'spec-v1.0',specCommit,formalPackVerified:officialPackMatches,
  host:{platform:process.platform,arch:process.arch,osRelease:os.release(),osVersion:os.version(),cpus:os.cpus().map(c=>({model:c.model,speedMHz:c.speed})),logicalCpuCount:os.cpus().length,totalRamMiB:os.totalmem()/1048576,nodeVersion:process.version,rustVersion,cargoVersion,buildProfile:opt('--profile','not supplied')},
  pack:{path:pack,bytes:packBytes.length,sha256:sha(packBytes)},
  workload:{name:'eval-pack',iterations,rounds,scheduling:'rotating skin, clip per skin cycle, yawIndex=0, direction=1, (i*7)%frameCount; adapter first frame separately'},
  rust:{binary:metadata(rust),sourceCommit:version('git',['-C',path.join(__dirname,'..','..'),'rev-parse','HEAD']),sourceStatus:version('git',['-C',path.join(__dirname,'..','..'),'status','--porcelain']),rawRuns:[]},
  cppReference:cpp?{binary:metadata(cpp),rawRuns:[]}:null,
  notes:[
    'memoryMiB is process working set (Windows) or VmRSS (Linux); not desktop private commitment',
    'fps is reciprocal median eval latency, not rendered/application FPS',
    'skinSwitchMs is reference P95 proxy, not a dedicated switch test',
    'steadyCpuPercent is the elapsed eval duty ratio, not measured process CPU',
    'Historical handwritten C++ threshold baseline is upstream bench-baseline.json; the same-machine C++ executable is the new M1 reference adapter, not a measured historical legacy implementation',
    'No same-machine legacy v0.8 desktop runtime comparison is claimed by this script',
    'Timing does not replace official L0/L1/L2 conformance or cache/physical Win11 performance tests'
  ]
};
let failure=null;
try {
  for(let i=0;i<rounds;i++) {
    // Alternate execution order to reduce deterministic scheduler bias.
    if(cpp&&i%2===1)report.cppReference.rawRuns.push(run(cpp,'cpp'));
    report.rust.rawRuns.push(run(rust,'rust'));
    if(cpp&&i%2===0)report.cppReference.rawRuns.push(run(cpp,'cpp'));
  }
  report.rust.median=median(report.rust.rawRuns);
  report.officialHistoricalGate=gate(report.rust.median,baseline.baseline);
  if(cpp){
    report.cppReference.median=median(report.cppReference.rawRuns);
    report.sameMachineCppReferenceGate=gate(report.rust.median,report.cppReference.median);
  }
  report.schemaValidation=validateSchema([...report.rust.rawRuns,...(report.cppReference?.rawRuns||[])]);
  report.hostEligibleForFormalWindows=process.platform==='win32';
  report.toolchainVerified=Boolean(rustVersion&&cargoVersion&&report.host.buildProfile==='release');
  report.ok=Boolean(report.hostEligibleForFormalWindows&&report.toolchainVerified&&report.formalPackVerified&&report.schemaValidation.ok&&report.officialHistoricalGate.ok&&report.sameMachineCppReferenceGate?.ok);
} catch(e){failure=e;report.ok=false;report.error=String(e)}
fs.mkdirSync(path.dirname(out),{recursive:true});
fs.writeFileSync(out,JSON.stringify(report,null,2)+'\n');
const fmt=v=>typeof v==='number'?v.toFixed(3):'未测';
const md=['# CatCursor M2 同机 eval-pack 基准','',`- 规范：${report.specTag} (${specCommit})`,`- 系统：${report.host.platform} ${report.host.osVersion}；CPU：${report.host.cpus[0]?.model} × ${report.host.logicalCpuCount}；Rust：${rustVersion?.split('\n')[0]||'未测'}；构建：${report.host.buildProfile}`,`- Pack SHA-256：${report.pack.sha256}；${report.pack.bytes} B；3 × 60`,'','| 指标 | Rust 中位数 | 当前 C++ M1 同机 | 上游历史基线 | 历史门禁 | 当前 M1 同机门禁 |','|---|---:|---:|---:|---|---|',...keys.map(k=>`| ${k} | ${fmt(report.rust.median?.[k])} | ${fmt(report.cppReference?.median?.[k])} | ${fmt(baseline.baseline[k])} | ${report.officialHistoricalGate?.checks[k]??'未测'} | ${report.sameMachineCppReferenceGate?.checks[k]??'未测'} |`),'',`**正式 Windows benchmark 门禁：${report.ok?'通过':'未通过/未覆盖'}**`,...(failure?[`错误：${failure}`]:[]),'',...report.notes.map(x=>'- '+x),''].join('\n');
fs.writeFileSync(out.replace(/\.json$/i,'')+'.md',md);
console.log(JSON.stringify({out,ok:report.ok,officialHistoricalGate:report.officialHistoricalGate,sameMachineCppReferenceGate:report.sameMachineCppReferenceGate,error:report.error},null,2));
if(!report.ok)process.exitCode=1;
