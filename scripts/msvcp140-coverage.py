#!/usr/bin/env python3
"""Classify the `MSVCP140.dll` imports of the target against the runtime.

Reads `analysis/imports/Minecraft.Windows.exe.imports.txt` (the measured import
manifest) and the resolver tables in `crates/win32-runtime/src/lib.rs`, then
writes `analysis/reports/msvcp140-coverage.md` with one status per import:

* **Implemented** — a handler with matching ABI and behaviour. Every symbol in
  the resolver's `SYMBOLS` table must land here or in `PARTIAL`.
* **Partial** — a real handler whose documented behaviour differs from the
  Microsoft STL (see `PARTIAL` below and `docs/limitations.md`).
* **Explicitly unsupported** — no handler; the loader installs the
  explicit-failure stub, which prints the symbol name and aborts. Each symbol
  here must be named in `UNSUPPORTED` with the reason.

The script fails when an import is in none of the three groups: that would mean
an import silently kept the old placeholder behaviour.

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
    "?_Throw_Cpp_error@std@@YAXH@Z": "reports and terminates; no C++ unwind",
    # exception_ptr: slot bookkeeping is real, the throw machinery is not.
    "?__ExceptionPtrRethrow@@YAXPEBX@Z": "reports and terminates; no C++ unwind",
    "?__ExceptionPtrCopyException@@YAXPEAXPEBX1@Z": "stores object/type_info pointers, does not copy the object",
    "?__ExceptionPtrCurrentException@@YAXPEAX@Z": "always empty: nothing can be thrown yet",
    # PPL logging: events are recorded in the in-process trace ring buffer
    # (`TaskTraceEvent`), not sent to an ETW provider (unavailable on Linux).
    "?_LogCancelTask@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "recorded in in-process trace ring buffer; no ETW provider",
    "?_LogScheduleTask@_TaskEventLogger@details@Concurrency@@QEAAX_N@Z": "recorded in in-process trace ring buffer; no ETW provider",
    "?_LogTaskCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "recorded in in-process trace ring buffer; no ETW provider",
    "?_LogTaskExecutionCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "recorded in in-process trace ring buffer; no ETW provider",
    "?_LogWorkItemCompleted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "recorded in in-process trace ring buffer; no ETW provider",
    "?_LogWorkItemStarted@_TaskEventLogger@details@Concurrency@@QEAAXXZ": "recorded in in-process trace ring buffer; no ETW provider",
    "?_CallInContext@_ContextCallback@details@Concurrency@@QEBAXV?$function@$$A6AXXZ@std@@_N@Z": "invokes MSVC std::function::_Do_call in MTA; captured COM-context marshaling is unsupported",
    # C locale preserves the MSVC byte-range path; named locales use ICU/CLDR.
    "_Strcoll": "C-locale byte comparison; named locales use ICU/CLDR, not Windows-NLS-identical",
    "_Strxfrm": "C-locale identity transform; named locales use ICU/CLDR sort keys, not Windows-NLS-identical",
    # _Locinfo collation data feeds the ICU/CLDR backend; Windows NLS parity remains partial.
    "?_Getcoll@_Locinfo@std@@QEBA?AU_Collvec@@XZ": "returns code page/name consumed by ICU/CLDR collation backend (not Windows NLS-identical)",
    # `std::cout` writes through the C stdout FILE* and flushes at exit, but
    # its streambuf is the reconstructed one, not Microsoft's filebuf.
    "?cout@std@@3V?$basic_ostream@DU?$char_traits@D@std@@@1@A": "reconstructed streambuf writing through C stdout, not MSVC's filebuf",
}

# Symbols that intentionally have no handler: the loader's explicit-failure
# stub names the symbol and aborts. Empty today: every import has a handler.
UNSUPPORTED: dict[str, str] = {}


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

    rows: list[tuple[str, str, str]] = []
    counts = {"Implemented": 0, "Partial": 0, "Explicitly unsupported": 0}
    problems: list[str] = []
    for symbol in symbols:
        if symbol in PARTIAL:
            status = "Partial"
            note = PARTIAL[symbol]
        elif symbol in implemented:
            status = "Implemented"
            note = ""
        elif symbol in UNSUPPORTED:
            status = "Explicitly unsupported"
            note = UNSUPPORTED[symbol]
        else:
            status = "Explicitly unsupported"
            note = "explicit-failure stub"
            problems.append(symbol)
        counts[status] += 1
        rows.append((symbol, status, note))

    total = len(symbols)
    assert sum(counts.values()) == total, "classification does not add up"
    assert not [s for s in PARTIAL if s not in symbols], "PARTIAL names an unknown import"
    assert not [s for s in UNSUPPORTED if s not in symbols], "UNSUPPORTED names an unknown import"
    lines = [
        "# MSVCP140 import coverage",
        "",
        "Generated by `scripts/msvcp140-coverage.py`. The source of truth is the",
        "measured import manifest plus the resolver's `SYMBOLS` table in",
        "`crates/win32-runtime/src/lib.rs`; the *Partial* column is maintained by",
        "hand in that script so every known deviation is named.",
        "",
        f"Total imports: **{total}**",
        "",
        "| Status | Imports |",
        "|---|---:|",
        f"| Implemented | {counts['Implemented']} |",
        f"| Partial | {counts['Partial']} |",
        f"| Explicitly unsupported | {counts['Explicitly unsupported']} |",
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
    if problems:
        print("unclassified imports:", len(problems), file=sys.stderr)
        for symbol in problems:
            print(f"  {symbol}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
