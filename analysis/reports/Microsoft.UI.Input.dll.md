# Microsoft.UI.Input.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Input.dll`
- size: 1710152 bytes
- sha256: `67cc7355404ff8c8c98e069cc45c83ec0b5887393cad2b8e44cb13b3bcf8b8a9`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x34d0
- alignment: section 0x1000, file 0x1000
- timestamp: 802195288
- TLS: true
- x64 exception-directory functions: 4285
- relocation blocks (approx): 1840

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xfb5e4 | 0x1000 | 0xfc000 | XR |
| fothk | 0xfd000 | 0x1000 | 0xfd000 | 0x1000 | XR |
| .rdata | 0xfe000 | 0x6b8ac | 0xfe000 | 0x6c000 | R |
| .data | 0x16a000 | 0x3e80 | 0x16a000 | 0x3000 | RW |
| .pdata | 0x16e000 | 0xc8dc | 0x16d000 | 0xd000 | R |
| .didat | 0x17b000 | 0x130 | 0x17a000 | 0x1000 | RW |
| .rsrc | 0x17c000 | 0x1e5c0 | 0x17b000 | 0x1f000 | R |
| .reloc | 0x19b000 | 0x483c | 0x19a000 | 0x5000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 2 | no |
| ntdll.dll | 8 | no |
| Microsoft.Internal.FrameworkUdk.dll | 15 | no |
| Microsoft.UI.Composition.OSSupport.dll | 5 | no |
| marshal.dll | 4 | no |
| CoreMessagingXP.dll | 6 | no |
| Microsoft.InputStateManager.dll | 3 | no |
| Microsoft.UI.Windowing.Core.dll | 13 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 4 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 4 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 7 | no |
| api-ms-win-rtcore-ntuser-wmpointer-l1-1-0.dll | 4 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 13 | no |
| api-ms-win-core-synch-l1-2-0.dll | 5 | no |
| api-ms-win-core-synch-l1-1-0.dll | 20 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-com-l1-1-0.dll | 4 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 2 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 8 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 5 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 2 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 2 | no |
| api-ms-win-core-string-l1-1-0.dll | 2 | no |
| api-ms-win-core-profile-l1-1-0.dll | 2 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 3 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 1 | no |
| api-ms-win-core-registry-l1-1-0.dll | 2 | no |
| api-ms-win-core-errorhandling-l1-1-2.dll | 1 | no |
| api-ms-win-core-com-l1-1-1.dll | 1 | no |
| api-ms-win-core-processthreads-l1-1-1.dll | 2 | no |
| OLEAUT32.dll | 9 | no |
| api-ms-win-security-base-l1-1-0.dll | 1 | no |
| USER32.dll | 71 | no |
| KERNEL32.dll | 2 | no |
| GDI32.dll | 4 | no |
| dcomp.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 6 | no |
| api-ms-win-crt-math-l1-1-0.dll | 10 | no |
| api-ms-win-core-memory-l1-1-0.dll | 2 | no |
| api-ms-win-crt-string-l1-1-0.dll | 1 | no |
| ext-ms-win-rtcore-ntuser-dpi-l1-2-0.dll | 6 | yes |
| ext-ms-win-ntuser-gui-l1-1-0.dll | 1 | yes |
| ext-ms-win-ntuser-gui-l1-3-0.dll | 1 | yes |
| ext-ms-win-uiacore-l1-1-0.dll | 2 | yes |
| NInput.dll | 17 | yes |
| ext-ms-win-ntuser-private-l1-2-0.dll | 1 | yes |
| api-ms-win-shcore-scaling-l1-1-1.dll | 1 | yes |
| api-ms-win-shcore-scaling-l1-1-0.dll | 1 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- LiftedInputCapturePointerIdForDragAndDrop @1 rva 0x10de0
- DllCanUnloadNow @2 rva 0x160e0
- DllGetActivationFactory @3 rva 0x16170
- DllGetClassObject @4 rva 0x16250
- InitializeDirectManipulationHookInProc @5 rva 0x16a80

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
