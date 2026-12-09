# WinPixEventRuntime.dll

## Identity

- path: `./Minecraft26.63GDK/WinPixEventRuntime.dll`
- size: 58368 bytes
- sha256: `81adcfd8253c3489be720da7e30f16004dc9a1f02a8b418c6c3aef4993032e6d`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x55e0
- alignment: section 0x1000, file 0x200
- timestamp: 1709933960
- TLS: true
- TLS callbacks: 0x5620, 0x58c0
- x64 exception-directory functions: 133
- relocation blocks (approx): 12

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x560e | 0x400 | 0x5800 | XR |
| .rdata | 0x7000 | 0x27c0 | 0x5c00 | 0x2800 | R |
| .data | 0xa000 | 0x968 | 0x8400 | 0x200 | RW |
| .pdata | 0xb000 | 0x63c | 0x8600 | 0x800 | R |
| .rsrc | 0xc000 | 0x5c8 | 0x8e00 | 0x600 | R |
| .reloc | 0xd000 | 0x80 | 0x9400 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 35 | no |
| ADVAPI32.dll | 3 | no |
| MSVCP140.dll | 5 | no |
| VCRUNTIME140_1.dll | 1 | no |
| VCRUNTIME140.dll | 9 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |

## Exports

- PIXBeginEventOnCommandList @1 rva 0x4190
- PIXBeginEventOnCommandQueue @2 rva 0x4270
- PIXEndEventOnCommandList @3 rva 0x4130
- PIXEndEventOnCommandQueue @4 rva 0x4160
- PIXSetMarkerOnCommandList @5 rva 0x4350
- PIXSetMarkerOnCommandQueue @6 rva 0x4430
- PIXBeginCapture2 @7 rva 0x1070
- PIXEndCapture @8 rva 0x1120
- PIXEventsReplaceBlock @9 rva 0x3cc0
- PIXGetCaptureState @10 rva 0x4120
- PIXGetThreadInfo @11 rva 0x2620
- PIXNotifyWakeFromFenceSignal @12 rva 0x3f50
- PIXRecordMemoryAllocationEvent @13 rva 0x3fc0
- PIXRecordMemoryFreeEvent @14 rva 0x4070
- PIXReportCounter @15 rva 0x3ea0

## Portability

- category: **B** (Reimplementable)
- rationale: no known direct Linux equivalent; candidate for Rust reconstruction
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
