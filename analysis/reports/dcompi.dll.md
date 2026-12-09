# dcompi.dll

## Identity

- path: `./Minecraft26.63GDK/dcompi.dll`
- size: 1652768 bytes
- sha256: `bb39f260482b3aa793b31d23e6cb419b7ff1215905f9e902ccbfa964bf0252e1`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x2260
- alignment: section 0x1000, file 0x1000
- timestamp: 3587240543
- TLS: true
- x64 exception-directory functions: 4753
- relocation blocks (approx): 3240

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x121c4c | 0x1000 | 0x122000 | XR |
| fothk | 0x123000 | 0x1000 | 0x123000 | 0x1000 | XR |
| .rdata | 0x124000 | 0x46386 | 0x124000 | 0x47000 | R |
| .data | 0x16b000 | 0x8d40 | 0x16b000 | 0x5000 | RW |
| .pdata | 0x174000 | 0xdecc | 0x170000 | 0xe000 | R |
| .didat | 0x182000 | 0x68 | 0x17e000 | 0x1000 | RW |
| .rsrc | 0x183000 | 0x9270 | 0x17f000 | 0xa000 | R |
| .reloc | 0x18d000 | 0x7ef0 | 0x189000 | 0x8000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 4 | no |
| api-ms-win-crt-string-l1-1-0.dll | 10 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| api-ms-win-crt-math-l1-1-0.dll | 4 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 6 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 8 | no |
| KERNEL32.dll | 91 | no |
| USER32.dll | 5 | no |
| marshal.dll | 23 | no |
| dwmcorei.dll | 2 | no |
| CoreMessagingXP.dll | 4 | no |
| Microsoft.UI.Composition.OSSupport.dll | 5 | no |
| Microsoft.Internal.FrameworkUdk.dll | 7 | no |
| api-ms-win-downlevel-advapi32-l1-1-0.dll | 7 | no |
| api-ms-win-downlevel-ole32-l1-1-0.dll | 4 | no |
| api-ms-win-core-com-l1-1-1.dll | 1 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 6 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 3 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 1 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 13 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 1 | no |
| ntdll.dll | 13 | no |
| d3d11.dll | 1 | no |
| dcomp.dll | 1 | no |
| api-ms-win-core-apiquery-l1-1-0.dll | 1 | no |
| wuceffectsi.dll | 2 | yes |
| ext-ms-win-gdi-devcaps-l1-1-0.dll | 1 | yes |
| api-ms-win-appmodel-unlock-l1-1-0.dll | 1 | yes |
| OLEAUT32.dll | 1 | yes |
| dxgi.dll | 1 | yes |
| d2d1.dll | 1 | yes |

Notable imported symbols:

- `CoCreateInstance`
- `D3D11CreateDevice`
- `CreateDXGIFactory1`

## Exports

- DllCanUnloadNow @1 rva 0x493f0
- DllGetActivationFactory @2 rva 0x4a390
- DllGetClassObject @3 rva 0x49450
- WinUIDCompositionCreateDevice3 @4 rva 0x59d0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
