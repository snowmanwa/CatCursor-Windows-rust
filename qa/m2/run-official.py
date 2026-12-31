#!/usr/bin/env python3
"""Run the pinned, unmodified upstream conformance runner against an independent Rust adapter.

No reference fixtures or expected responses enter the adapter process except the official
runner's ordinary request envelopes (pack path + request). This script only checks evidence.
"""
import argparse
import hashlib
import json
import os
import platform
import re
import subprocess
import sys
import tempfile
import zipfile
from collections import Counter
from pathlib import Path

PIN = '583fa37d7279e24d60183fed1085a0430729fefe'
TAG = 'spec-v1.0'
PACK_SHA = {
    'all-skins': 'cae671224e76aa87f1a57b37a1ca934f9b889babd5d13d4c1d428e40ece43d1b',
    'animals': 'ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f',
    'batch4': 'f69700c7d7ab65ba9edb447a225712f12ee78b152ccee5c26ea07f8d0623eaaa',
}
CAPABILITIES = [
    'cc.raster.coat-calico.v1', 'cc.raster.coat-mask.v1', 'cc.raster.fur-shade.v1',
    'cc.raster.leg-shade.v1', 'cc.raster.ear-lining.v1', 'cc.raster.tail-material.v1',
    'cc.vector.canine-paint.v1',
]
BATCH4_DISABLED = [CAPABILITIES[i] for i in (3, 4, 5)]
STAGE_COUNTS = {
    'l1': ('all-skins', 'fixtures/conformance/all-skins.suite.json', {'l0': 1, 'l1': 96}, []),
    'batch4-l1': ('batch4', 'fixtures/batch4/batch4.suite.json', {'l0': 1, 'l1': 188}, []),
    'all7-l1-degrade': ('all-skins', 'fixtures/conformance/all-skins.suite.json', {'l1': 7}, CAPABILITIES),
    'all7-l2-degrade': ('animals', 'fixtures/conformance/all-skins.suite.json', {'l2': 7}, CAPABILITIES),
    'l2': ('animals', 'fixtures/conformance/all-skins.suite.json', {'l2': 1641}, []),
    'batch4': ('batch4', 'fixtures/batch4/batch4.suite.json', {'l0': 1, 'l1': 188, 'l2': 456}, []),
    'degrade': ('batch4', 'fixtures/batch4/batch4-capability-degrade.suite.json', {'l2': 7}, BATCH4_DISABLED),
    'degrade-all7': ('batch4', 'fixtures/batch4/batch4-capability-degrade.suite.json', {'l2': 7}, CAPABILITIES),
}


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def run(args, cwd, input_text=None, env=None, timeout=120):
    return subprocess.run([str(x) for x in args], cwd=cwd, input=input_text, env=env,
                          capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=timeout)


def read_json(path):
    return json.loads(path.read_text(encoding='utf-8'))


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2, allow_nan=False) + '\n', encoding='utf-8')


def write_text(path, value):
    path.write_text(value or '', encoding='utf-8')


def schema_audit(report, schema_path):
    # Upstream report.schema.json declares warnings as string[], but upstream's
    # own published batch4-capability-degrade report uses warning objects. Do
    # not rewrite either schema/report: distinguish this known inconsistency.
    import jsonschema
    schema = read_json(schema_path)
    errors = list(jsonschema.Draft202012Validator(schema).iter_errors(report))
    known, other = [], []
    for err in errors:
        path = list(err.path)
        item = {'path': path, 'error': err.message}
        if ('warnings' in path and path[:1] == ['stages'] and
                isinstance(err.instance, dict) and err.instance.get('code') == 'capability_skipped'
                and isinstance(err.instance.get('capability'), str)):
            known.append(item)
        else:
            other.append(item)
    return {'exactSchemaValid': not errors, 'knownUpstreamWarningObjectMismatch': known, 'otherErrors': other}


