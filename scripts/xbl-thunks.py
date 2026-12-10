#!/usr/bin/env python3
"""Deterministic export of the Xbl* thunk table from the target EXE.

For each direct call to the QueryApiImpl dispatcher (`0x14e9365ac`) the
script records:

  * the containing `.pdata` function (the thunk),
  * both GUID pointers passed in RCX/RDX,
  * the interface method offset loaded right before the Control Flow Guard
    dispatch thunk (`0x14eea64d0`) performs the indirect call.

Why not Ghidra: the indirect call is emitted as a direct call to
`__guard_dispatch_icall`, so a xref-based scan does not see the vtable slot.

Usage:
  python3 scripts/xbl-thunks.py <exe> > analysis/reports/exe-xbl-thunks.tsv
"""

import bisect
import struct
import sys

IMAGE_BASE_DEFAULT = 0x140000000
DISPATCHER = 0x14E9365AC
GUARD_DISPATCH = 0x14EEA64D0

# mov rax, [rax + disp8/disp32] encodings we care about (REX.W 8B /r).
# We accept any base register: modrm.reg is the destination, mod is 01 or 10.
REX_W = (0x48, 0x4C, 0x49, 0x4D)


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


def load_pdata(blob, sections_):
    for name, va, vsize, roff, rsize in sections_:
        if name != ".pdata":
            continue
        data = blob[roff : roff + min(vsize, rsize)]
        ranges = []
        for i in range(0, len(data) - 11, 12):
            begin, end, _ = struct.unpack_from("<III", data, i)
            if begin and end > begin:
                ranges.append((begin, end))
        ranges.sort()
        return ranges, [r[0] for r in ranges]
    return [], []


def containing(ranges, starts, va):
    rva = va - IMAGE_BASE_DEFAULT
    i = bisect.bisect_right(starts, rva) - 1
    if i < 0:
        return None
    begin, end = ranges[i]
    return begin if begin <= rva < end else None


def guid_at(blob, sections_, va):
    rva = va - IMAGE_BASE_DEFAULT
    for name, sva, vsize, roff, rsize in sections_:
        if sva <= rva < sva + max(vsize, rsize):
            off = roff + (rva - sva)
            b = blob[off : off + 16]
            if len(b) < 16:
                return ""
            d1, d2, d3 = struct.unpack_from("<IHH", b, 0)
            return "%08X-%04X-%04X-%s-%s" % (d1, d2, d3, b[8:10].hex(), b[10:16].hex())
    return ""


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    blob = open(sys.argv[1], "rb").read()
    base, secs = sections(blob)
    text = next(s for s in secs if s[0] == ".text")
    _, tva, tvsize, troff, trsize = text
    text = blob[troff : troff + min(tvsize, trsize)]
    ranges, starts = load_pdata(blob, secs)

    def va_at(off):
        return base + tva + off

    def read_i32(off):
        return struct.unpack_from("<i", text, off)[0]

    def lea_target(off, reg):
        """Return the VA of `lea reg, [rip+disp32]` ending at `off`, or None."""
        # REX.W 8D modrm disp32, modrm.rm == 101 (rip-relative)
        if off < 7 or text[off - 7] not in REX_W or text[off - 6] != 0x8D:
            return None
        modrm = text[off - 5]
        if (modrm & 0xC7) != 0x05:
            return None
        dst = ((modrm >> 3) & 7) | ((text[off - 7] & 1) << 3)
        if dst != reg:
            return None
        disp = struct.unpack_from("<i", text, off - 4)[0]
        return va_at(off - 7) + 7 + disp

    rows = []
    for i in range(len(text) - 5):
        if text[i] != 0xE8:
            continue
        if va_at(i) + 5 + read_i32(i + 1) != DISPATCHER:
            continue
        call_site = va_at(i)
        fn = containing(ranges, starts, call_site)
        # `fn` is an RVA; the slice origin is the .text RVA.
        fn_start = fn - tva if fn is not None else 0

        # Backwards, inside the same function only: lea rcx (reg 1) and
        # lea rdx (reg 2). `mov rdx, rcx` means the same GUID is passed twice.
        iid1 = iid2 = None
        rdx_copies_rcx = False
        for off in range(fn_start, i + 1):
            found1 = lea_target(off, 1)
            if found1 is not None:
                iid1 = found1
                rdx_copies_rcx = False
            found2 = lea_target(off, 2)
            if found2 is not None:
                iid2 = found2
            if (
                off >= 3
                and text[off - 3] == 0x48
                and text[off - 2 : off] == b"\x8b\xd1"
            ):
                rdx_copies_rcx = True
        if iid2 is None and rdx_copies_rcx:
            iid2 = iid1

        # Forwards: last `mov r64, [r64+disp]` before the guard dispatch call.
        slot = None
        end = min(len(text), i + 220)
        j = i + 5
        while j < end:
            b = text[j]
            if b == 0xE8:
                if va_at(j) + 5 + read_i32(j + 1) == GUARD_DISPATCH:
                    break
                j += 5
                continue
            if b in REX_W and text[j + 1] == 0x8B:
                modrm = text[j + 2]
                mod = modrm >> 6
                rm = modrm & 7
                if mod in (1, 2) and rm != 4:
                    disp_len = 1 if mod == 1 else 4
                    disp = (
                        struct.unpack_from("<b", text, j + 3)[0]
                        if disp_len == 1
                        else struct.unpack_from("<i", text, j + 3)[0]
                    )
                    # ignore the Release() slot reached after the method call
                    slot = disp & 0xFFFFFFFF
                    j += 3 + disp_len
                    continue
            j += 1

        fn = containing(ranges, starts, call_site)
        rows.append(
            (
                "0x%x" % (fn + base) if fn is not None else "?",
                "0x%x" % call_site,
                "0x%x" % iid1 if iid1 else "",
                guid_at(blob, secs, iid1) if iid1 else "",
                "0x%x" % iid2 if iid2 else "",
                guid_at(blob, secs, iid2) if iid2 else "",
                "0x%x" % slot if slot is not None else "",
            )
        )

    print("thunk_func\tcall_site\tiid_rcx\tiid_rcx_guid\tiid_rdx\tiid_rdx_guid\tmethod_slot")
    for r in rows:
        print("\t".join(r))
    print("# %d dispatcher call site(s)" % len(rows), file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
