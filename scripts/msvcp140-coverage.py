#!/usr/bin/env python3
"""Classify the `MSVCP140.dll` imports of the target against the runtime.

Reads `analysis/imports/Minecraft.Windows.exe.imports.txt` (the measured import
manifest) and the resolver tables in `crates/win32-runtime/src/lib.rs`, then
writes `analysis/reports/msvcp140-coverage.md` with one status per import:

* **Implemented** — a real handler with matching ABI and behaviour,
* **Partial** — a real handler whose documented behaviour differs from the
  Microsoft STL (see `PARTIAL` below and `docs/limitations.md`),
* **Stub** — resolves, but the generic scaffold returns a constant placeholder,
* **Missing** — no handler; the loader installs the explicit-failure stub.

The scaffold is *not* counted as implemented: it resolves the symbol only.

Usage: `python3 scripts/msvcp140-coverage.py`
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
IMPORTS = ROOT / "analysis/imports/Minecraft.Windows.exe.imports.txt"
RUNTIME = ROOT / "crates/win32-runtime/src/lib.rs"
REPORT = ROOT / "analysis/reports/msvcp140-coverage.md"

# Handlers that exist but differ from the Microsoft STL in a documented way.
PARTIAL = {
    # C++ unwinding is not implemented: the helper reports and terminates
    # instead of throwing.
    "?_Xbad_alloc@std@@YAXXZ": "reports and terminates; no C++ unwind",
    "?_Xbad_function_call@std@@YAXXZ": "reports and terminates; no C++ unwind",
    "?_Xinvalid_argument@std@@YAXPEBD@Z": "reports and terminates; no C++ unwind",
    "?_Xlength_error@std@@YAXPEBD@Z": "reports and terminates; no C++ unwind",
    "?_Xout_of_range@std@@YAXPEBD@Z": "reports and terminates; no C++ unwind",
    "?_Xregex_error@std@@YAXW4error_type@regex_constants@1@@Z": "reports and terminates; no C++ unwind",
    "?_Xruntime_error@std@@YAXPEBD@Z": "reports and terminates; no C++ unwind",
    "?_Throw_Cpp_error@std@@YAH@Z": "reports and terminates; no C++ unwind",
    "?_Throw_Cpp_error@std@@YAXH@Z": "reports and terminates; no C++ unwind",
    # exception_ptr: slot bookkeeping is real, the throw machinery is not.
    "?__ExceptionPtrRethrow@@YAXPEBX@Z": "reports and terminates; no C++ unwind",
    "?__ExceptionPtrCopyException@@YAXPEAXPEBX1@Z": "stores object/type_info pointers, does not copy the object",
    "?__ExceptionPtrCurrentException@@YAXPEAX@Z": "always empty: nothing can be thrown yet",
    # PPL: ETW tracing and the unobserved-exception handler are absent.
    "?_LogCancelTask@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "no ETW provider",
    "?_LogScheduleTask@_TaskEventLogger@details@Concurrency@@QEAAX_N@Z": "no ETW provider",
    "?_LogTaskCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "no ETW provider",
    "?_LogTaskExecutionCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "no ETW provider",
    "?_LogWorkItemCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "no ETW provider",
    "?_LogWorkItemStarted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "no ETW provider",
    "?_ReportUnobservedException@details@Concurrency@@YAXXZ": "reports but does not terminate",
    "?_Assign@_ContextCallback@details@Concurrency@@AEAAXPEAX@Z": "single-pointer model, no STA context",
    "?_Capture@_ContextCallback@details@Concurrency@@AEAAXXZ": "single-pointer model, no STA context",
    "?_Reset@_ContextCallback@details@Concurrency@@AEAAXXZ": "single-pointer model, no STA context",
    # _Locinfo: the name is recorded, but there are no Windows locale tables,
    # so the C-locale data is reported.
    "?_Getcoll@_Locinfo@std@@QEBA?AU_Collvec@@XZ": "C-locale data only: no Windows collation tables",
    "?_Getcvt@_Locinfo@std@@QEBA?AU_Cvtvec@@XZ": "C-locale data only: code page 0, MB_CUR_MAX 1",
    # Facets whose locale data is not modelled.
    "?_Getcat@?$codecvt@_WDU_Mbstatet@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z": "placeholder facet, no code page data",
    "?_Getcat@?$time_get@DV?$istreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z": "placeholder facet, no time names",
    "?_Getcat@?$time_put@DV?$ostreambuf_iterator@DU?$char_traits@D@std@@@std@@@std@@SA_KPEAPEBVfacet@locale@2@PEBV42@@Z": "placeholder facet, no time names",
    # Facet reference counting never frees: leaking is safe, dangling is not.
    "?_Decref@facet@locale@std@@UEAAPEAV_Facet_base@3@XZ": "never frees the facet",
    "??1facet@locale@std@@MEAA@XZ": "no-op; facets are process-lifetime objects",
}


def read_imports() -> list[str]:
    lines = IMPORTS.read_text().splitlines()
    symbols: list[str] = []
    inside = False
    for line in lines:
        if line.startswith("MSVCP140.dll"):
            inside = True
            continue
        if not line.startswith("\t"):
            inside = False
            continue
        if inside:
            symbols.append(line.strip())
    return symbols


def rust_array(source: str, name: str) -> list[str]:
    start = source.index(f"const {name}: &[&str] = &[")
    end = source.index("];", start)
    block = source[start:end]
    return re.findall(r'"((?:[^"\\]|\\.)*)"', block)


def main() -> int:
    symbols = read_imports()
    source = RUNTIME.read_text()
    implemented = set(rust_array(source, "SYMBOLS"))
    scaffold = set(rust_array(source, "MSVCP140_SCAFFOLD"))

    rows: list[tuple[str, str, str]] = []
    counts = {"Implemented": 0, "Partial": 0, "Stub": 0, "Missing": 0}
    for symbol in symbols:
        if symbol in PARTIAL:
            status = "Partial"
            note = PARTIAL[symbol]
        elif symbol in implemented:
            status = "Implemented"
            note = ""
        elif symbol in scaffold:
            status = "Stub"
            note = "generic scaffold returns 1"
        else:
            status = "Missing"
            note = "explicit-failure stub"
        counts[status] += 1
        rows.append((symbol, status, note))

    total = len(symbols)
    assert sum(counts.values()) == total, "classification does not add up"

    lines = [
        "# MSVCP140 import coverage",
        "",
        "Generated by `scripts/msvcp140-coverage.py`. The source of truth is the",
        "measured import manifest plus the resolver tables in",
        "`crates/win32-runtime/src/lib.rs`; the *Partial* column is maintained",
        "by hand in that script so every known deviation is named.",
        "",
        f"Total imports: **{total}**",
        "",
        "| Status | Imports |",
        "|---|---:|",
        f"| Implemented | {counts['Implemented']} |",
        f"| Partial | {counts['Partial']} |",
        f"| Stub (generic scaffold, not an implementation) | {counts['Stub']} |",
        f"| Missing (explicit-failure stub) | {counts['Missing']} |",
        "",
        "## Per import",
        "",
        "| Symbol | Status | Note |",
        "|---|---|---|",
    ]
    for symbol, status, note in rows:
        escaped = symbol.replace("|", "\\|")
        lines.append(f"| `{escaped}` | {status} | {note} |")
    lines.append("")
    REPORT.parent.mkdir(parents=True, exist_ok=True)
    REPORT.write_text("\n".join(lines))

    print(f"total {total}: " + ", ".join(f"{k} {v}" for k, v in counts.items()))
    print(f"wrote {REPORT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
