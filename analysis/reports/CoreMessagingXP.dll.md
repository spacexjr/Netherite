# CoreMessagingXP.dll

## Identity

- path: `./Minecraft26.63GDK/CoreMessagingXP.dll`
- size: 1042504 bytes
- sha256: `2b1d604460a7d44b5e555e9e3068785b96287b034cb120ecc3290fb70260c762`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x16c0
- alignment: section 0x1000, file 0x1000
- timestamp: 3340479466
- TLS: false
- x64 exception-directory functions: 3264
- relocation blocks (approx): 1058

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0xa3f24 | 0x1000 | 0xa4000 | XR |
| fothk | 0xa5000 | 0x1000 | 0xa5000 | 0x1000 | XR |
| .rdata | 0xa6000 | 0x3c4aa | 0xa6000 | 0x3d000 | R |
| .data | 0xe3000 | 0x1d80 | 0xe3000 | 0x1000 | RW |
| .pdata | 0xe5000 | 0x9900 | 0xe4000 | 0xa000 | R |
| .didat | 0xef000 | 0xe8 | 0xee000 | 0x1000 | RW |
| .rsrc | 0xf0000 | 0x9568 | 0xef000 | 0xa000 | R |
| .reloc | 0xfa000 | 0x29ac | 0xf9000 | 0x3000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 4 | no |
| api-ms-win-core-synch-l1-1-0.dll | 11 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 2 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 1 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| KERNEL32.dll | 49 | no |
| ADVAPI32.dll | 12 | no |
| SHCORE.dll | 3 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 9 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 6 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 5 | no |
| api-ms-win-core-winrt-error-l1-1-1.dll | 3 | no |
| api-ms-win-core-delayload-l1-1-1.dll | 1 | no |
| api-ms-win-core-delayload-l1-1-0.dll | 1 | no |
| ntdll.dll | 24 | no |
| api-ms-win-crt-math-l1-1-0.dll | 1 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| USER32.dll | 16 | yes |
| OLE32.dll | 9 | yes |
| RPCRT4.dll | 1 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- CoreMsgCreateSession @1 rva 0xce80
- CoreMsgGetExistingSession @2 rva 0xcec0
- CoreUICallComputeMaximumMessageSize @3 rva 0x8b3c0
- CoreUICallCreateConversationHost @4 rva 0x8b820
- CoreUICallCreateEndpointHost @5 rva 0x8b950
- CoreUICallCreateEndpointHostWithSendPriority @6 rva 0x8b970
- CoreUICallGetAddressOfParameterInBuffer @7 rva 0x8b4e0
- CoreUICallReceive @8 rva 0x8b550
- CoreUICallSend @9 rva 0x8b630
- CoreUICallSendVaList @10 rva 0x8b670
- CoreUIConfigureTestHost @11 rva 0xcf10
- CoreUIConfigureUserIntegration @12 rva 0xcf30
- CoreUICreateAnonymousStream @13 rva 0xd570
- CoreUIEnableCrossProcessPrototyping @14 rva 0xd6b0
- CoreUIInitializeTestService @15 rva 0xd030
- CoreUIRouteToTestRegistrar @16 rva 0xd6c0
- CoreUIUninitializeTestService @17 rva 0xd060
- DllCanUnloadNow @18 rva 0x8d3c0
- DllGetActivationFactory @19 rva 0x8d410
- DllGetClassObject @20 rva 0x8d600
- MsgBlobCreateShared @21 rva 0x8e00
- MsgBlobCreateStack @22 rva 0x8ee0
- MsgBufferShare @23 rva 0x8f30
- MsgRelease @24 rva 0x8fc0
- MsgStringCreateShared @25 rva 0x9040
- MsgStringCreateStack @26 rva 0x9160
- WinUICreateDispatcherQueueController @27 rva 0x92290
- WinUIGetDispatcherQueueForCurrentThread @28 rva 0x96eb0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
