#!/usr/bin/env python3
"""READ-ONLY release-route ledger on the original repository identity.

Run before bridge publication (pre v1.2.0), once bridge is public on old slug
(pre v1.3.0), and after explicitly authorised actual rename (post v1.3.0).
This script NEVER renames, tags, publishes, installs or sends credentials to
web/CDN hosts. Location signed query strings are never written to evidence.
"""
import argparse,hashlib,json,os,pathlib,re,sys
import urllib.error,urllib.parse,urllib.request

RID=1516715242
OLD='snowmanwa/CatCursor-Windows-rust'
NEW='snowmanwa/ChasePaw'
HOST='github.com'
API='api.github.com'
CDN={'release-assets.githubusercontent.com','objects.githubusercontent.com'}
LIMIT=32*1024*1024
REDIRECT={301,302,303,307,308}

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*args,**kwargs): return None

opener=urllib.request.build_opener(NoRedirect)
def need(c,m):
    if not c: raise ValueError(m)
def sha(b): return hashlib.sha256(b).hexdigest()
def parse(url):
    need(isinstance(url,str) and 0<len(url)<=8192 and all(32<ord(c)<127 for c in url) and '\\' not in url,'invalid URL characters')
    u=urllib.parse.urlsplit(url)
    need(u.scheme=='https' and u.netloc in {HOST,API,*CDN} and u.hostname==u.netloc and not u.fragment
         and not u.username and not u.password and not u.port and '%' not in u.path,'unsafe transport target')
    need(all(c not in ('.','..','') for c in u.path.strip('/').split('/')) and u.path.startswith('/'),'unsafe path')
    return u
def canon_path(url):
    u=parse(url)
    return f'https://{u.netloc}{u.path}'
def request(url,cap=1024*1024,read=True,api_token=False):
    u=parse(url)
    headers={'User-Agent':'ChasePaw-readonly-route-QA/1.0','Accept-Encoding':'identity'}
    if u.netloc==API:
        headers['Accept']='application/vnd.github+json'
        headers['X-GitHub-Api-Version']='2022-11-28'
        token=os.environ.get('GH_TOKEN','') if api_token else ''
        if token:headers['Authorization']='Bearer '+token
    req=urllib.request.Request(url,headers=headers,method='GET')
    try:
        with opener.open(req,timeout=35) as r:
            b=r.read(cap+1) if read else b''
            need(len(b)<=cap,'body exceeds fixed safety cap')
            return r.status,r.headers.get('Location'),b
    except urllib.error.HTTPError as e:
        try:return e.code,e.headers.get('Location'),e.read(min(cap,65536)+1) if read else b''
        finally:e.close()
def location(current,loc):
    need(isinstance(loc,str) and loc and len(loc)<=8192,'missing redirect Location')
    if loc.startswith('/'):
        need(not loc.startswith('//'),'scheme-relative redirect denied')
        loc='https://'+parse(current).netloc+loc
    parse(loc)
    return loc
def cdn_ok(u):
    p=parse(u)
    parts=p.path.strip('/').split('/')
    return p.netloc in CDN and len(parts)==3 and bool(re.fullmatch(r'github-production-release-asset(?:-[A-Za-z0-9]{1,64})?',parts[0])) and parts[1]==str(RID) and re.fullmatch(r'[0-9a-fA-F-]{1,128}',parts[2]) and bool(p.query)
def walk(url,allowed,end,cap=1024*1024,read=True,token=False,max_hops=4):
    ledger=[];seen=set()
    for i in range(max_hops+1):
        p=parse(url);need(url not in seen,'redirect loop');seen.add(url)
        need(allowed(url),'unexpected request target '+canon_path(url))
        code,loc,b=request(url,cap,read,token)
        row={'status':code,'request':canon_path(url),'has_signed_query':bool(p.query)}
        if code in REDIRECT:
            need(i<max_hops,'too many redirects')
            nxt=location(url,loc)
            row['redirect']=canon_path(nxt)
            ledger.append(row)
            need(allowed(nxt),'redirect outside fixed route '+canon_path(nxt))
            url=nxt;continue
        ledger.append(row)
        need(end(code,url,b),f'unexpected terminal response {code}: {canon_path(url)}')
        return url,b,ledger
    raise AssertionError('unreachable route')
