#!/usr/bin/env python3
"""Publish the exact native v0.9.2 candidate; no compilation or executable mutation."""
import hashlib,json,io,zipfile,pathlib,os,csv
P=pathlib.Path; sha=lambda b:hashlib.sha256(b).hexdigest()
SOURCE='6685953b232182e64f08084ba1655dfb3db20455'
EXE='1d0daec8966610470f3fb841d1eac062770463072306857712589482301b3076'
CANDZIP='06f00f0afa4dc5c3cbb8795215e33469f70bbd48c1e52ffc8c8700120920fe73'
pins={'v092-desktop-app.zip':'7e71bd61fd703394cc099076a196fa21511f612531abdd9c06bce853965a2815','v092-render-smoke.zip':'ff0471ede63893c14ce4a4318ee1edd7a2c5c9eece13d05fa3ea54146965c724','v092-source-logic.zip':'e93d7fed61e64e8c0f629853826f44a22dd355a3de3828debece90c4ca05c66c','v092-official-network.zip':'6377039d0d70f0ea60c404bf1fc43605fb885287f5077d9bcb350095685bad09','v092-samepack-cache-proof.zip':'2565988a36b0fff9e9a14c23d94ad7c729b5ba76be32274c41ec1a29a355c059'}
for n,h in pins.items():assert sha(P('verified',n).read_bytes())==h,n
out=P('release-assets');out.mkdir(exist_ok=True)
candidate='CatCursor-Rust-v0.9.2-candidate-Windows-x64';name='CatCursor-Rust-v0.9.2-Windows-x64'
with zipfile.ZipFile('verified/v092-desktop-app.zip') as z:
 assert z.testzip() is None
 manifest=json.loads(z.read('v09-app/candidate/build-manifest.json'))
 exe=z.read('v09-app/candidate/'+candidate+'.exe');oldzip=z.read('v09-app/candidate/'+candidate+'.zip')
 log=z.read('v09-app/cargo-test.log').decode('utf-8-sig',errors='replace')
 for s in ['166 passed; 0 failed; 6 ignored','Original application restored. Original application restarted.','test update_install::tests::strict_plan_and_nonce ... ok','test update_install::tests::verified_replace_and_restore ... ok','test update_ui::tests::native_progress_cancel_and_completion ... ok','test update_ui::tests::native_update_dialog_download_and_later_buttons ... ok']:assert s in log,s
 scroll=z.read('v09-app/ui-proof/scroll/summary.txt').decode().strip();assert 'checkpoints=168' in scroll and 'live_diff_cases=0' in scroll and 'bad_click_cases=0' in scroll
 isolation=json.loads(z.read('v092-benchmark-isolation/update-isolation.json'));assert isolation['profile_untouched'] and isolation['exe_sha256']==EXE
assert manifest['source_commit']==SOURCE and manifest['version']=='0.9.2' and manifest['hard_gate_ok'] and manifest['candidate_only'] and not manifest['published']
assert manifest['exe']['sha256']==sha(exe)==EXE and manifest['exe']['bytes']==len(exe)==5297152 and exe[:2]==b'MZ'
assert manifest['zip']['sha256']==sha(oldzip)==CANDZIP and manifest['zip']['bytes']==len(oldzip)==3573366
assert manifest['embedded_pack']['sha256']=='c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f'
(out/(name+'.exe')).write_bytes(exe)
with zipfile.ZipFile(io.BytesIO(oldzip)) as z:
 assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
 members={n:z.read(n) for n in z.namelist()}