def audit_report(report, expected_sha, counts, degrade, exit_code):
    errors = []
    def check(cond, msg):
        if not cond:
            errors.append(msg)
    check(exit_code == 0, f'runner exit code {exit_code}, expected 0')
    check(report.get('ok') is True, 'runner did not report ok:true')
    check(report.get('pack', {}).get('sha256') == expected_sha, 'report pack SHA does not match pinned pack')
    adapter = report.get('adapter', {})
    check(adapter.get('ok') is True, 'adapter handshake failed')
    check(adapter.get('protocolVersion') == 1, 'protocolVersion != 1')
    check(adapter.get('formatVersion', {}).get('major') == 1, 'format major != 1')
    check(adapter.get('engine', {}).get('stack', '').lower() == 'rust', 'engine.stack is not rust')
    declared = adapter.get('declaredCapabilities') or []
    required = set(CAPABILITIES) - set(degrade)
    if not degrade:
        check(required <= set(declared), 'not all 7 capabilities declared; native M2 incomplete')
    else:
        check(not set(degrade).intersection(declared), 'disabled capabilities still declared')
    results = {}
    for stage in ('l0', 'l1', 'l2'):
        info = report.get('stages', {}).get(stage, {})
        if stage not in counts:
            check(info.get('enabled') is False, f'unexpected stage {stage}')
            continue
        checks = info.get('results', [])
        results[stage] = dict(Counter(v.get('status') for v in checks))
        check(info.get('enabled') is True and info.get('pass') is True, f'{stage} not enabled/pass')
        check(len(checks) == counts[stage], f'{stage} length {len(checks)} != {counts[stage]}')
        check(len(set(v.get('id') for v in checks)) == len(checks), f'{stage} duplicate ids')
        if degrade:
            check(all(v.get('status') == 'skipped' and v.get('degradeOk') is True and v.get('warnings')
                      and set(v.get('missingCapabilities') or []) <= set(v.get('skippedCapabilities') or [])
                      and bool(v.get('missingCapabilities')) and not v.get('errors')
                      for v in checks), f'{stage} not all explicitly skipped and degradeOk')
        else:
            check(all(v.get('status') == 'pass' and not v.get('errors') for v in checks),
                  f'{stage} not all native PASS (skips do not count)')
        if stage == 'l2' and not degrade:
            metrics = info.get('metrics') or {}
            check(metrics.get('sampleCount') == counts[stage], 'L2 metrics omit samples')
            check(metrics.get('skippedCount') == 0, 'L2 includes capability skips')
            check(metrics.get('avgMae', float('inf')) <= 1.5, 'L2 avgMAE > 1.5')
            check(metrics.get('avgPsnr', -float('inf')) >= 34, 'L2 avgPSNR < 34')
            check(metrics.get('worstMae', float('inf')) <= 3.0, 'L2 worstMAE > 3.0')
    summary = report.get('summary', {})
    total = sum(counts.values())
    check(summary.get('pass') == (0 if degrade else total), 'summary native pass count does not match')
    check(summary.get('skipped') == (total if degrade else 0), 'summary skipped count does not match')
    check(summary.get('degradedPass') == (total if degrade else 0), 'summary degradedPass count does not match')
    check(summary.get('fail') == 0 and summary.get('degradedFail') == 0, 'summary has failures')
    return {'ok': not errors, 'counts': results, 'errors': errors, 'runnerSummary': summary,
            'l2Metrics': report.get('stages', {}).get('l2', {}).get('metrics')}


def conformance(upstream, adapter, output, name):
    pack, suite, counts, degrade = STAGE_COUNTS[name]
    spec = upstream / 'spec'
    json_path = output / f'{name}.json'
    md_path = output / f'{name}.md'
    suite_path = spec / suite
    if name in ('all7-l1-degrade', 'all7-l2-degrade'):
        # Supplemental subset only. Original handoff suites are run verbatim. This
        # separately exercises all seven unique capability ids (batch4 has only
        # three ids represented across seven rows). No value/threshold changes.
        source = read_json(suite_path)
        field = 'l1' if name == 'all7-l1-degrade' else 'l2'
        section = source[field]
        rows_key = 'vectors' if field == 'l1' else 'goldens'
        rows = [r for r in section[rows_key] if (r.get('requires') if field == 'l1' else r.get('category') == 'capability')]
        if len(rows) != 7:
            raise RuntimeError('seven-capability supplemental subset count drifted')
        for row in rows:
            if row.get('image'):
                row['image'] = str(suite_path.parent / row['image'])
            if row.get('request', {}).get('packPath'):
                row['request']['packPath'] = str(suite_path.parent / row['request']['packPath'])
        derived = {'schemaVersion': 1, 'name': name + '-from-official-suite', field: {**section, rows_key: rows}}
        suite_path = output / (name + '.source-subset.json')
        write_json(suite_path, derived)
    argv = ['node', spec / 'tools/conformance-runner.cjs', '--adapter', adapter,
            '--pack', spec / f'generated/{pack}.ccpack', '--suite', suite_path,
            '--stages', ','.join(counts), '--mode', 'all', '--out', json_path,
            '--markdown', md_path, '--timeout', 900000]
    if degrade:
        argv += ['--disable-capabilities', ','.join(degrade)]
    env = os.environ.copy()
    env.pop('CC_PROTOCOL_DISABLE_CAPABILITIES', None)
    print(f'[{name}] Running official runner; stages={counts}, disabled={degrade}', flush=True)
    try:
        result = run(argv, upstream, env=env, timeout=5400)
        write_text(output / f'{name}.stdout.txt', result.stdout)
        write_text(output / f'{name}.stderr.txt', result.stderr)
        if not json_path.is_file():
            return {'ok': False, 'errors': [f'runner exited {result.returncode} without report'], 'argv': list(map(str, argv))}
        data = read_json(json_path)
        proof = audit_report(data, PACK_SHA[pack], counts, degrade, result.returncode)
        proof['schemaAudit'] = schema_audit(data, spec / 'schemas/report.schema.json')
        if proof['schemaAudit']['otherErrors']:
            proof['ok'] = False
            proof['errors'].append('unexpected report schema errors; see schemaAudit')
        proof['argv'] = list(map(str, argv))
        print(f'[{name}] {proof["runnerSummary"]} readiness={proof["ok"]}', flush=True)
        return proof
    except (OSError, ValueError, TypeError, AttributeError, subprocess.TimeoutExpired) as exc:
        return {'ok': False, 'errors': [str(exc)], 'argv': list(map(str, argv))}


