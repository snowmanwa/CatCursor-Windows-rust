# Embedded CatCursor animal assets

This is the exact consolidated asset pack embedded by upstream CatCursor-Windows
v1.9.0. It contains all 15 skins, 493 clips, 18,258 pose frames, 1,685 tail
curves, 45 CCIR programs, and 7 capabilities. No additional animal geometry,
frame table, or golden frame file is embedded by this resource.

- Upstream: https://github.com/libook/CatCursor-Windows/tree/1fa709d38b43c91bc812a41a4413201d40fef061
- Spec: https://github.com/libook/CatCursor-Windows/tree/spec-v1.0 (583fa37d7279e24d60183fed1085a0430729fefe)
- Source: `spec/generated/embedded/animals.ccpack.deflate`
- Wrapper: 413437 bytes, SHA-256 `c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f`
- Raw CCPACK: 568496 bytes, SHA-256 `ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f`
- Wrapper format: 4-byte little-endian raw length, then raw RFC1951 DEFLATE
  (generated upstream by `node spec/tools/make-embedded-packs.cjs`).

License and attribution: see `LICENSE-UPSTREAM`, `NOTICE-UPSTREAM.md`,
and the application's complete upstream acknowledgements. The distribution
should include the root license/notice documentation; the CCPACK is embedded
in the executable, not separately distributed in the release ZIP.

To verify or update the resource against a pinned upstream checkout:

    python3 tools/verify-embedded-pack.py --upstream /path/to/CatCursor-Windows
    cargo run --release --example v09_embedded_pack_probe

On intentional pack upgrades, update both source pins and exact hashes and
re-run the official conformance/production renderer, cache, and size gates.
Never replace the embedded pack by an external file at runtime.
