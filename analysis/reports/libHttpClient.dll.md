# libHttpClient.dll

## Identity

- path: `./Minecraft26.63GDK/libHttpClient.dll`
- size: 337352 bytes
- sha256: `488b31036d7639915fad07e2050a412f0367b065f96c9cd3804051699d10bd3a`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x28140
- alignment: section 0x1000, file 0x200
- timestamp: 1775193241
- TLS: true
- x64 exception-directory functions: 1127
- relocation blocks (approx): 53

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x2ef03 | 0x400 | 0x2f000 | XR |
| .rdata | 0x30000 | 0x1b450 | 0x2f400 | 0x1b600 | R |
| .data | 0x4c000 | 0x16f8 | 0x4aa00 | 0x1000 | RW |
| .pdata | 0x4e000 | 0x34d4 | 0x4ba00 | 0x3600 | R |
| .xbld | 0x52000 | 0xdc | 0x4f000 | 0x200 | RW |
| .rsrc | 0x53000 | 0x4e8 | 0x4f200 | 0x600 | R |
| .reloc | 0x54000 | 0x214 | 0x4f800 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| VCRUNTIME140.dll | 14 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |
| api-ms-win-crt-string-l1-1-0.dll | 7 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 3 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |
| api-ms-win-crt-math-l1-1-0.dll | 2 | no |
| api-ms-win-crt-time-l1-1-0.dll | 1 | no |
| MSVCP140.dll | 38 | no |
| KERNEL32.dll | 38 | no |
| ADVAPI32.dll | 4 | no |
| WINHTTP.dll | 15 | no |
| CRYPT32.dll | 4 | no |

## Exports

