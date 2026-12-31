#!/usr/bin/env python3
"""Measure a *research adapter* diagnostic bundle, not a production desktop release."""
import argparse
import hashlib
import json
import subprocess
import sys
import zipfile
import zlib
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('--upstream', type=Path, required=True)
p.add_argument('--adapter', type=Path, required=True)
p.add_argument('--out', type=Path, required=True)
a = p.parse_args()
src = a.upstream.resolve(strict=True)
exe = a.adapter.resolve(strict=True)
out = a.out.resolve()
out.mkdir(parents=True, exist_ok=True)
hashb = lambda b: hashlib.sha256(b).hexdigest()
pack = src / 'spec/generated/animals.ccpack'
pack_data = pack.read_bytes()
assert hashb(pack_data) == 'ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f'
exe_data = exe.read_bytes()
files = {
    exe.name: exe_data,
    'animals.ccpack': pack_data,
    'LICENSE': (src / 'spec/LICENSE').read_bytes(),
    'NOTICE.md': (src / 'spec/NOTICE.md').read_bytes(),
    'README.txt': b'CatCursor M2 research adapter for conformance only. NOT a production app/release.\nOfficial asset pack is separate test input; no images/golden fixtures.\n',
}
zip_path = out / 'm2-research-adapter.zip'
with zipfile.ZipFile(zip_path, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
    for name, data in sorted(files.items()):
        zi = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
        archive.writestr(zi, data, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
zip_bytes = zip_path.read_bytes()
# Run the untouched upstream size tool with explicit candidate artifact paths.
# Its numeric thresholds are useful, but they cannot establish desktop app release readiness.
argv = ['node', str(src / 'spec/tools/check-size-gate.cjs'), '--exe', str(exe), '--zip', str(zip_path),
        '--out', str(out / 'official-research-size.json')]
run = subprocess.run(argv, cwd=src, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=120)
(out / 'official-research-size.stdout.txt').write_text(run.stdout, encoding='utf-8')
(out / 'official-research-size.stderr.txt').write_text(run.stderr, encoding='utf-8')
co = zlib.compressobj(9, zlib.DEFLATED, -15)
raw_deflate = co.compress(exe_data) + co.flush()
report = {'researchAdapterOnly': True, 'productionAppRelease': 'NOT BUILT / NOT VERIFIED',
          'note': 'Adapter+external ccpack research bundle is not a compliant desktop release archive; formal app size remains uncovered.',
          'adapter': {'path': str(exe), 'bytes': len(exe_data), 'sha256': hashb(exe_data), 'deflate9Bytes':len(raw_deflate)},
          'diagnosticZip': {'path': str(zip_path), 'bytes':len(zip_bytes),'sha256':hashb(zip_bytes),
                            'contents':[{ 'name':k,'bytes':len(v),'sha256':hashb(v)} for k,v in sorted(files.items())]},
          'upstreamSizeGateExitCode':run.returncode, 'numericBudgetOk':run.returncode == 0 and len(zip_bytes) <= 3800000}
(out / 'research-size-summary.json').write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
print(json.dumps(report, indent=2))
sys.exit(0 if report['numericBudgetOk'] else 1)
