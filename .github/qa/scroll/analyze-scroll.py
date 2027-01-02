"""Scratch-only analyzer; CPU handler/paint evidence, not DWM present latency."""
import csv, math, pathlib, sys, json
def read(p):
    with p.open(encoding="utf-8-sig", newline="") as f: return list(csv.DictReader(f))
def ints(row, names):
    return [int(row[n]) for n in names.split()]
def pct(xs):
    a=sorted(xs)
    return dict(n=len(a),p50_ms=a[math.ceil(len(a)*.5)-1] if a else None,p95_ms=a[math.ceil(len(a)*.95)-1] if a else None,max_ms=a[-1] if a else None)
def agg(d):
    cases=read(d/'cases.csv');out=[]
    for c in cases:
        i=int(c['case']);pre=d/f'{i:02}';ev=read(pre.with_name(pre.name+'-events.csv'));posts=read(pre.with_name(pre.name+'-queued.csv'))
        for e in ev:
            for k in e: e[k]=int(e[k])
        for p in posts:
            p.update(sequence=int(p['sequence']),enqueue_us=int(p['enqueue_us']),delta=int(p['delta']),posted=p['posted']=='true')
        wheel=sorted((e for e in ev if e['message']==0x20a and e['kind']==1),key=lambda e:e['start_us'])
        posted=[p for p in posts if p['posted']]
        complete=len(wheel)==len(posts)==len(posted) and all(w['wheel_delta']==p['delta'] and w['start_us']>=p['enqueue_us'] for w,p in zip(wheel,posts))
        dispatch=pct([(w['start_us']-p['enqueue_us'])/1000 for w,p in zip(wheel,posts)] if complete else [])
        main=[e for e in ev if e['kind']==0 and e['message']==0xf]
        panel=sorted((e for e in ev if e['kind']==1 and e['message']==0xf),key=lambda e:e['end_us'])
        child=[e for e in ev if e['kind']==2 and e['message']==0xf]
        timer=[e for e in ev if e['kind']==0 and e['message']==0x113]
        full=sum(e['client_px']>0 and e['dirty_bounding_px']>=e['client_px'] for e in main)
        scroll_start,scroll_end,scroll_max=ints(c,'scroll_start scroll_end scroll_max')
        changed=[];prev=scroll_start
        for e in panel:
            if e['scroll_after']>=0 and e['scroll_after']!=prev:
                changed.append(e);prev=e['scroll_after']
        # The last wheel consumed before each changed panel paint starts;
        # multiple wheels may coalesce. CPU-side correlation, not physical display timing.
        lats=[];prior_end=-1
        if complete:
            for e in changed:
                idx=next((j for j in reversed(range(len(wheel))) if prior_end<wheel[j]['end_us']<=e['start_us']),None)
                if idx is not None:lats.append((e['end_us']-posts[idx]['enqueue_us'])/1000)
                prior_end=e['end_us']
        expected=scroll_start if c['scenario']=='steady' else min(scroll_max,scroll_start+48)
        material_stable=(c['backdrop_start']==c['backdrop_active'])
        status=('MATERIAL_CHANGED' if not material_stable else 'HIGH_CONTRAST_FAIL' if c['high_contrast']=='true' and c['backdrop_active']=='true' else 'NO_SCROLL' if scroll_max<=0 else 'DELIVERY_UNVERIFIED' if not complete else 'LAYOUT_FAIL' if int(c['layout_errors']) else 'SCROLL_FAIL' if scroll_end!=expected else 'NO_CHANGED_PAINT' if not changed else 'PASS_CPU_PATH')
        wall,cpu0,cpu1=ints(c,'wall_us cpu_100ns_pre cpu_100ns_post')
        def durations(x):return pct([(e['end_us']-e['start_us'])/1000 for e in x])
        out.append(dict(**c,result=status,dwm_present_frame_timing='UNMEASURED',display_mica_verification='UNVERIFIED_HOSTED',posts=len(posts),dispatched=len(wheel),main_wm_paint=len(main),panel_wm_paint=len(panel),child_wm_paint=len(child),wheel_timer=len(timer),drawitem=sum(e['message']==0x2b for e in ev),main_full_dirty_bounding_rect=full,changed_panel_paints=len(changed),cpu_pct_single_core=(cpu1-cpu0)*10/wall if wall else None,dispatcher=dispatch,main_cpu_paint=durations(main),panel_cpu_paint=durations(panel),child_cpu_paint=durations(child),timer_cpu_handler=durations(timer),changed_cpu_paint_interval=pct([(b['end_us']-a['end_us'])/1000 for a,b in zip(changed,changed[1:])]),last_enqueued_wheel_to_changed_panel_cpu_end=pct(lats),actual_physical_175_dpi=c['dpi_kind']=='actual' and c['actual_dpi']=='168' and c['layout_dpi']=='168'))
    assert len(out)==30, f'incomplete case capture {len(out)}/30'
    controls={p.stem:p.read_text().strip() for p in d.glob('*.txt')}
    return dict(cases=out,controls=controls)
if __name__=='__main__':
    for arg in sys.argv[1:]:
        d=pathlib.Path(arg);r=agg(d)
        (d/'analysis.json').write_text(json.dumps(r,indent=2,ensure_ascii=False))
        print(d, 'cases',len(r['cases']),{s:sum(c['result']==s for c in r['cases']) for s in set(c['result'] for c in r['cases'])})
        for c in r['cases']:
            if c['dpi_kind']=='actual' and c['scenario']=='steady':
                print(c['tab'],'dpi',c['actual_dpi'],'dark',c['dark'],'opaque',c['forced_opaque'],'backdrop',c['backdrop_active'],'changed',c['changed_panel_paints'],'panel_cpu_p95_ms',c['panel_cpu_paint']['p95_ms'],'queue_to_changed_cpu_end_p95_ms',c['last_enqueued_wheel_to_changed_panel_cpu_end']['p95_ms'],c['result'])