members['README.txt']=P('docs/RELEASE-v0.9.2.md').read_bytes()
with zipfile.ZipFile(out/(name+'.zip'),'w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
 for f,b in members.items():
  info=zipfile.ZipInfo(f,(2026,12,31,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o100644<<16
  z.writestr(info,b,compress_type=zipfile.ZIP_DEFLATED,compresslevel=9)
with zipfile.ZipFile(out/(name+'.zip')) as z:assert z.testzip() is None and z.read('CatCursorRust.exe')==exe
assert (out/(name+'.zip')).stat().st_size<=3800000
with zipfile.ZipFile('verified/v092-render-smoke.zip') as z:
 t=json.loads(z.read('transition-summary.json'));table=z.read('same-pack-transitions540-v092.csv')
 assert t['ok'] and t['samples']==t['exact']==540 and t['native_crop_and_commands'] and not t['first_failures']
 assert sha(table)==t['comparison_table_sha256']=='92407c87a7c7e03329336d425f4858c57bfc92c61c6fedaeeac91f721682ccae'
 (out/'v092-exact-transitions540.csv').write_bytes(table)
with zipfile.ZipFile('verified/v092-source-logic.zip') as z:
 provenance=json.loads(z.read('candidate-source.json'))
 assert provenance['source_commit']==SOURCE and provenance['unchanged_non_updater_engine_sources'] and provenance['unchanged_locked_dependencies']
 assert '121 passed; 0 failed; 1 ignored' in z.read('logic-tests.log').decode('utf-8-sig',errors='replace')
 assert '49 passed; 0 failed; 1 ignored' in z.read('adapter-tests.log').decode('utf-8-sig',errors='replace')
with zipfile.ZipFile('verified/v092-official-network.zip') as z:
 network=json.loads(z.read('summary.json'));assert network['status']=='pass' and network['exact_digest_marker'] and not network['installed']
 assert 'NATIVE_UPDATE_EXACT: 5056000 bytes sha256:a5dca79cd850b55c89fd7ba395c99c2ae52d91cebf5b15331f757de572ec5719' in z.read('native-official.log').decode('utf-8-sig',errors='replace')
with zipfile.ZipFile('verified/v092-samepack-cache-proof.zip') as z:
 cache={}
 for d in ['baseline-to-candidate','candidate-to-baseline']:
  cache[d]=json.loads(z.read(d+'/benchmark-warm-prepare/warm-cache-unchanged.json'));assert cache[d]['unchanged'] and cache[d]['expectedSha256']==cache[d]['sha256'] and cache[d]['expectedTicks']==cache[d]['actualTicks']
summary={'ci_run':52921891660,'source_commit':SOURCE,'windows_native_tests':{'passed':166,'failed':0,'ignored':6},'linux_logic_tests':{'passed':121},'adapter_tests':{'passed':49},'network':network,'transition_exact':t,'cache_bidirectional':cache,'scroll_summary':scroll,'benchmark_update_profile_unchanged':isolation['profile_untouched'],'source_provenance':provenance,'isolated_native_replace_restart_rollback':True,'public_end_to_end_future_upgrade_tested':False,'physical_win11_tested':False}
(out/'v092-qa-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
info={'version':'0.9.2','source_commit':SOURCE,'release_commit':os.environ['GITHUB_SHA'],'native_ci_run':52921891660,'native_artifact_id':18311258968,'native_artifact_sha256':pins['v092-desktop-app.zip'],'release_asset_digest_required':True,'physical_win11_tested':False,'automatic_update_notification':True,'prerelease':False,'verified_build':manifest}
info['exe']={'name':name+'.exe','sha256':sha(exe),'bytes':len(exe)}
info['zip']={'name':name+'.zip','sha256':sha((out/(name+'.zip')).read_bytes()),'bytes':(out/(name+'.zip')).stat().st_size,'same_exact_executable':True}
(out/'build-manifest.json').write_text(json.dumps(info,indent=2)+'\n')
files=sorted(f for f in out.iterdir() if f.is_file() and f.name!='SHA256SUMS.txt')
(out/'SHA256SUMS.txt').write_text(''.join(f'{sha(f.read_bytes())}  {f.name}\n' for f in files),encoding='ascii')
print((out/'SHA256SUMS.txt').read_text())
