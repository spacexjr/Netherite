#!/usr/bin/env python3
"""Deterministic RIP-relative reference finder for the Netherite target.

Scans the executable `.text` bytes for x86-64 instructions that load an
absolute address through RIP-relative addressing (lea/mov with mod=00,
rm=101) and reports which PE target VA(s) they point at. This is an
independent cross-check for Ghidra xrefs; it does not replace disassembly
(it only recognises the common `REX.W 8B/8D modrm disp32` encoding).

Usage:
  python3 scripts/find-rip-refs.py <exe> <target_va_hex> [<target_va_hex> ...]
"""

import struct
import sys


def parse_sections(blob: bytes) -> list[tuple[str, int, int, int, int]]:
    pe = struct.unpack_from("<I", blob, 0x3C)[0]
    nsec = struct.unpack_from("<H", blob, pe + 6)[0]
    opt = struct.unpack_from("<H", blob, pe + 20)[0]
    base = struct.unpack_from("<Q", blob, pe + 24 + 24)[0]
    sec = pe + 24 + opt
    out = []
    for i in range(nsec):
        o = sec + i * 40
        name = blob[o : o + 8].rstrip(b"\0").decode(errors="replace")
        vsize, va, rsize, roff = struct.unpack_from("<IIII", blob, o + 8)
        out.append((name, va, vsize, roff, rsize))
    return base, out


def main() -> int:
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    path = sys.argv[1]
    targets = {int(t, 16) for t in sys.argv[2:]}
    blob = open(path, "rb").read()
    image_base, sections = parse_sections(blob)
    text = next(s for s in sections if s[0] == ".text")
    name, va, vsize, roff, rsize = text
    data = blob[roff : roff + min(vsize, rsize)]

    hits = []
    for i in range(len(data) - 7):
        if data[i] not in (0x48, 0x4C, 0x49, 0x4D):
            continue
        if data[i + 1] not in (0x8B, 0x8D):
            continue
        if (data[i + 2] & 0xC7) != 0x05:
            continue
        disp = struct.unpack_from("<i", data, i + 3)[0]
        insn_va = image_base + va + i
        target = insn_va + 7 + disp
        if target in targets:
            hits.append((insn_va, target, data[i : i + 7].hex()))

    for insn_va, target, enc in hits:
        print(f"{hex(insn_va)} -> {hex(target)}  [{enc}]")
    print(f"{len(hits)} reference(s) found")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
