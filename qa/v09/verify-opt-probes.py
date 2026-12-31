#!/usr/bin/env python3
"""Fail closed on combined optimization drift; Linux probes, not app timing gates."""
import json,sys,pathlib
p=pathlib.Path(sys.argv[1])
def pair(k):return [json.loads((p/f'{k}-{x}.json').read_text()) for x in ('before','after')]
a,b=pair('v09_f32_frame_probe');assert a['samples']==b['samples']==1616 and a['sha256']==b['sha256'],(a,b)
a,b=pair('v09_eval_perf_probe');assert a['drawSha256']==b['drawSha256'] and a['smoothedSha256']==b['smoothedSha256'];assert len(a['coats'])==len(b['coats'])==15
assert sum(x['evaluations'] for x in a['coats'])==sum(x['evaluations'] for x in b['coats'])==129027
assert sum(x['draws'] for x in a['coats'])==sum(x['draws'] for x in b['coats'])==2376
assert all(x['coat']==y['coat'] and x['evalSha']==y['evalSha'] for x,y in zip(a['coats'],b['coats']))
a,b=pair('v09_metadata_alloc_probe');assert not a['fullPackLoadedAfterDrop'] and not b['fullPackLoadedAfterDrop'];assert a['packReleasedBytes']-b['packReleasedBytes']>=5_500_000,(a,b)
print('Combined probes: exact command and per-coat eval hashes plus compact heap passed.')
