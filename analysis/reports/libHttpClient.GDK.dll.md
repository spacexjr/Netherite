# libHttpClient.GDK.dll

## Identity

- path: `./Minecraft26.63GDK/libHttpClient.GDK.dll`
- size: 306176 bytes
- sha256: `28848900aee662c037bb92e85e48a692cce6a1a23d920992ae40c8654a4fc8dc`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x2bb50
- alignment: section 0x1000, file 0x200
- timestamp: 1777800447
- TLS: true
- x64 exception-directory functions: 1067
- relocation blocks (approx): 54

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x31509 | 0x400 | 0x31600 | XR |
| .rdata | 0x33000 | 0x146c0 | 0x31a00 | 0x14800 | R |
| .data | 0x48000 | 0x1780 | 0x46200 | 0x1000 | RW |
| .pdata | 0x4a000 | 0x3204 | 0x47200 | 0x3400 | R |
| .xbld | 0x4e000 | 0xe4 | 0x4a600 | 0x200 | RW |
| .reloc | 0x4f000 | 0x21c | 0x4a800 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 42 | no |
| ADVAPI32.dll | 7 | no |
| api-ms-win-core-psm-appnotify-l1-1-0.dll | 2 | no |
| WINHTTP.dll | 15 | no |
| CRYPT32.dll | 4 | no |
| MSVCP140.dll | 30 | no |
| VCRUNTIME140.dll | 15 | no |
| VCRUNTIME140_1.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 3 | no |
| api-ms-win-crt-string-l1-1-0.dll | 5 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 3 | no |
| api-ms-win-crt-math-l1-1-0.dll | 2 | no |
| api-ms-win-crt-time-l1-1-0.dll | 1 | no |

## Exports