def api_route(suffix):
    paths={f'/repos/{r}{suffix}' for r in (OLD,NEW)}|{f'/repositories/{RID}{suffix}'}
    return lambda u:parse(u).netloc==API and parse(u).path in paths and not parse(u).query
def repo_meta(url):
    def final(code,u,b):
        if code!=200:return False
        j=json.loads(b);return j.get('id')==RID and j.get('full_name') in (OLD,NEW)
    end,b,ledger=walk(url,api_route(''),final,token=True)
    return json.loads(b),ledger
def web_route(suffixes):
    paths={f'/{slug}{part}' for slug in (OLD,NEW) for part in suffixes}
    return lambda u:parse(u).netloc==HOST and parse(u).path in paths and not parse(u).query
def asset_route(tag,name):
    github=web_route([f'/releases/download/{tag}/{name}'])
    return lambda u:github(u) or cdn_ok(u)
def metadata_api(slug,tag):
    suffix=f'/releases/tags/{tag}'
    def final(code,u,b):
        if code!=200:return False
        m=json.loads(b)
        return m.get('tag_name')==tag and m.get('draft') is False and m.get('prerelease') is False and isinstance(m.get('assets'),list)
    _,b,ledger=walk(f'https://{API}/repos/{slug}{suffix}',api_route(suffix),final,token=True)
    return json.loads(b),ledger
def asset_meta(m,tag,name,canonical):
    rows=[x for x in m['assets'] if x.get('name')==name]
    need(len(rows)==1,'missing/ambiguous exact asset '+name)
    a=rows[0];n=a.get('size');d=a.get('digest')
    need(isinstance(n,int) and 0<n<=LIMIT and isinstance(d,str) and re.fullmatch(r'sha256:[0-9a-f]{64}',d),'invalid metadata for '+name)
    need(a.get('state')=='uploaded' and a.get('browser_download_url')==f'https://{HOST}/{canonical}/releases/download/{tag}/{name}','unexpected active canonical asset URL '+name)
    return n,d.removeprefix('sha256:')
def download(slug,tag,name,want):
    n,d=want
    def final(code,u,b):return code==200 and bool(cdn_ok(u)) and len(b)==n and sha(b)==d
    _,body,ledger=walk(f'https://{HOST}/{slug}/releases/download/{tag}/{name}',asset_route(tag,name),final,cap=n,max_hops=4)
    return body,ledger
def pe_machine(raw,arch):
    need(len(raw)>=64 and raw[:2]==b'MZ','invalid native EXE DOS')
    i=int.from_bytes(raw[60:64],'little')
    need(i>=64 and i+94<=len(raw) and raw[i:i+4]==b'PE\0\0','invalid native EXE header')
    expected={'x64':0x8664,'arm64':0xaa64}[arch]
    need(int.from_bytes(raw[i+4:i+6],'little')==expected and int.from_bytes(raw[i+24:i+26],'little')==0x20b,'wrong native EXE architecture')
