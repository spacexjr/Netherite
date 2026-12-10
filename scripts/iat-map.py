#!/usr/bin/env python3
"""Resolve PE IAT thunks (`jmp qword ptr [rip+disp32]`) to import names.

Uses only the import directory of the PE (no external tooling). Used to give
readable names to the `func_0x...` placeholders that Ghidra emits for thunks
whose IAT slot it did not name.

Usage:
  python3 scripts/iat-map.py <exe> <thunk_va_hex> [<thunk_va_hex> ...]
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


def cstr(blob, off):
    end = blob.index(b"\0", off)
    return blob[off:end].decode(errors="replace")


def imports(blob, secs, pe, opt_off):
    base, _ = sections(blob)
    imp_rva, imp_size = struct.unpack_from("<II", blob, opt_off + 0x78)
    # section containing rva -> file offset
    def rva2off(rva):
        for name, va, vsize, roff, rsize in secs:
            if va <= rva < va + max(vsize, rsize):
                return roff + (rva - va)
        return None

    names = {}
    o = rva2off(imp_rva)
    if o is None:
        return names
    i = 0
    while True:
        desc = o + i * 20
        ilt, ts, fc, name_rva, iat = struct.unpack_from("<IIIII", blob, desc)
        if ilt == 0 and name_rva == 0 and iat == 0:
            break
        dll = cstr(blob, rva2off(name_rva))
        thunk_rva = ilt or iat
        toff = rva2off(thunk_rva)
        j = 0
        while toff is not None:
            val = struct.unpack_from("<Q", blob, toff + j * 8)[0]
            if val == 0:
                break
            slot = base + iat + j * 8
            if val & (1 << 63):
                names[slot] = f"{dll}!#{val & 0xFFFF}"
            else:
                hint = struct.unpack_from("<H", blob, rva2off(val))[0]
                names[slot] = f"{dll}!{cstr(blob, rva2off(val) + 2)}"
            j += 1
        i += 1
    return names


def main():
    if len(sys.argv) < 3:
        print(__doc__)
        return 2
    blob = open(sys.argv[1], "rb").read()
    pe = struct.unpack_from("<I", blob, 0x3C)[0]
    opt = struct.unpack_from("<H", blob, pe + 20)[0]
    base, secs = sections(blob)
    names = imports(blob, secs, pe, pe + 24)
    print(f"# {len(names)} IAT slots named")

    def rva2off(rva):
        for name, va, vsize, roff, rsize in secs:
            if va <= rva < va + max(vsize, rsize):
                return roff + (rva - va)
        return None

    for arg in sys.argv[2:]:
        va = int(arg, 16)
        rva = va - base
        off = rva2off(rva)
        enc = blob[off : off + 6]
        # FF 25 disp32  => jmp qword ptr [rip+disp32]
        if enc[0] == 0xFF and enc[1] == 0x25:
            disp = struct.unpack_from("<i", enc, 2)[0]
            slot = va + 6 + disp
            print(f"{hex(va)} -> [{'0x%x' % slot}] {names.get(slot, '<not an import>')}")
        else:
            print(f"{hex(va)} -> {enc.hex()} (not a simple jmp thunk)")


if __name__ == "__main__":
    raise SystemExit(main())
