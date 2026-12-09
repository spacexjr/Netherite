# Microsoft.UI.Composition.OSSupport.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.UI.Composition.OSSupport.dll`
- size: 67616 bytes
- sha256: `2f71f5dc14b1e56d37d37b6cca436c5c969f99d4729b83e05049ed25529a0220`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x14d0
- alignment: section 0x1000, file 0x1000
- timestamp: 3479766561
- TLS: true
- x64 exception-directory functions: 123
- relocation blocks (approx): 8

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x5822 | 0x1000 | 0x6000 | XR |
| fothk | 0x7000 | 0x1000 | 0x7000 | 0x1000 | XR |
| .rdata | 0x8000 | 0x2464 | 0x8000 | 0x3000 | R |
| .data | 0xb000 | 0xa80 | 0xb000 | 0x1000 | RW |
| .pdata | 0xc000 | 0x5c4 | 0xc000 | 0x1000 | R |
| .reloc | 0xd000 | 0xa8 | 0xd000 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| KERNEL32.dll | 47 | no |
| ntdll.dll | 10 | no |
| api-ms-win-core-com-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 2 | no |

## Exports

- DbgPrompt_Onecore @1 rva 0x55d0
- EnableMouseInPointerForWindow @2 rva 0x57e0
- ExUuidCreate @3 rva 0x55f0
- GetFeatureEnabledState @4 rva 0x5950
- GetFeatureVariant @5 rva 0x5aa0
- GetLastError_Winbase @6 rva 0x5610
- InitializeSListHead_Winbase @7 rva 0x5630
- InterlockedFlushSList_Winbase @8 rva 0x5650
- InterlockedPopEntrySList_Winbase @9 rva 0x5670
- InterlockedPushEntrySList_Winbase @10 rva 0x5690
- KeGetCurrentIrql @11 rva 0x56b0
- MicrosoftTelemetryAssertTriggeredArgs @12 rva 0x58d0
- MicrosoftTelemetryAssertTriggeredNoArgs @13 rva 0x58d0
- NtQueryObject_Ntdll @14 rva 0x56c0
- NtQuerySystemInformation_Onecore @15 rva 0x56e0
- RaiseException_Winbase @16 rva 0x5700
- RaiseFailFastException_Winbase @17 rva 0x5720
- RecordFeatureError @18 rva 0x58d0
- RecordFeatureUsage @19 rva 0x58d0
- RtlDeleteElementGenericTable_Onecore @20 rva 0x5740
- RtlEnumerateGenericTableWithoutSplaying_Onecore @21 rva 0x5760
- RtlInitializeGenericTable_Onecore @22 rva 0x5780
- RtlInsertElementGenericTable_Onecore @23 rva 0x57a0
- RtlLookupElementGenericTable_Onecore @24 rva 0x57c0
- RtlNotifyFeatureUsage @25 rva 0x57e0
- RtlQueryFeatureConfiguration @26 rva 0x57f0
- SetLastError_Winbase @27 rva 0x5810
- SetUnhandledExceptionFilter_Winbase @28 rva 0x5830
- SubscribeFeatureStateChangeNotification @29 rva 0x5ac0
- TerminateProcessOnMemoryExhaustion @30 rva 0x58e0
- UnhandledExceptionFilter_Winbase @31 rva 0x5850
- UnsubscribeFeatureStateChangeNotification @32 rva 0x5ad0
- WideCharToMultiByte_Winbase @33 rva 0x5870
- ZwOpenKey @34 rva 0x5890
- ZwQueryValueKey @35 rva 0x58b0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 30

## Status

- analysis: parsed
- implementation: not started
- validation: none
