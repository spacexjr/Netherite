#!/usr/bin/env python3
"""Deterministic direct-call finder for the Netherite target.

Scans `.text` for `E8 rel32` (call rel32) and reports the call sites whose
target is one of the requested VAs. Independent of Ghidra's function recovery,
so it also finds calls inside bytes Ghidra never disassembled.

Usage:
  python3 scripts/find-callers.py <exe> <target_va_hex> [<target_va_hex> ...]
"""

import struct
import sys


def sections(blob):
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


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    blob = open(sys.argv[1], "rb").read()
    base, secs = sections(blob)
    targets = {int(t, 16) for t in sys.argv[2:]}
    name, va, vsize, roff, rsize = next(s for s in secs if s[0] == ".text")
    data = blob[roff : roff + min(vsize, rsize)]

    for i in range(len(data) - 5):
        if data[i] != 0xE8:
            continue
        rel = struct.unpack_from("<i", data, i + 1)[0]
        insn_va = base + va + i
        target = insn_va + 5 + rel
        if target in targets:
            print(f"{hex(insn_va)} -> {hex(target)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
