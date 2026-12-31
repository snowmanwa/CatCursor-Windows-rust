"""Verify the exact one-file upstream animal pack resource (stdlib only).

Usage: python3 tools/verify-embedded-pack.py [--upstream path/to/upstream]
Validates committed bytes, wrapper format, raw lock hash and optional byte-for-
byte parity with the pinned upstream checkout. Never fetches or edits files.
"""
import argparse
import hashlib
import pathlib
import struct
import subprocess
import zlib

UPSTREAM = "1fa709d38b43c91bc812a41a4413201d40fef061"
WRAPPER_BYTES = 413437
WRAPPER_SHA = "c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f"
RAW_BYTES = 568496
RAW_SHA = "ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f"

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--upstream", type=pathlib.Path)
    args = parser.parse_args()
    root = pathlib.Path(__file__).resolve().parents[1]
    wrapper = (root / "assets/animal-pack/animals.ccpack.deflate").read_bytes()
    assert len(wrapper) == WRAPPER_BYTES
    assert hashlib.sha256(wrapper).hexdigest() == WRAPPER_SHA
    assert struct.unpack_from("<I", wrapper)[0] == RAW_BYTES
    d = zlib.decompressobj(-15)
    raw = d.decompress(wrapper[4:], RAW_BYTES + 1)
    assert d.eof and not d.unconsumed_tail and not d.unused_data
    assert len(raw) == RAW_BYTES and hashlib.sha256(raw).hexdigest() == RAW_SHA
    assert raw[:8] == b"CCPACK\x00\x00"
    assert hashlib.sha256(raw[:32]+raw[64:]).digest() == raw[32:64]
    if args.upstream:
        upstream = args.upstream.resolve()
        commit = subprocess.check_output(["git", "-C", str(upstream), "rev-parse", "HEAD"], text=True).strip()
        assert commit == UPSTREAM, f"unexpected upstream commit {commit}"
        assert wrapper == (upstream / "spec/generated/embedded/animals.ccpack.deflate").read_bytes()
        assert raw == (upstream / "spec/generated/animals.ccpack").read_bytes()
    print(f"Embedded wrapper {WRAPPER_BYTES} bytes SHA256 {WRAPPER_SHA}")
    print(f"Decoded CCPACK {RAW_BYTES} bytes SHA256 {RAW_SHA}")
    print(f"PASS exact upstream pin {UPSTREAM} (upstream byte comparison: {bool(args.upstream)})")

if __name__ == "__main__":
    main()
