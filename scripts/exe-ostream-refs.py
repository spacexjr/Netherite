#!/usr/bin/env python3
"""Find code references to the iostream imports of the target executable.

The `MSVCP140` imports `?cout@std@@…` (data) and `??_8?$basic_ostream…7B@`
(vbtable) are resolved by the runtime. To build a compatible object this script
collects the *evidence*: which code touches those import slots and which
constant offsets it uses against the object.

It parses the PE headers and the import directory directly (the file is 323 MB,
so `objdump -p` is not usable), then scans `.text` for `FF 15 rel32` (call
`qword ptr [rip+disp]`), `48 8B 05 rel32` (mov rax, `[rip+disp]`) and
`48 8D 05 rel32` (lea rax, `[rip+disp]`) whose target lands in an import slot.

Usage: `python3 scripts/exe-ostream-refs.py > analysis/reports/exe-ostream-refs.txt`
"""

from __future__ import annotations

import pathlib
import struct
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXE = ROOT / "Minecraft26.63GDK/Minecraft.Windows.exe"

WANTED = (
    "?cout@std@@3V?$basic_ostream@DU?$char_traits@D@std@@@1@A",
    "??_8?$basic_ostream@DU?$char_traits@D@std@@@std@@7B@",
    "??0?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAA@PEAV?$basic_streambuf@DU?$char_traits@D@std@@@1@_N@Z",
    "??1?$basic_ostream@DU?$char_traits@D@std@@@std@@UEAA@XZ",
    "?_Osfx@?$basic_ostream@DU?$char_traits@D@std@@@std@@QEAAXXZ",
)


def u16(b, o):
    return struct.unpack_from("<H", b, o)[0]


def u32(b, o):
    return struct.unpack_from("<I", b, o)[0]


class Pe:
    def __init__(self, path):
        self.data = path.read_bytes()
        d = self.data
        e_lfanew = u32(d, 0x3C)
        assert d[e_lfanew : e_lfanew + 4] == b"PE\0\0", "not a PE file"
        coff = e_lfanew + 4
        sections = u16(d, coff + 2)
        opt_size = u16(d, coff + 16)
        opt = coff + 20
        assert u16(d, opt) == 0x20B, "expected PE32+"
        self.image_base = struct.unpack_from("<Q", d, opt + 24)[0]
        self.size_of_headers = u32(d, opt + 60)
        self.import_dir = (u32(d, opt + 120), u32(d, opt + 124))
        section_table = opt + opt_size
        self.sections = []
        for i in range(sections):
            s = section_table + 40 * i
            name = d[s : s + 8].rstrip(b"\0").decode("ascii", "replace")
            vsize = u32(d, s + 8)
            vaddr = u32(d, s + 12)
            raw_size = u32(d, s + 16)
            raw_ptr = u32(d, s + 20)
            self.sections.append((name, vaddr, vsize, raw_ptr, raw_size))
        self._imports = None

    def rva_to_offset(self, rva):
        for _name, vaddr, vsize, raw_ptr, raw_size in self.sections:
            if vaddr <= rva < vaddr + max(vsize, raw_size):
                return rva - vaddr + raw_ptr
        return None

    def imports(self):
        if self._imports is not None:
            return self._imports
        d = self.data
        rva, size = self.import_dir
        offset = self.rva_to_offset(rva)
        assert offset is not None, "import directory outside the sections"
        result = []
        cursor = offset
        while True:
            oft, _stamp, _chain, name_rva, first_thunk = struct.unpack_from(
                "<IIIII", d, cursor
            )
            if oft == 0 and name_rva == 0 and first_thunk == 0:
                break
            name_off = self.rva_to_offset(name_rva)
            dll = d[name_off : d.index(b"\0", name_off)].decode("ascii", "replace")
            thunk_rva = oft or first_thunk
            thunk_off = self.rva_to_offset(thunk_rva)
            slot = first_thunk
            while True:
                value = struct.unpack_from("<Q", d, thunk_off)[0]
                if value == 0:
                    break
                if value & (1 << 63):
                    result.append((dll, f"#{value & 0xFFFF}", slot))
                else:
                    name_off = self.rva_to_offset(value & 0x7FFFFFFF) + 2
                    symbol = d[name_off : d.index(b"\0", name_off)].decode(
                        "ascii", "replace"
                    )
                    result.append((dll, symbol, slot))
                thunk_off += 8
                slot += 8
            cursor += 20
        self._imports = result
        return result

    def scan_refs(self, slot_rva):
        """Yield `(section_name, rva, opcode)` for rip-relative refs to a slot."""
        patterns = (
            (b"\xff\x15", "call [slot]"),
            (b"\x48\x8b\x05", "mov rax, [slot]"),
            (b"\x48\x8d\x05", "lea rax, [slot]"),
            (b"\x48\x8b\x0d", "mov rcx, [slot]"),
            (b"\x4c\x8b\x05", "mov r8, [slot]"),
        )
        d = self.data
        for name, vaddr, vsize, raw_ptr, raw_size in self.sections:
            if name != ".text":
                continue
            body = d[raw_ptr : raw_ptr + raw_size]
            for pattern, label in patterns:
                start = 0
                while True:
                    index = body.find(pattern, start)
                    if index < 0:
                        break
                    start = index + 1
                    disp = struct.unpack_from("<i", body, index + len(pattern))[0]
                    target = vaddr + index + len(pattern) + 4 + disp
                    if target == slot_rva:
                        yield name, vaddr + index, label


def main() -> int:
    pe = Pe(EXE)
    print(f"# iostream import references — {EXE.name}")
    print()
    print(f"image base 0x{pe.image_base:x}, {len(pe.sections)} sections")
    print()
    imports = pe.imports()
    wanted = [entry for entry in imports if entry[1] in WANTED]
    for dll, symbol, slot in wanted:
        print(f"## {symbol}")
        print(f"{dll} IAT slot RVA 0x{slot:x}")
        hits = list(pe.scan_refs(slot))
        print(f"references: {len(hits)}")
        for _section, rva, label in hits[:20]:
            print(f"  rva 0x{rva:x}  {label}")
        print()

    # Context of the `std::cout` uses: the instructions right after the load
    # show which offsets the game applies to the object.
    for dll, symbol, slot in wanted:
        if not symbol.startswith("?cout@") and not symbol.startswith("??_8"):
            continue
        hits = [rva for _s, rva, _l in pe.scan_refs(slot)]
        for rva in hits[:6]:
            offset = pe.rva_to_offset(rva)
            window = pe.data[offset - 16 : offset + 48]
            print(f"## context around 0x{rva:x} ({symbol})")
            print("  " + window.hex(" "))
            print()
    return 0


if __name__ == "__main__":
    sys.exit(main())