def adapter_call(upstream, adapter, command, payload=None, disabled=None):
    env = os.environ.copy()
    env.pop('CC_PROTOCOL_DISABLE_CAPABILITIES', None)
    if disabled is not None:
        env['CC_PROTOCOL_DISABLE_CAPABILITIES'] = ','.join(disabled)
    input_text = payload if isinstance(payload, str) or payload is None else json.dumps(payload)
    try:
        r = run([adapter, command], upstream, input_text=input_text, env=env, timeout=120)
        try:
            response = json.loads(r.stdout)
        except json.JSONDecodeError:
            response = None
        return {'exitCode': r.returncode, 'response': response, 'stdout': r.stdout if response is None else None,
                'stderr': r.stderr}
    except (OSError, subprocess.TimeoutExpired) as exc:
        return {'exitCode': None, 'response': None, 'error': str(exc)}


def direct_cases(upstream, adapter, output):
    """Official L0 invokes the upstream Node validator, not Rust's reader. Direct cases additionally test Rust."""
    spec = upstream / 'spec'
    pack = spec / 'generated/animals.ccpack'
    req = {'skinKey': 'black', 'clipId': 'clip.idle', 'yawIndex': 0, 'direction': 16,
           'frame': 3, 'width': 600, 'height': 600}
    def envelope(command, path, request, out_path=None):
        data = {'protocolVersion': 1, 'command': command, 'packPath': str(path), 'request': request}
        if out_path is not None:
            data['outPath'] = str(out_path)
        return data
    cases = []
    def test(name, command, arg, predicate, disabled=None):
        info = adapter_call(upstream, adapter, command, arg, disabled)
        try:
            info['pass'] = bool(predicate(info, info['response']))
        except (AttributeError, TypeError, KeyError, ValueError, OSError) as exc:
            info['pass'] = False
            info['predicateError'] = str(exc)
        info['id'] = name
        cases.append(info)
        print(f'[direct] {name}: {"PASS" if info["pass"] else "FAIL"}', flush=True)
        return info
    def structured_failure(result, response):
        return result['exitCode'] in (0, 1, 2, 3) and response.get('ok') is False and bool(response.get('error'))
    def good_eval(result, response):
        return result['exitCode'] == 0 and response.get('ok') is True and len(response.get('result', {}).get('pose', [])) == 70
    test('capabilities-handshake', 'capabilities', None,
         lambda r, p: r['exitCode'] == 0 and p.get('protocolVersion') == 1 and p.get('command') == 'capabilities'
         and p.get('engine', {}).get('stack', '').lower() == 'rust' and p.get('formatVersion', {}).get('major') == 1
         and isinstance(p.get('capabilities'), list))
    test('capabilities-disable-all-seven', 'capabilities', None,
         lambda r, p: r['exitCode'] == 0 and not set(CAPABILITIES).intersection(p.get('capabilities', [])), CAPABILITIES)
    test('valid-consolidated-pack', 'eval', envelope('eval', pack, req), good_eval)
    # Minimal legal fixtures request the only frame/direction; any missing-model error is an actual coverage gap.
    tiny_req = {**req, 'direction': 1, 'frame': 0}
    for name in ('minimal', 'unknown-section', 'unknown-capability'):
        def accept_valid(r, p, n=name):
            if not good_eval(r, p):
                return False
            if n == 'minimal':
                return True
            ws = p.get('warnings') or []
            return bool(ws) and any((n.replace('-', '_') in str(w).lower()) for w in ws) if n == 'unknown-section' else bool(ws)
        test('valid-' + name, 'eval', envelope('eval', spec / f'fixtures/valid/{name}.ccpack', tiny_req), accept_valid)
    for invalid in sorted((spec / 'fixtures/invalid').glob('*.ccpack')):
        test('reject-' + invalid.stem, 'eval', envelope('eval', invalid, tiny_req), structured_failure)
    test('reject-malformed-json', 'eval', '{not json',
         lambda r, p: structured_failure(r, p) and r['exitCode'] == 2)
    test('reject-protocol-v2', 'eval', {**envelope('eval', pack, req), 'protocolVersion': 2}, structured_failure)
    test('reject-command-mismatch', 'eval', {**envelope('eval', pack, req), 'command': 'bench'}, structured_failure)
    test('reject-missing-pack', 'eval', {'protocolVersion': 1, 'command': 'eval', 'request': req}, structured_failure)
    for key, value in [('skinKey', '__missing_skin__'), ('clipId', '__missing_clip__'),
                       ('frame', -1), ('frame', 4294967295), ('yawIndex', 100), ('direction', 0)]:
        test('reject-request-' + key + '-' + str(value), 'eval', envelope('eval', pack, {**req, key: value}), structured_failure)
    with tempfile.TemporaryDirectory(prefix='cc-m2-direct-') as tmp:
        if sys.platform != 'win32':
            out = Path(tmp) / 'linux-unsupported.rgba'
            test('linux-render-unsupported-no-output', 'render', envelope('render', pack, req, out),
                 lambda r, p: structured_failure(r, p) and r['exitCode'] == 3 and p.get('errorCode') == 'unsupported'
                 and not out.exists())
        else:
            suite = read_json(spec / 'fixtures/conformance/all-skins.suite.json')
            cap_rows = [row for row in suite['l2']['goldens'] if row.get('category') == 'capability']
            for row in cap_rows:
                out = Path(tmp) / (re.sub(r'[^A-Za-z0-9_.-]', '_', row['id']) + '.rgba')
                def valid_image(r, p):
                    if r['exitCode'] != 0 or p.get('ok') is not True or not out.is_file():
                        return False
                    d = p.get('result', {}); b = out.read_bytes()
                    # independently check actual metadata and premultiplication, beyond runner's MAE gate.
                    if d.get('width') != 600 or d.get('height') != 600 or d.get('format') != 'rgba8-premul' or d.get('bytes') != len(b):
                        return False
                    if len(b) != 1440000 or d.get('sha256') != hashlib.sha256(b).hexdigest():
                        return False
                    return any(b[3::4]) and all(max(br, bg, bb) <= ba for br,bg,bb,ba in zip(b[0::4], b[1::4], b[2::4], b[3::4]))
                test('raw-rgba-' + row['id'], 'render', envelope('render', pack, row['request'], out), valid_image)
    write_json(output / 'direct-cases.json', cases)
    return {'ok': all(c['pass'] for c in cases), 'total': len(cases), 'pass': sum(c['pass'] for c in cases),
            'failed': [c['id'] for c in cases if not c['pass']]}


