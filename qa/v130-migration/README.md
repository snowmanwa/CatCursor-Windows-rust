# ChasePaw v1.3 repository-rename acceptance (draft, not an instruction to rename)

Original repository identity: GitHub ID **1516715242**, owner **snowmanwa**. Old slug `snowmanwa/CatCursor-Windows-rust`; target slug `snowmanwa/ChasePaw`. Preserve the existing repository, history, issues, stars, releases and all legacy asset names. Do not create a replacement repository or reuse the old name.

## Verified starting point (read-only)
- Authenticated GitHub connector resolved both the old full name and ID 1516715242 to the same public repository, owner snowmanwa, current admin permission, default main. The new full name returned 404 to that connected account. A 404 is not a name reservation.
- The existing v1.2.0 updater only accepts a direct old-slug latest-to-tag redirect and exact old-slug asset URL; its API path rejects metadata redirects. A rename cannot be assumed compatible with already-installed binaries. GitHub documents redirect behavior and the risk of reusing an old name: https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository
- The bridge candidate must be published under the **old** slug before any real rename. The old v1.2 updater has a daily check; users who miss the bridge (offline/disabled checks) may require a manual update after rename. Do not promise everyone migrates automatically.

## Targeted test matrix
| Stage | Verification | Evidence / boundary |
|---|---|---|
| Before rename | actual `/repositories/1516715242`, old repo, canonical latest/tag/API, manifest+checksums, x64 and ARM64 legacy alias CDN repository ID/SHA | actual current network, no rename and no app install; read-only route ledger |
| Before rename | production WinHTTP updater normal path, explicit 403/429 forced-classification fallback, actual official existing v1.2.0 metadata and binary SHA/PE | native focused tests, simulated installed version (not a downgrade install); real Windows hosted network only |
| Candidate bridge | exact original v1.2 decoder accepts actual 1.3 candidate alias, manifest, SHA, synthetic old canonical API envelope; rejects new slug latest/tag/API asset paths | actual candidate bytes, parser fixture only; not public bridge download until release exists |
| Simulated after rename | old→new latest exact two hops vs new direct latest; old canonical before/new canonical after; old/new API redirects including permitted exact numeric ID; same tag and filename, CDN repo ID; canonical metadata and 403/429 fallback | deterministic source-level fixtures, no renamed repository claimed |
| Malicious input | wrong repo ID, reused old name, unrelated new name, unauthorised host, path/port/credential/query/tag/file substitution, redirect cycle/excess hops, non-stable/prerelease/downgrade, wrong architecture/SHA/size, malformed ordinary 200 | fail closed, no installer/cleanup side effect; unchanged transactional updater tests from v1.2 retained as historical where untouched |
| Packaging | x64 and ARM64 exact native outputs, no dynamic runtime, original embedded animal pack unchanged; EXE/ZIP/Setup + old two byte-identical aliases, manifest and checksums | same candidate bytes and installed native startup smoke, not performance benchmark |
| Real rename (not yet authorised) | ID mapping, old/new route ledger, actual published bridge latest/API/asset bytes with old URLs and new direct URLs, native current new updater | rerun read-only ledger after actual operation; explicitly not replace with a simulation |

## Safe publishing and rename sequence (requires separate root/user authority)
1. Freeze exact source/artifact and receive release authorisation. Keep repository name and main/release unchanged while candidate tests run. Preserve original update installation/rollback transaction and legacy data format.
2. Run read-only preflight for current official v1.2.0. Publish the exact verified 1.3 bridge **in the old repository**: draft with original files, roundtrip 12 assets, public-but-not-latest, actual old v1.2 frozen parser verifies real API and actual public downloads, then mark latest under the old slug. Root handles release authorisation and publication. No recompile. Record public tag/source, complete manifest/SHA, and migration limitations.
3. Let users upgrade while old slug exists. A minimum one daily check interval is useful, not a guarantee; leave notice/manual installer link. Decide rename timing with the owner; do not assume offline clients upgrade. Run pre-rename ledger now against actual public v1.3.0.
4. Re-check target name, admin rights and stable numeric ID using current evidence. Only after explicit permission, in original repo Settings -> Repository name -> Rename, change **only the name** to ChasePaw. GitHub REST update repository is another admin-capable surface; **no mutation command in this QA script**. No repository creation/reuse/transfer.
5. Read-only post ledger: old and new slug and original numerical ID canonical same repository, old and new latest/tag routes, same public release tag, metadata plus manifests/checksums and actual x64/ARM64 old alias bytes. Report each actual 200/redirect with sanitized URL, no signed CDN query or credentials. If native process network check is requested, run current source against actual post-rename published bridge with simulated older installed version and no actual replacement. A failed old installed v1.2 notification after rename is expected compatibility boundary, not reason to relax security.
6. Check repository homepage, README/download links, workflow guards/actions/artifacts, old links and remote clone migration. Do not reuse old name. Update local git remote only when user asks; no user computer access for this test. Project page and published Action redirects have separate GitHub exceptions. If critical verification fails, stop; any actual rename-back or release state modification requires owner confirmation.

## Read-only route commands
```
python qa/v130-migration/verify-routes.py --stage pre --tag v1.2.0 --out before-current.json
# Only when bridge is actually public on old slug:
python qa/v130-migration/verify-routes.py --stage pre --tag v1.3.0 --out before-bridge.json
# Only after actual approved rename:
python qa/v130-migration/verify-routes.py --stage post --tag v1.3.0 --out after-rename.json
```
Use an authenticated GitHub API token scoped to this repo for metadata only (never forwarded to web/CDN). Public CDN verification is unauthenticated. Unavailable network/rate limits are recorded, not turned into pass; native production fallback tests are separate. Evidence should remain source-pinned and old v1.3 UI/performance evidence attributed to its exact build. No new full animal baking or UI performance sweep is requested.
