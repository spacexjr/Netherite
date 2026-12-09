# Microsoft.UI.Xaml.Phone.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Xaml.Phone.dll`
- size: 1099296 bytes
- sha256: `c709507d8b4c15fc29de9b0f9760407d7ae68226aafec373b69c8c93200c0506`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x42a0
- alignment: section 0x1000, file 0x200
- timestamp: 3897684473
- TLS: true
- x64 exception-directory functions: 3449
- relocation blocks (approx): 2001

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xcb534 | 0x400 | 0xcb600 | XR |
| .rdata | 0xcd000 | 0x2a9da | 0xcba00 | 0x2aa00 | R |
| .data | 0xf8000 | 0x2620 | 0xf6400 | 0x1200 | RW |
| .pdata | 0xfb000 | 0xa1ac | 0xf7600 | 0xa200 | R |
| .rsrc | 0x106000 | 0x3490 | 0x101800 | 0x3600 | R |
| .reloc | 0x10a000 | 0x4e30 | 0x104e00 | 0x5000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 74 | no |
| ADVAPI32.dll | 9 | no |
| ole32.dll | 5 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 4 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 9 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 2 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 4 | no |
| api-ms-win-crt-math-l1-1-0.dll | 3 | no |
| api-ms-win-crt-string-l1-1-0.dll | 7 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 8 | no |
| OLEAUT32.dll | 2 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 1 | no |
| Microsoft.Internal.FrameworkUdk.dll | 1 | no |

## Exports

- DllCanUnloadNow @1 rva 0x13220
- DllGetActivationFactory @2 rva 0x3410
- DllGetClassObject @3 rva 0x13250
- GetDependencyLocatorStorage @4 rva 0x132a0
- SendTelemetryOnSuspend @5 rva 0xc96d0
- XamlControlsGetDatePickerSelection @6 rva 0xcc4d0
- XamlControlsGetListPickerSelection @7 rva 0xcc4e0
- XamlControlsGetTimePickerSelection @8 rva 0xcc4f0
- XamlControlsTestHookCreateLoopingSelector @9 rva 0xcc500
- XamlTestHookFreePhoneResourceLibrary @10 rva 0x13430

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
