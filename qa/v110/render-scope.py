#!/usr/bin/env python3
"""Targeted native regression based on pinned published ledgers, no image replay."""
from pathlib import Path
import collections,importlib.util,json,sys
mode,folder=sys.argv[1:3]
folder=Path(folder);folder.mkdir(parents=True,exist_ok=True)
root=Path(__file__).resolve().parents[2]
spec=importlib.util.spec_from_file_location("historic",root/"qa/v101/verify-render.py")
historic=importlib.util.module_from_spec(spec);spec.loader.exec_module(historic)

if mode=="probe":
    # Reuse original independently verified Direct2D render/crop probe. Extend
    # only coverage, so command and hash algorithms are unchanged.
    s=(root/"qa/v101/render-proof.rs").read_text()
    marker=' if a[1]=="--transitions"{'
    assert s.count(marker)==1
    code=r''' if a[1]=="--v110-matrix"{
      use clip_index::{Clip,supports_rest_cycle};
      let mut n=0usize;
      for coat in 0..15u32 {for size in [55u32,78,116]{for dpi in [100u32,125,150,175,200]{
        let clip=if supports_rest_cycle(coat as u8){Clip::NkSpinFall}else{Clip::SpinFall};
        let m=clip.meta_for(coat as u8).unwrap();
        let target=id(coat,clip as u32,m.dirs/2,m.count/2);
        let scale=f64::from(dpi)*f64::from(size)/20000.;
        let mut row=capture(target,scale,None,None);
        row["coat"]=json!(coat);row["kind"]=json!(clip as u32);row["size"]=json!(size);row["dpi"]=json!(dpi);row["scale"]=json!(scale);
        serde_json::to_writer(&mut out,&row).unwrap();writeln!(out).unwrap();n+=1;
      }}}
      assert_eq!(n,225);drop(pack);
 }else if a[1]=="--transitions"{'''
    (root/"examples/v110_render_proof.rs").write_text(s.replace(marker,code))
elif mode in ("prepare","verify"):
    # Select a canonical sample per original coat/clip; add all special-action
    # representatives from the public golden ledger. Entire 3630 historical
    # ledger hash is validated before selecting; no threshold or replay.
    rows=historic.strict_rows(folder);groups=collections.defaultdict(list)
    for i,r in enumerate(rows):
        if not r["source_kind"]:
            groups[(int(r["coat_index"]),int(r["clip_kind"]))].append(i)
    selected=[]
    for key,indices in sorted(groups.items()):
        if key[1] in (8,9,10,11,12,13,14,15,39,40):
            chosen={indices[0],indices[len(indices)//2],indices[-1]}
        else:chosen={indices[len(indices)//2]}
        selected.extend(sorted(chosen))
    selected=sorted(set(selected))
    assert {int(rows[i]["coat_index"]) for i in selected}==set(range(15))
    inputs=[historic.strict_input(rows[i],i) for i in selected]
    if mode=="prepare":
        historic.write_jsonl(folder/"inputs.jsonl",inputs)
        print("TARGETED_GOLDEN_SAMPLES",len(inputs), "of original 3630; all 15 coats")
    else:
        actual=historic.read_jsonl(folder/"actual.jsonl");assert len(actual)==len(inputs)
        result=[]
        for i,a in zip(selected,actual,strict=True):
            b=rows[i];assert a['index']==i and a['sample_id']==b['sample_id']
            rec={'index':i,'sample_id':a['sample_id'],'coat':int(b['coat_index']),'kind':int(b['clip_kind'])}
            for m in historic.MODES:rec['published_'+m]=b['rust_'+m];rec['actual_'+m]=a.get(m)
            rec["ok"]=all(rec['published_'+m]==rec['actual_'+m] for m in historic.MODES)
            result.append(rec)
        fails=[r for r in result if not r["ok"]]
        historic.write_jsonl(folder/'failed-inputs.jsonl',[historic.strict_input(rows[r['index']],r['index']) for r in fails])
        historic.write_report(folder,result,{'scope':'targeted unchanged render engine x64 vs confirmed historical exact ledger','samples':len(result),'exact':len(result)-len(fails),'full_repeated':False,'historical_full_count':3630,'ok':not fails,'first_failures':fails[:8]})
        sys.exit(bool(fails))
elif mode=="matrix":
    rows=historic.read_jsonl(folder/"dpi-matrix.jsonl")
    assert len(rows)==225
    assert {(r["coat"],r["size"],r["dpi"]) for r in rows}=={(c,s,d) for c in range(15) for s in (55,78,116) for d in (100,125,150,175,200)}
    for r in rows:
        assert len(r["commands_sha256"])==len(r["raw600_sha256"])==len(r["crop_sha256"])==64
        assert all(x>0 for x in r["cropXYWH"][2:]),r
    print("DPI_MATRIX_NATIVE_OK 225 distinct coat/size/DPI combinations, independently generated commands and native D2D; not physical screen scaling")
else:raise ValueError(mode)
