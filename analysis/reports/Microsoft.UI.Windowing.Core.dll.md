# Microsoft.UI.Windowing.Core.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Windowing.Core.dll`
- size: 542752 bytes
- sha256: `ca0015abf1533f2f3357c8a6480a6ceb2adda66810f0d5d257da33ef13e3315c`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1cb0
- alignment: section 0x1000, file 0x1000
- timestamp: 2485307832
- TLS: true
- x64 exception-directory functions: 1700
- relocation blocks (approx): 537

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x501ec | 0x1000 | 0x51000 | XR |
| fothk | 0x52000 | 0x1000 | 0x52000 | 0x1000 | XR |
| .rdata | 0x53000 | 0x20948 | 0x53000 | 0x21000 | R |
| .data | 0x74000 | 0x12a0 | 0x74000 | 0x1000 | RW |
| .pdata | 0x76000 | 0x4fb0 | 0x75000 | 0x5000 | R |
| .didat | 0x7b000 | 0x138 | 0x7a000 | 0x1000 | RW |
| .rsrc | 0x7c000 | 0x4620 | 0x7b000 | 0x5000 | R |
| .reloc | 0x81000 | 0x1554 | 0x80000 | 0x2000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 1 | no |
| CoreMessagingXP.dll | 1 | no |
| Microsoft.Internal.FrameworkUdk.dll | 1 | no |
| api-ms-win-core-apiquery-l2-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 13 | no |
| api-ms-win-core-synch-l1-1-0.dll | 17 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 8 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 2 | no |
| api-ms-win-core-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 7 | no |
| api-ms-win-core-synch-l1-2-0.dll | 4 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 4 | no |
| api-ms-win-core-com-l1-1-0.dll | 4 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 1 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-largeinteger-l1-1-0.dll | 1 | no |
| api-ms-win-core-registry-l1-1-0.dll | 1 | no |
| OLEAUT32.dll | 5 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-security-base-l1-1-0.dll | 1 | no |
| RPCRT4.dll | 2 | no |
| api-ms-win-core-atoms-l1-1-0.dll | 3 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 2 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 4 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| USER32.dll | 53 | no |
| api-ms-win-rtcore-ntuser-private-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 6 | no |
| api-ms-win-crt-math-l1-1-0.dll | 1 | no |
| api-ms-win-core-delayload-l1-1-1.dll | 1 | no |
| api-ms-win-core-delayload-l1-1-0.dll | 1 | no |
| api-ms-win-ntuser-sysparams-l1-1-0.dll | 2 | yes |
| api-ms-win-core-winrt-l1-1-0.dll | 2 | yes |
| d3d11.dll | 1 | yes |
| ext-ms-win-uiacore-l1-1-1.dll | 1 | yes |
| ext-ms-win-uiacore-l1-1-0.dll | 2 | yes |
| api-ms-win-shcore-scaling-l1-1-1.dll | 1 | yes |
| api-ms-win-shcore-stream-l1-1-0.dll | 1 | yes |
| dcomp.dll | 1 | yes |
| GDI32.dll | 10 | yes |
| UXTHEME.dll | 6 | yes |
| ext-ms-win-windowing-internal-l1-1-0.dll | 1 | yes |

Notable imported symbols:

- `CoCreateInstance`
- `D3D11CreateDevice`

## Exports

- AddMessageFilterToFilter @1 rva 0x33100
- AddMessageListToFilter @2 rva 0x33170
- AddMessageNameToFilter @3 rva 0x331f0
- AddMessageRangeToFilter @4 rva 0x33280
- AddMessageToFilter @5 rva 0x33300
- AttachWindowFeature @6 rva 0x33390
- ContentNodeManagerCreate @7 rva 0x25100
- ContentPreTranslateMessage @8 rva 0x335f0
- CreateFeatureTypeBuilder @9 rva 0x25290
- CreateFeatureWindow @10 rva 0x33610
- CreateMessageFilter @11 rva 0x33850
- CreateMessageFilterBuilder @12 rva 0x25340
- DefFeatureProc @13 rva 0x338d0
- DestroyMessageFilter @14 rva 0x338f0
- DetachWindowFeature @15 rva 0x25490
- DllGetActivationFactory @16 rva 0x33da0
- GetFeatureInstanceData @17 rva 0x25510
- GetFeatureStyles @18 rva 0x255d0
- GetFeatureTypeData @19 rva 0x33950
- GetWindowFeature @20 rva 0x339d0
- RegisterFeatureWindowClass @21 rva 0x33ac0
- RegisterWindowFeature @22 rva 0x33b50
- SetFeatureInstanceData @23 rva 0x256e0
- SetFeatureStyles @24 rva 0x257b0
- UnregisterWindowFeature @25 rva 0x33bc0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