- HCAddCallRoutedHandler @1 rva 0xcde0
- HCAddWebSocketRoutedHandler @2 rva 0xcf90
- HCCleanup @3 rva 0xd140
- HCCleanupAsync @4 rva 0xd1f0
- HCGetHttpCallPerformFunction @5 rva 0xd220
- HCGetLibVersion @6 rva 0xd2b0
- HCGetWebSocketConnectResult @7 rva 0x1c420
- HCGetWebSocketFunctions @8 rva 0x1c470
- HCGetWebSocketSendMessageResult @9 rva 0x1c4f0
- HCHttpCallCloseHandle @10 rva 0x13ac0
- HCHttpCallCreate @11 rva 0x13b40
- HCHttpCallDuplicateHandle @12 rva 0x13d70
- HCHttpCallGetContext @13 rva 0x13dd0
- HCHttpCallGetId @14 rva 0x13e10
- HCHttpCallGetPerformCount @15 rva 0x13e50
- HCHttpCallGetRequestUrl @16 rva 0x13e90
- HCHttpCallPerformAsync @17 rva 0x13ee0
- HCHttpCallRequestAddDynamicBytesWritten @18 rva 0x14310
- HCHttpCallRequestEnableGzipCompression @19 rva 0x143f0
- HCHttpCallRequestGetDynamicBytesWritten @20 rva 0x14560
- HCHttpCallRequestGetHeader @21 rva 0x145b0
- HCHttpCallRequestGetHeaderAtIndex @22 rva 0x14710
- HCHttpCallRequestGetMaxReceiveBufferSize @23 rva 0x14820
- HCHttpCallRequestGetNumHeaders @24 rva 0x14860
- HCHttpCallRequestGetRequestBodyBytes @25 rva 0x14930
- HCHttpCallRequestGetRequestBodyReadFunction @26 rva 0x14990
- HCHttpCallRequestGetRequestBodyString @27 rva 0x149f0
- HCHttpCallRequestGetRetryAllowed @28 rva 0x14af0
- HCHttpCallRequestGetRetryCacheId @29 rva 0x14c20
- HCHttpCallRequestGetRetryDelay @30 rva 0x14c60
- HCHttpCallRequestGetTimeout @31 rva 0x14d90
- HCHttpCallRequestGetTimeoutWindow @32 rva 0x14ec0
- HCHttpCallRequestGetUrl @33 rva 0x14ff0
- HCHttpCallRequestSetDynamicSize @34 rva 0x15150
- HCHttpCallRequestSetHeader @35 rva 0x152c0
- HCHttpCallRequestSetMaxReceiveBufferSize @36 rva 0x15400
- HCHttpCallRequestSetProgressReportFunction @37 rva 0x15560
- HCHttpCallRequestSetRequestBodyBytes @38 rva 0x15700
- HCHttpCallRequestSetRequestBodyReadFunction @39 rva 0x15910
- HCHttpCallRequestSetRequestBodyString @40 rva 0x15b40
- HCHttpCallRequestSetRetryAllowed @41 rva 0x15b90
- HCHttpCallRequestSetRetryCacheId @42 rva 0x15d10
- HCHttpCallRequestSetRetryDelay @43 rva 0x15d90
- HCHttpCallRequestSetSSLValidation @44 rva 0x15ec0
- HCHttpCallRequestSetTimeout @45 rva 0x15f50
- HCHttpCallRequestSetTimeoutWindow @46 rva 0x160b0
- HCHttpCallRequestSetUrl @47 rva 0x16210
- HCHttpCallResponseAddDynamicBytesWritten @48 rva 0x16ad0
- HCHttpCallResponseAppendResponseBodyBytes @49 rva 0x16bb0
- HCHttpCallResponseGetDynamicBytesWritten @50 rva 0x16cc0
- HCHttpCallResponseGetHeader @51 rva 0x16d10
- HCHttpCallResponseGetHeaderAtIndex @52 rva 0x16e70
- HCHttpCallResponseGetNetworkErrorCode @53 rva 0x16f80
- HCHttpCallResponseGetNumHeaders @54 rva 0x16fd0
- HCHttpCallResponseGetPlatformNetworkErrorMessage @55 rva 0x17010
- HCHttpCallResponseGetResponseBodyBytes @56 rva 0x17060
- HCHttpCallResponseGetResponseBodyBytesSize @57 rva 0x17190
- HCHttpCallResponseGetResponseBodyWriteFunction @58 rva 0x17220
- HCHttpCallResponseGetResponseString @59 rva 0x17270
- HCHttpCallResponseGetStatusCode @60 rva 0x173c0
- HCHttpCallResponseSetDynamicSize @61 rva 0x17400
- HCHttpCallResponseSetGzipCompressed @62 rva 0x16390
- HCHttpCallResponseSetHeader @63 rva 0x17570
- HCHttpCallResponseSetHeaderWithLength @64 rva 0x17600
- HCHttpCallResponseSetNetworkErrorCode @65 rva 0x179f0
- HCHttpCallResponseSetPlatformNetworkErrorMessage @66 rva 0x17a60
- HCHttpCallResponseSetResponseBodyBytes @67 rva 0x17bf0
- HCHttpCallResponseSetResponseBodyWriteFunction @68 rva 0x17ce0
- HCHttpCallResponseSetStatusCode @69 rva 0x17e30
- HCHttpCallSetContext @70 rva 0x14020
- HCHttpCallSetTracing @71 rva 0x14060
- HCHttpDisableAssertsForSSLValidationInDevSandboxes @72 rva 0x164e0
- HCInitialize @73 rva 0xd2f0
- HCIsInitialized @74 rva 0xd320
- HCMemGetFunctions @75 rva 0xdc10
- HCMemSetFunctions @76 rva 0xdc40
- HCMockAddMock @77 rva 0x190f0
- HCMockCallCloseHandle @78 rva 0x19370
- HCMockCallCreate @79 rva 0x19390
- HCMockCallDuplicateHandle @80 rva 0x19510
- HCMockClearMocks @81 rva 0x19530
- HCMockRemoveMock @82 rva 0x196d0
- HCMockResponseSetHeader @83 rva 0x198e0
- HCMockResponseSetNetworkErrorCode @84 rva 0x19900
- HCMockResponseSetResponseBodyBytes @85 rva 0x19920
- HCMockResponseSetStatusCode @86 rva 0x19940
- HCMockSetMockMatchedCallback @87 rva 0x19960
- HCRemoveCallRoutedHandler @88 rva 0xd3e0
- HCRemoveWebSocketRoutedHandler @89 rva 0xd5e0
- HCSetGlobalProxy @90 rva 0xd7e0
- HCSetHttpCallPerformFunction @91 rva 0xda40
- HCSetWebSocketFunctions @92 rva 0x1c540
- HCSettingsGetTraceLevel @93 rva 0x17e90
- HCSettingsSetTraceLevel @94 rva 0x17ed0
- HCTraceCleanup @95 rva 0x182b0
- HCTraceImplMessage @96 rva 0x182f0
- HCTraceImplMessage_v @97 rva 0x18340
- HCTraceImplScopeId @98 rva 0x18560
- HCTraceInit @99 rva 0x18580
- HCTraceSetClientCallback @100 rva 0x185c0
- HCTraceSetEtwEnabled @101 rva 0x18610
- HCTraceSetPlatformCallbacks @102 rva 0x18720
- HCTraceSetTraceToDebugger @103 rva 0x187a0
- HCWebSocketCloseHandle @104 rva 0x1c610
- HCWebSocketConnectAsync @105 rva 0x1c670
- HCWebSocketCreate @106 rva 0x1c7e0
- HCWebSocketDisconnect @107 rva 0x1c9f0
- HCWebSocketDuplicateHandle @108 rva 0x1ca30
- HCWebSocketGetBinaryMessageFragmentEventFunction @109 rva 0x1ca90
- HCWebSocketGetEventFunctions @110 rva 0x1cae0
- HCWebSocketGetHeader @111 rva 0x1cb50
- HCWebSocketGetHeaderAtIndex @112 rva 0x1cca0
- HCWebSocketGetNumHeaders @113 rva 0x1cdd0
- HCWebSocketGetPingInterval @114 rva 0x1ce20
- HCWebSocketGetProxyUri @115 rva 0x1ce70
- HCWebSocketSendBinaryMessageAsync @116 rva 0x1ced0
- HCWebSocketSendMessageAsync @117 rva 0x1cf20
- HCWebSocketSetBinaryMessageFragmentEventFunction @118 rva 0x1cf60
- HCWebSocketSetHeader @119 rva 0x1cfa0
- HCWebSocketSetMaxReceiveBufferSize @120 rva 0x1d070
- HCWebSocketSetPingInterval @121 rva 0x1d0b0
- HCWebSocketSetProxyUri @122 rva 0x1d0f0
- HCWinHttpResume @123 rva 0x165e0
- HCWinHttpSuspend @124 rva 0x165e0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
