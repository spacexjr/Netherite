# Microsoft.ui.xaml.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.ui.xaml.dll`
- size: 15044680 bytes
- sha256: `f4084263744c5dd5c37cc7dbd1f6a26ad7acf989e306184359b4377f3435319b`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x282e60
- alignment: section 0x1000, file 0x200
- timestamp: 1959083674
- TLS: true
- TLS callbacks: 0x283840, 0x2838c0
- x64 exception-directory functions: 49296
- relocation blocks (approx): 51392

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x9d882f | 0x400 | 0x9d8a00 | XR |
| .rdata | 0x9da000 | 0x33a014 | 0x9d8e00 | 0x33a200 | R |
| .data | 0xd15000 | 0x10b8c | 0xd13000 | 0xde00 | RW |
| .pdata | 0xd26000 | 0x906c0 | 0xd20e00 | 0x90800 | R |
| .didat | 0xdb7000 | 0x180 | 0xdb1600 | 0x200 | RW |
| .rsrc | 0xdb8000 | 0x27718 | 0xdb1800 | 0x27800 | R |
| .reloc | 0xde0000 | 0x7d788 | 0xdd9000 | 0x7d800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 175 | no |
| ADVAPI32.dll | 23 | no |
| SHLWAPI.dll | 10 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 3 | no |
| api-ms-win-crt-filesystem-l1-1-0.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 17 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 8 | no |
| api-ms-win-crt-math-l1-1-0.dll | 22 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| CoreMessagingXP.dll | 1 | no |
| Microsoft.Internal.FrameworkUdk.dll | 43 | no |
| Microsoft.UI.Windowing.Core.dll | 1 | no |
| urlmon.dll | 4 | no |
| OLEAUT32.dll | 22 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 16 | no |
| ole32.dll | 17 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 4 | no |
| RPCRT4.dll | 3 | no |
| USER32.dll | 81 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 6 | no |
| GDI32.dll | 13 | no |
| DWrite.dll | 1 | no |
| d3d11.dll | 1 | no |
| api-ms-win-power-setting-l1-1-0.dll | 2 | no |
| api-ms-win-core-path-l1-1-0.dll | 2 | no |
| api-ms-win-ro-typeresolution-l1-1-0.dll | 1 | no |
| VERSION.dll | 3 | no |
| api-ms-win-dx-d3dkmt-l1-1-0.dll | 1 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 2 | no |
| UxTheme.dll | 5 | no |
| ntdll.dll | 2 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 8 | no |
| d2d1.dll | 1 | no |
| Microsoft.UI.Xaml.Internal.dll | 19 | yes |
| UIAutomationCore.DLL | 12 | yes |
| IMM32.dll | 3 | yes |
| dwmapi.dll | 2 | yes |
| XmlLite.dll | 2 | yes |
| PROPSYS.dll | 1 | yes |
| CRYPT32.dll | 2 | yes |

Notable imported symbols:

- `CoCreateInstance`
- `D3D11CreateDevice`

## Exports

- DllCanUnloadNow @1 rva 0x27b130
- DllGetActivationFactory @2 rva 0x18c960
- DllMain @3 rva 0x28b3c0
- GetErrorContextIndex @4 rva 0x27ab70
- GetHeapHandle @5 rva 0x27af60
- OverrideXamlMetadataProvider @6 rva 0x39d3a0
- OverrideXamlResourcePropertyBag @7 rva 0x39d3b0
- XamlCheckProcessRequirements @8 rva 0x27aff0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
