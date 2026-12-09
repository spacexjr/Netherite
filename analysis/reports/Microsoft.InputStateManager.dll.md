# Microsoft.InputStateManager.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.InputStateManager.dll`
- size: 448544 bytes
- sha256: `b964b98e610cb5d4d2a4fbb5822d892da0566290bace5d0ac0a4216f0ac7bac5`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x2170
- alignment: section 0x1000, file 0x1000
- timestamp: 2478138605
- TLS: true
- x64 exception-directory functions: 1227
- relocation blocks (approx): 213

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x49d0c | 0x1000 | 0x4a000 | XR |
| fothk | 0x4b000 | 0x1000 | 0x4b000 | 0x1000 | XR |
| .rdata | 0x4c000 | 0x17508 | 0x4c000 | 0x18000 | R |
| .data | 0x64000 | 0x2020 | 0x64000 | 0x1000 | RW |
| .pdata | 0x67000 | 0x3984 | 0x65000 | 0x4000 | R |
| .rsrc | 0x6b000 | 0x458 | 0x69000 | 0x1000 | R |
| .reloc | 0x6c000 | 0x8b0 | 0x6a000 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ntdll.dll | 4 | no |
| api-ms-win-rtcore-ntuser-private-l1-1-1.dll | 2 | no |
| api-ms-win-rtcore-ntuser-wmpointer-l1-1-0.dll | 12 | no |
| KERNEL32.dll | 56 | no |
| ADVAPI32.dll | 5 | no |
| OLE32.dll | 1 | no |
| USER32.dll | 23 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 1 | no |
| api-ms-win-core-synch-l1-2-0.dll | 3 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-processthreads-l1-1-3.dll | 1 | no |
| ext-ms-win-ntuser-private-l1-1-1.dll | 1 | no |
| ext-ms-win-rtcore-ntuser-dpi-l1-2-0.dll | 2 | no |
| CoreMessagingXP.dll | 4 | no |
| Microsoft.UI.Composition.OSSupport.dll | 4 | no |
| Microsoft.Internal.FrameworkUdk.dll | 3 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| Microsoft.UI.Input.dll | 1 | no |
| marshal.dll | 4 | no |
| OLEAUT32.dll | 4 | no |
| api-ms-win-crt-math-l1-1-0.dll | 1 | no |

## Exports

- <ordinal-only> @8 rva 0x7070
- AttachSystemInputSink @9 rva 0x6b20
- CreateInProcInputHost @10 rva 0x6ce0
- CreateIslandInputConnection @11 rva 0x6ea0
- DelegateCapturePointersInProc @12 rva 0x7370
- DelegateInputInProc @13 rva 0x73d0
- DelegateReleasePointerCaptureInProc @14 rva 0x7500
- DestroyInProcInputHost @15 rva 0x6fc0
- HandleDelegatedInputInProc @16 rva 0x75c0
- InitDManipHookInProc @17 rva 0x7700
- LiftedDragStartAsync @18 rva 0x70a0
- LiftedDragStartAsync_OnInputThread @19 rva 0x7200
- NotifyInputSinkParented @20 rva 0x2ff10
- NotifyInputSinkRemoved @21 rva 0x2ff70
- NotifyInputSinkTransformChanged @22 rva 0x30110
- RegisterManipulationThread @23 rva 0x79c0
- SendMessageCallbackInProc @24 rva 0x7720
- SetManipulationInputTarget @25 rva 0x7a30
- StopAndEndInertia @26 rva 0x7a90
- UndelegateInputInProc @27 rva 0x7840

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
