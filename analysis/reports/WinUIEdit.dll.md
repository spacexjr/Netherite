# WinUIEdit.dll

## Identity

- path: `./Minecraft26.63GDK/WinUIEdit.dll`
- size: 3420192 bytes
- sha256: `9240ff3f5a39c82f9af1c3012eb565dff3a9a0dd78915d410c64bcb4c9c10ba7`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x1d8b90
- alignment: section 0x1000, file 0x200
- timestamp: 4072409444
- TLS: true
- x64 exception-directory functions: 6965
- relocation blocks (approx): 2628

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x2ab3fd | 0x400 | 0x2ab400 | XR |
| .rdata | 0x2ad000 | 0x6fcf2 | 0x2ab800 | 0x6fe00 | R |
| .data | 0x31d000 | 0x8808 | 0x31b600 | 0x5000 | RW |
| .pdata | 0x326000 | 0x1467c | 0x320600 | 0x14800 | R |
| .didat | 0x33b000 | 0x1c8 | 0x334e00 | 0x200 | RW |
| .rsrc | 0x33c000 | 0x4e10 | 0x335000 | 0x5000 | R |
| .reloc | 0x341000 | 0x66b0 | 0x33a000 | 0x6800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| GDI32.dll | 75 | no |
| USER32.dll | 102 | no |
| KERNEL32.dll | 113 | no |
| ole32.dll | 10 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 2 | no |
| OLEAUT32.dll | 4 | no |
| ADVAPI32.dll | 12 | no |
| USP10.dll | 14 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 4 | no |
| api-ms-win-crt-string-l1-1-0.dll | 15 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 2 | no |
| api-ms-win-core-path-l1-1-0.dll | 1 | no |
| elscore.dll | 4 | no |
| api-ms-win-crt-math-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 6 | yes |
| api-ms-win-core-winrt-l1-1-0.dll | 2 | yes |
| DWrite.dll | 1 | yes |
| d2d1.dll | 1 | yes |
| api-ms-win-shcore-stream-winrt-l1-1-0.dll | 1 | yes |
| api-ms-win-shcore-scaling-l1-1-0.dll | 1 | yes |
| IMM32.dll | 19 | yes |
| UxTheme.dll | 8 | yes |
| NInput.dll | 7 | yes |
| SHLWAPI.dll | 1 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- IID_IRichEditOle @2 rva 0x2cbc18
- IID_IRichEditOleCallback @3 rva 0x2cbc08
- CreateTextServices @4 rva 0x102e20
- IID_ITextServices @5 rva 0x2cc068
- IID_ITextHost @6 rva 0x2cc050
- IID_ITextHost2 @7 rva 0x2cc1f8
- RichEditANSIWndProc @9 rva 0x1bdbf0
- RichEdit10ANSIWndProc @10 rva 0x1bdb40
- SetCustomTextOutHandlerEx @11 rva 0xd160
- DllGetVersion @12 rva 0x1c2540
- RichEditWndProc @13 rva 0x1bdc30
- MathBuildUp @17 rva 0x1513a0
- MathBuildDown @18 rva 0x151680
- MathTranslate @19 rva 0x14e8e0
- GetMathAlphanumericCode @21 rva 0x151900
- GetMathAlphanumeric @22 rva 0x151ba0
- IID_ITextDocument2 @24 rva 0x2cbd18
- IID_ITextServices2 @25 rva 0x2cc0c0
- DllGetActivationFactory @26 rva 0x198140
- IID_IRicheditWindowlessAccessibility @32 rva 0x2cc118
- IID_IRicheditUiaOverrides @33 rva 0x2cbfc0
- ShutdownTextServices @35 rva 0x102ee0
- SetTextServicesDpiCalculationOverride @36 rva 0xb570
- IID_IRicheditUiaNotificationOverrides @37 rva 0x2cc138

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