- HCAddCallRoutedHandler @1 rva 0x55f0
- HCAddWebSocketRoutedHandler @2 rva 0x5750
- HCCleanup @3 rva 0x58b0
- HCCleanupAsync @4 rva 0x5950
- HCGetHttpCallPerformFunction @5 rva 0x5970
- HCGetLibVersion @6 rva 0x59f0
- HCGetWebSocketConnectResult @7 rva 0x13b60
- HCGetWebSocketFunctions @8 rva 0x13b90
- HCGetWebSocketSendMessageResult @9 rva 0x13c00
- HCHttpCallCloseHandle @10 rva 0xc030
- HCHttpCallCreate @11 rva 0xc0a0
- HCHttpCallDuplicateHandle @12 rva 0xc2b0
- HCHttpCallGetContext @13 rva 0xc300
- HCHttpCallGetId @14 rva 0xc330
- HCHttpCallGetPerformCount @15 rva 0xc350
- HCHttpCallGetRequestUrl @16 rva 0xc380
- HCHttpCallPerformAsync @17 rva 0xc3c0
- HCHttpCallRequestAddDynamicBytesWritten @18 rva 0xc5d0
- HCHttpCallRequestEnableGzipCompression @19 rva 0xc690
- HCHttpCallRequestGetDynamicBytesWritten @20 rva 0xc7c0
- HCHttpCallRequestGetHeader @21 rva 0xc800
- HCHttpCallRequestGetHeaderAtIndex @22 rva 0xc930
- HCHttpCallRequestGetMaxReceiveBufferSize @23 rva 0xca30
- HCHttpCallRequestGetNumHeaders @24 rva 0xca60
- HCHttpCallRequestGetRequestBodyBytes @25 rva 0xcb10
- HCHttpCallRequestGetRequestBodyReadFunction @26 rva 0xcb60
- HCHttpCallRequestGetRequestBodyString @27 rva 0xcbb0
- HCHttpCallRequestGetRetryAllowed @28 rva 0xccc0
- HCHttpCallRequestGetRetryCacheId @29 rva 0xcdc0
- HCHttpCallRequestGetRetryDelay @30 rva 0xcdf0
- HCHttpCallRequestGetTimeout @31 rva 0xcee0
- HCHttpCallRequestGetTimeoutWindow @32 rva 0xcfd0
- HCHttpCallRequestGetUrl @33 rva 0xd0c0
- HCHttpCallRequestSetDynamicSize @34 rva 0xd1e0
- HCHttpCallRequestSetHeader @35 rva 0xd310
- HCHttpCallRequestSetMaxReceiveBufferSize @36 rva 0xd5b0
- HCHttpCallRequestSetProgressReportFunction @37 rva 0xd6d0
- HCHttpCallRequestSetRequestBodyBytes @38 rva 0xd830
- HCHttpCallRequestSetRequestBodyReadFunction @39 rva 0xda50
- HCHttpCallRequestSetRequestBodyString @40 rva 0xdbc0
- HCHttpCallRequestSetRetryAllowed @41 rva 0xdbf0
- HCHttpCallRequestSetRetryCacheId @42 rva 0xdd30
- HCHttpCallRequestSetRetryDelay @43 rva 0xdda0
- HCHttpCallRequestSetSSLValidation @44 rva 0xde90
- HCHttpCallRequestSetTimeout @45 rva 0xe090
- HCHttpCallRequestSetTimeoutWindow @46 rva 0xe1b0
- HCHttpCallRequestSetUrl @47 rva 0xe2d0
- HCHttpCallResponseAddDynamicBytesWritten @48 rva 0xeb20
- HCHttpCallResponseAppendResponseBodyBytes @49 rva 0xebe0
- HCHttpCallResponseGetDynamicBytesWritten @50 rva 0xece0
- HCHttpCallResponseGetHeader @51 rva 0xed20
- HCHttpCallResponseGetHeaderAtIndex @52 rva 0xee50
- HCHttpCallResponseGetNetworkErrorCode @53 rva 0xef50
- HCHttpCallResponseGetNumHeaders @54 rva 0xef90
- HCHttpCallResponseGetPlatformNetworkErrorMessage @55 rva 0xefc0
- HCHttpCallResponseGetResponseBodyBytes @56 rva 0xf000
- HCHttpCallResponseGetResponseBodyBytesSize @57 rva 0xf110
- HCHttpCallResponseGetResponseBodyWriteFunction @58 rva 0xf190
- HCHttpCallResponseGetResponseString @59 rva 0xf1d0
- HCHttpCallResponseGetStatusCode @60 rva 0xf320
- HCHttpCallResponseSetDynamicSize @61 rva 0xf350
- HCHttpCallResponseSetGzipCompressed @62 rva 0xe460
- HCHttpCallResponseSetHeader @63 rva 0xf480
- HCHttpCallResponseSetHeaderWithLength @64 rva 0xf4e0
- HCHttpCallResponseSetNetworkErrorCode @65 rva 0xf760
- HCHttpCallResponseSetPlatformNetworkErrorMessage @66 rva 0xf7c0
- HCHttpCallResponseSetResponseBodyBytes @67 rva 0xf840
- HCHttpCallResponseSetResponseBodyWriteFunction @68 rva 0xf960
- HCHttpCallResponseSetStatusCode @69 rva 0xfa70
- HCHttpCallSetContext @70 rva 0xc4c0
- HCHttpCallSetTracing @71 rva 0xc4f0
- HCHttpDisableAssertsForSSLValidationInDevSandboxes @72 rva 0xe580
- HCInitialize @73 rva 0x5a20
- HCIsInitialized @74 rva 0x5a40
- HCMemGetFunctions @75 rva 0x6140
- HCMemSetFunctions @76 rva 0x6170
- HCMockAddMock @77 rva 0x10bf0
- HCMockCallCloseHandle @78 rva 0x10e30
- HCMockCallCreate @79 rva 0x10e40
- HCMockCallDuplicateHandle @80 rva 0x10f90
- HCMockClearMocks @81 rva 0x10fa0
- HCMockRemoveMock @82 rva 0x110e0
- HCMockResponseSetHeader @83 rva 0x11280
- HCMockResponseSetNetworkErrorCode @84 rva 0x11290
- HCMockResponseSetResponseBodyBytes @85 rva 0x112a0
- HCMockResponseSetStatusCode @86 rva 0x112b0
- HCMockSetMockMatchedCallback @87 rva 0x112c0
- HCRemoveCallRoutedHandler @88 rva 0x5ac0
- HCRemoveWebSocketRoutedHandler @89 rva 0x5c40
- HCSetGlobalProxy @90 rva 0x5dc0
- HCSetHttpCallPerformFunction @91 rva 0x5ff0
- HCSetWebSocketFunctions @92 rva 0x13c30
- HCSettingsGetTraceLevel @93 rva 0xfac0
- HCSettingsSetTraceLevel @94 rva 0xfaf0
- HCTraceCleanup @95 rva 0xfea0
- HCTraceImplMessage @96 rva 0xfee0
- HCTraceImplMessage_v @97 rva 0xff10
- HCTraceImplScopeId @98 rva 0x10140
- HCTraceInit @99 rva 0x10190
- HCTraceSetClientCallback @100 rva 0x10200
- HCTraceSetEtwEnabled @101 rva 0x10240
- HCTraceSetPlatformCallbacks @102 rva 0x10340
- HCTraceSetTraceToDebugger @103 rva 0x103b0
- HCWebSocketCloseHandle @104 rva 0x13d40
- HCWebSocketConnectAsync @105 rva 0x13d90
- HCWebSocketCreate @106 rva 0x13f50
- HCWebSocketDisconnect @107 rva 0x14260
- HCWebSocketDuplicateHandle @108 rva 0x14290
- HCWebSocketGetBinaryMessageFragmentEventFunction @109 rva 0x142e0
- HCWebSocketGetEventFunctions @110 rva 0x14320
- HCWebSocketGetHeader @111 rva 0x14380
- HCWebSocketGetHeaderAtIndex @112 rva 0x144a0
- HCWebSocketGetNumHeaders @113 rva 0x145b0
- HCWebSocketGetPingInterval @114 rva 0x145f0
- HCWebSocketGetProxyUri @115 rva 0x14630
- HCWebSocketSendBinaryMessageAsync @116 rva 0x14670
- HCWebSocketSendMessageAsync @117 rva 0x146a0
- HCWebSocketSetBinaryMessageFragmentEventFunction @118 rva 0x146d0
- HCWebSocketSetHeader @119 rva 0x14700
- HCWebSocketSetMaxReceiveBufferSize @120 rva 0x147d0
- HCWebSocketSetPingInterval @121 rva 0x14800
- HCWebSocketSetProxyUri @122 rva 0x14830
- HCWinHttpResume @123 rva 0x22120
- HCWinHttpSuspend @124 rva 0x221d0

## Portability

- category: **D** (Gdk)
- rationale: GDK/Xbox runtime surface; semantics must be reconstructed
- priority: 10

## Status

- analysis: parsed
- implementation: not started
- validation: none