def measure_release(zip_path):
    if not zip_path:
        return {'status': 'not_covered', 'reason': 'No production M2 release archive supplied. Adapter-only bundle not a release.'}
    # Read existing archive only; do not build or publish releases. Require a true app archive and no external pack/goldens.
    path = Path(zip_path).resolve()
    with zipfile.ZipFile(path) as z:
        names = sorted(x.filename for x in z.infolist() if not x.is_dir())
    expected = {'CatCursorRust.exe', 'CatCursor.exe'}
    forbidden = [name for name in names if '.ccpack' in name.lower() or '.rgba' in name.lower()]
    has_app = any(Path(name).name in expected for name in names)
    return {'status': 'measured', 'path': str(path), 'bytes': path.stat().st_size, 'sha256': sha(path),
            'entries': names, 'hasAppExecutable': has_app, 'forbiddenExternalAssets': forbidden,
            'ok': has_app and not forbidden and path.stat().st_size <= 3800000}


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--upstream', type=Path, required=True)
    ap.add_argument('--adapter', type=Path, required=True)
    ap.add_argument('--out', type=Path, required=True)
    ap.add_argument('--release-zip', type=Path, help='Actual candidate app zip, never synthetic adapter bundle')
    ap.add_argument('--only', nargs='+', choices=[*STAGE_COUNTS, 'direct'],
                    help='Diagnostic subset. Does not qualify as complete M2 evidence. all7-l1-degrade tests a known fixture mismatch (single-cap expectedWhenMissing versus all disabled).')
    args = ap.parse_args()
    upstream = args.upstream.resolve(strict=True)
    adapter = args.adapter.resolve(strict=True)
    output = args.out.resolve()
    output.mkdir(parents=True, exist_ok=True)
    actual_commit = run(['git', 'rev-parse', 'HEAD'], upstream).stdout.strip()
    tag_commit = run(['git', 'rev-parse', f'{TAG}^{{commit}}'], upstream).stdout.strip()
    if actual_commit != PIN or tag_commit != PIN:
        raise SystemExit(f'wrong upstream spec: HEAD={actual_commit}, tag={tag_commit}, expected {PIN}')
    diff = run(['git', 'diff', '--exit-code', 'HEAD', '--', 'spec'], upstream)
    if diff.returncode != 0:
        raise SystemExit('upstream spec data or runner modified; refusing to run')
    for pack, expected in PACK_SHA.items():
        actual = sha(upstream / f'spec/generated/{pack}.ccpack')
        if actual != expected:
            raise SystemExit(f'wrong {pack} SHA {actual} expected {expected}')
    host = {'platform': platform.platform(), 'system': platform.system(), 'release': platform.release(),
            'machine': platform.machine(), 'processor': platform.processor(), 'cpuCount': os.cpu_count(),
            'python': sys.version, 'node': run(['node','--version'], upstream).stdout.strip()}
    for cmd in (['rustc','-vV'], ['cargo','-V']):
        try:
            actual = run(cmd, upstream)
            host[cmd[0]] = actual.stdout.strip() if actual.returncode == 0 else actual.stderr.strip()
        except OSError:
            host[cmd[0]] = 'UNAVAILABLE'
    native_windows = sys.platform == 'win32'
    enabled = (['l1', 'l2', 'batch4', 'degrade', 'degrade-all7', 'all7-l2-degrade', 'direct']
               if native_windows else ['l1', 'batch4-l1', 'direct'])
    if args.only:
        if not native_windows and any(x not in {*enabled, 'all7-l1-degrade'} for x in args.only):
            raise SystemExit('L2/batch4/degrade require Windows; do not create substitutes')
        enabled = args.only
    report = {'spec': {'tag': TAG, 'commit': PIN, 'packSha256': PACK_SHA,
                       'runnerSha256': sha(upstream / 'spec/tools/conformance-runner.cjs')},
              'adapter': {'path': str(adapter), 'bytes': adapter.stat().st_size, 'sha256': sha(adapter)},
              'host': host, 'nativeWindows': native_windows, 'requested': enabled, 'suites': {},
              'limits': {'l2AvgMae': 1.5, 'l2AvgPsnr': 34, 'l2WorstMae': 3.0, 'releaseZipBytes': 3800000},
              'coverage': {'l2': 'eligible' if native_windows else 'NOT RUN: Windows Direct2D required',
                           'benchmark': 'separate bench_same_machine.cjs report',
                           'physicalWindows11': 'NOT RUN: CI Windows runner is not physical Win11'}}
    for name in enabled:
        report['suites'][name] = direct_cases(upstream, adapter, output) if name == 'direct' else conformance(upstream, adapter, output, name)
        write_json(output / 'summary.partial.json', report)
    report['releaseZip'] = measure_release(args.release_zip)
    report['executedChecksOk'] = all(r['ok'] for r in report['suites'].values())
    report['conformanceComplete'] = native_windows and set(enabled) >= {'l1','l2','batch4','degrade','degrade-all7','all7-l2-degrade','direct'} and report['executedChecksOk']
    report['releaseZipGateOk'] = report['releaseZip'].get('ok') is True
    report['m2Ready'] = False  # requires independent review/bench and release evidence; not a claim from this script
    write_json(output / 'summary.json', report)
    print(json.dumps({k: report[k] for k in ('executedChecksOk', 'conformanceComplete', 'releaseZipGateOk', 'm2Ready')}, indent=2), flush=True)
    return 0 if report['executedChecksOk'] and (not args.release_zip or report['releaseZipGateOk']) else 1


if __name__ == '__main__':
    sys.exit(main())
