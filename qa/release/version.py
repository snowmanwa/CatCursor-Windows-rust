#!/usr/bin/env python3
"""Derive candidate identity from the checked-out repository, never publish."""
import argparse
import pathlib
import re
import subprocess
import tomllib

def stable(value):
    if not re.fullmatch(r'(?:0|[1-9][0-9]{0,4})(?:\.(?:0|[1-9][0-9]{0,4})){2}', value):
        raise ValueError(f'invalid numeric stable version: {value}')
    return tuple(map(int, value.split('.')))

def resolve(root):
    version = tomllib.loads((root / 'Cargo.toml').read_text(encoding='utf-8'))['package']['version']
    v = stable(version)
    if v < (1,0,1):
        raise ValueError('generic ChasePaw candidate requires >= v1.0.1')
    lock = tomllib.loads((root / 'Cargo.lock').read_text(encoding='utf-8'))
    own = [p['version'] for p in lock['package'] if p['name'] == 'catcursor-rust' and 'source' not in p]
    if own != [version]:
        raise ValueError('Cargo.lock project version mismatch')
    rc = (root / 'resources/app.rc').read_text(encoding='utf-8-sig')
    numeric = ','.join(str(i) for i in (*v, 0))
    for field in ('FILEVERSION', 'PRODUCTVERSION'):
        if re.findall(r'^\s*' + field + r'\s+(\d+,\d+,\d+,\d+)\s*$', rc, re.M) != [numeric]:
            raise ValueError(f'PE numeric {field} mismatch')
    for field in ('FileVersion', 'ProductVersion'):
        if re.findall(r'VALUE "' + field + r'", "([^"]+)"', rc) != [version]:
            raise ValueError(f'PE text {field} mismatch')
    if 'VALUE "ProductName", "CatCursor Rust"' not in rc or 'VALUE "FileDescription", "ChasePaw for Windows"' not in rc:
        raise ValueError('PE product compatibility identity changed')
    tags = subprocess.check_output(['git','tag','--merged','HEAD'], cwd=root, text=True).splitlines()
    previous = []
    for t in tags:
        if not t.startswith('v'):
            continue
        try:
            prev = stable(t[1:])
        except ValueError:
            continue
        if prev < v:
            previous.append((prev,t))
    if not previous:
        raise ValueError('no previous stable ancestor tag: checkout full history')
    return version, max(previous)[1]

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--root', type=pathlib.Path, default=pathlib.Path('.'))
    p.add_argument('--github-output', type=pathlib.Path)
    p.add_argument('--branch')
    a = p.parse_args()
    version, previous = resolve(a.root)
    if a.branch and a.branch != f'candidate/chasepaw-v{version}':
        raise ValueError('candidate branch/tag/version mismatch')
    result = f'version={version}\nprevious_tag={previous}\n'
    print(result, end='')
    if a.github_output:
        with a.github_output.open('a', encoding='utf-8') as f:
            f.write(result)

if __name__ == '__main__':
    main()