def run(stage,tag,out):
    canonical=OLD if stage=='pre' else NEW
    result={'stage':stage,'actual_network':True,'repo_id':RID,'expected_canonical':canonical,'expected_public_tag':tag,
            'scope':'read-only real current routes; not a binary updater execution or installation','routes':{},'assets':{}}
    meta,ledger=repo_meta(f'https://{API}/repositories/{RID}')
    need(meta['full_name']==canonical,'stable ID maps to unexpected canonical slug')
    need(meta.get('private') is False and meta.get('owner',{}).get('login')=='snowmanwa','repository visibility or owner changed')
    result['routes']['numeric_id']=ledger
    for slug in (OLD,NEW):
        start=f'https://{API}/repos/{slug}'
        if stage=='pre' and slug==NEW:
            code,loc,_=request(start,token_api_limit(),True,True)
            # 404 is an absence/visibility result, not a reservation or rename approval.
            need(code==404,'new slug did not return expected pre-rename 404; investigate collision/permissions')
            result['routes']['new_repo_before']=[{'status':code,'request':start}]
            continue
        m,h=repo_meta(start);need(m['full_name']==canonical,'slug maps to a different canonical repository')
        result['routes']['api_repo_'+slug.split('/')[1]]=h
        allowed=web_route(['/releases/latest',f'/releases/tag/{tag}'])
        final=lambda c,u,b:c==200 and parse(u).path==f'/{canonical}/releases/tag/{tag}'
        _,_,h=walk(f'https://{HOST}/{slug}/releases/latest',allowed,final,read=False,max_hops=3)
        result['routes']['web_latest_'+slug.split('/')[1]]=h
        _,_,h=walk(f'https://{HOST}/{slug}/releases/tag/{tag}',allowed,final,read=False,max_hops=3)
        result['routes']['web_tag_'+slug.split('/')[1]]=h
    release,h=metadata_api(canonical,tag);result['routes']['canonical_release_metadata']=h
    if stage=='post':
        other,h=metadata_api(OLD,tag);result['routes']['old_release_metadata']=h
        select=lambda r:sorted((x.get('name'),x.get('size'),x.get('digest'),x.get('browser_download_url')) for x in r['assets'])
        need(select(release)==select(other),'old release metadata alias disagrees')
    manifest,checks=None,None
    for name in ('build-manifest.json','SHA256SUMS.txt',*[f'CatCursor-Rust-{tag}-Windows-{a}.exe' for a in ('x64','arm64')]):
        want=asset_meta(release,tag,name,canonical)
        body,h=download(canonical,tag,name,want)
        result['assets'][name]={'sha256':want[1],'bytes':want[0],'canonical_route':h}
        if stage=='post':
            # Actual old URL still works, despite old installed binary strictly
            # rejecting the renamed metadata/latest intermediate redirects.
            old_body,oh=download(OLD,tag,name,want);need(old_body==body,'old asset alias bytes changed')
            result['assets'][name]['old_route']=oh
        if name=='build-manifest.json':manifest=json.loads(body)
        elif name=='SHA256SUMS.txt':
            checks={}
            for row in body.decode('ascii').splitlines():
                h,n=row.split('  ');need(not n in checks and re.fullmatch(r'[0-9a-f]{64}',h),'malformed or duplicate sums')
                checks[n]=h
        else:pe_machine(body,'arm64' if name.endswith('-arm64.exe') else 'x64')
    need(manifest and checks and manifest['version']==tag[1:],'manifest version mismatch')
    need(checks['build-manifest.json']==result['assets']['build-manifest.json']['sha256'],'manifest checksum disagrees')
    for a in ('x64','arm64'):
        name=f'CatCursor-Rust-{tag}-Windows-{a}.exe';m=manifest['architectures'][a]['exe'];want=result['assets'][name]
        need(m['name']==name and m['bytes']==want['bytes'] and m['sha256']==want['sha256']==checks[name],'old alias metadata or manifest/SHA disagreement')
    result['status']='PASS'
    out.write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))
def token_api_limit():return 1024*1024
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--stage',choices=['pre','post'],required=True);p.add_argument('--tag',required=True);p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args()
    need(re.fullmatch(r'v(?:0|[1-9][0-9]{0,4})\.(?:0|[1-9][0-9]{0,4})\.(?:0|[1-9][0-9]{0,4})',a.tag),'stable release tag only')
    need(not a.out.exists(),'fresh evidence filename required')
    run(a.stage,a.tag,a.out)
