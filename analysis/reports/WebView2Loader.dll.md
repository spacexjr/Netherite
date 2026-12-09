# WebView2Loader.dll

## Identity

- path: `./Minecraft26.63GDK/WebView2Loader.dll`
- size: 165488 bytes
- sha256: `1970ae5e398666304483203dae64f8bc3327811114ae38bb3484ecbce1386b41`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x4760
- alignment: section 0x1000, file 0x200
- timestamp: 1743273139
- TLS: true
- x64 exception-directory functions: 446
- relocation blocks (approx): 170

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x15ccd | 0x400 | 0x15e00 | XR |
| .rdata | 0x17000 | 0xb57c | 0x16200 | 0xb600 | R |
| .data | 0x23000 | 0x1e44 | 0x21800 | 0xc00 | RW |
| .pdata | 0x25000 | 0x14e8 | 0x22400 | 0x1600 | R |
| .gxfg | 0x27000 | 0x1080 | 0x23a00 | 0x1200 | R |
| .tls | 0x29000 | 0x9 | 0x24c00 | 0x200 | RW |
| _RDATA | 0x2a000 | 0x1f4 | 0x24e00 | 0x200 | R |
| .rsrc | 0x2b000 | 0x588 | 0x25000 | 0x600 | R |
| .reloc | 0x2c000 | 0x6a4 | 0x25600 | 0x800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 85 | no |
| ADVAPI32.dll | 8 | yes |
| ole32.dll | 2 | yes |

## Exports

- CompareBrowserVersions @1 rva 0x2850
- CreateCoreWebView2Environment @2 rva 0x29c0
- CreateCoreWebView2EnvironmentWithOptions @3 rva 0x21e0
- GetAvailableCoreWebView2BrowserVersionString @4 rva 0x26f0
- GetAvailableCoreWebView2BrowserVersionStringWithOptions @5 rva 0x2700

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
