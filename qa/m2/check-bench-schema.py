#!/usr/bin/env python3
"""Validate full measured payloads from each independent adapter against official schema."""
import argparse
import json
import sys
from pathlib import Path
from jsonschema import Draft202012Validator

p = argparse.ArgumentParser()
p.add_argument('--upstream', type=Path, required=True)
p.add_argument('--report', type=Path, required=True)
a = p.parse_args()
schema = json.loads((a.upstream / 'spec/schemas/bench.schema.json').read_text(encoding='utf-8'))
report = json.loads(a.report.read_text(encoding='utf-8'))
validator = Draft202012Validator(schema)
results = []
for engine in ('rust', 'cppReference'):
    raw = ((report.get(engine) or {}).get('rawRuns') or [])
    if len(raw) != 3:
        results.append({'engine': engine, 'error': f'expected 3 measured rounds, got {len(raw)}'})
    for i, resp in enumerate(raw, 1):
        for err in validator.iter_errors(resp.get('result')):
            results.append({'engine': engine, 'round': i, 'path': list(err.path), 'error': err.message})
status = {'ok': not results, 'errors': results, 'schema': 'spec/schemas/bench.schema.json',
          'roundsExpectedPerEngine': 3}
a.report.with_name('benchmark-schema.json').write_text(json.dumps(status, indent=2) + '\n', encoding='utf-8')
print(json.dumps(status, indent=2))
sys.exit(0 if status['ok'] else 1)
