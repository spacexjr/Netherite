# Microsoft.Xbox.Services.C.Thunks.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.Xbox.Services.C.Thunks.dll`
- size: 1994960 bytes
- sha256: `835ae9691376ffdc81f33a7aee8797340c75656738eda670095f6fd18a038051`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x11fff0
- alignment: section 0x1000, file 0x200
- timestamp: 1775148135
- TLS: true
- x64 exception-directory functions: 4376
- relocation blocks (approx): 609

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x16376b | 0x400 | 0x163800 | XR |
| .rdata | 0x165000 | 0x57430 | 0x163c00 | 0x57600 | R |
| .data | 0x1bd000 | 0x1b0d0 | 0x1bb200 | 0x1aa00 | RW |
| .pdata | 0x1d9000 | 0xcd20 | 0x1d5c00 | 0xce00 | R |
| .xbld | 0x1e6000 | 0xdc | 0x1e2a00 | 0x200 | RW |
| .rsrc | 0x1e7000 | 0x3b8 | 0x1e2c00 | 0x400 | R |
| .reloc | 0x1e8000 | 0x17cc | 0x1e3000 | 0x1800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 3 | no |
| MSVCP140.dll | 98 | no |
| KERNEL32.dll | 42 | no |
| VCRUNTIME140.dll | 18 | no |
| VCRUNTIME140_1.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 6 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 13 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 15 | no |
| api-ms-win-crt-filesystem-l1-1-0.dll | 3 | no |
| api-ms-win-crt-time-l1-1-0.dll | 3 | no |
| api-ms-win-crt-math-l1-1-0.dll | 3 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 4 | no |
| api-ms-win-core-psm-appnotify-l1-1-0.dll | 2 | no |
| ole32.dll | 2 | no |
| libHttpClient.dll | 49 | no |

## Exports

- XblAchievementsAddAchievementProgressChangeHandler @1 rva 0x122e50
- XblAchievementsGetAchievementAsync @2 rva 0x122f80
- XblAchievementsGetAchievementResult @3 rva 0xaca30
- XblAchievementsGetAchievementsForTitleIdAsync @4 rva 0x123200
- XblAchievementsGetAchievementsForTitleIdResult @5 rva 0xaca30
- XblAchievementsManagerAddLocalUser @6 rva 0x124ae0
- XblAchievementsManagerDoWork @7 rva 0x124b20
- XblAchievementsManagerGetAchievement @8 rva 0x124b80
- XblAchievementsManagerGetAchievements @9 rva 0x124d10
- XblAchievementsManagerGetAchievementsByState @10 rva 0x124ea0
- XblAchievementsManagerIsUserInitialized @11 rva 0x125050
- XblAchievementsManagerRemoveLocalUser @12 rva 0x1251a0
- XblAchievementsManagerResultCloseHandle @13 rva 0x7c970
- XblAchievementsManagerResultDuplicateHandle @14 rva 0x7e170
- XblAchievementsManagerResultGetAchievements @15 rva 0x1251e0
- XblAchievementsManagerUpdateAchievement @16 rva 0x1252f0
- XblAchievementsRemoveAchievementProgressChangeHandler @17 rva 0x1233c0
- XblAchievementsResultCloseHandle @18 rva 0x7c970
- XblAchievementsResultDuplicateHandle @19 rva 0x7e170
- XblAchievementsResultGetAchievements @20 rva 0x123450
- XblAchievementsResultGetNextAsync @21 rva 0x123560
- XblAchievementsResultGetNextResult @22 rva 0xaca30
- XblAchievementsResultHasNext @23 rva 0x1236c0
- XblAchievementsUpdateAchievementAsync @24 rva 0x123770
- XblAchievementsUpdateAchievementForTitleIdAsync @25 rva 0x123b50
- XblAddServiceCallRoutedHandler @26 rva 0x37c0
- XblCleanupAsync @27 rva 0x38a0
- XblContextCloseHandle @28 rva 0x7c970
- XblContextCreateHandle @29 rva 0x125440
- XblContextDuplicateHandle @30 rva 0x7e170
- XblContextGetUser @31 rva 0x125640
- XblContextGetXboxUserId @32 rva 0x125680
- XblContextSettingsGetHttpRetryDelay @33 rva 0xb7120
- XblContextSettingsGetHttpTimeoutWindow @34 rva 0xb71b0
- XblContextSettingsGetLongHttpTimeout @35 rva 0xb7240
- XblContextSettingsGetUseCrossPlatformQosServers @36 rva 0xb72d0
- XblContextSettingsGetWebsocketTimeoutWindow @37 rva 0xb7360
- XblContextSettingsSetHttpRetryDelay @38 rva 0xb73f0
- XblContextSettingsSetHttpTimeoutWindow @39 rva 0xb7480
- XblContextSettingsSetLongHttpTimeout @40 rva 0xb7500
- XblContextSettingsSetUseCrossPlatformQosServers @41 rva 0xb7580
- XblContextSettingsSetWebsocketTimeoutWindow @42 rva 0xb7610
- XblDisableAssertsForXboxLiveThrottlingInDevSandboxes @43 rva 0x3a00
- XblEventsWriteInGameEvent @44 rva 0x1256c0
- XblFormatSecureDeviceAddress @45 rva 0x7c820
- XblGetAsyncQueue @46 rva 0x3aa0
- XblGetErrorCondition @47 rva 0x3b90
- XblGetScid @48 rva 0x3da0
- XblHttpCallCloseHandle @49 rva 0x125bd0
- XblHttpCallCreate @50 rva 0x125c10
- XblHttpCallDuplicateHandle @51 rva 0x7e170
- XblHttpCallGetHeader @52 rva 0x125f90
- XblHttpCallGetHeaderAtIndex @53 rva 0x125fc0
- XblHttpCallGetNetworkErrorCode @54 rva 0x125ff0
- XblHttpCallGetNumHeaders @55 rva 0x126020
- XblHttpCallGetPlatformNetworkErrorMessage @56 rva 0x126050
- XblHttpCallGetRequestUrl @57 rva 0x126080
- XblHttpCallGetResponseBodyBytes @58 rva 0x1260c0
- XblHttpCallGetResponseBodyBytesSize @59 rva 0x1260f0
- XblHttpCallGetResponseString @60 rva 0x126120
- XblHttpCallGetStatusCode @61 rva 0x126150
- XblHttpCallPerformAsync @62 rva 0x1261a0
- XblHttpCallRequestSetHeader @63 rva 0x1263c0
- XblHttpCallRequestSetLongHttpCall @64 rva 0x126510
- XblHttpCallRequestSetRequestBodyBytes @65 rva 0x126540
- XblHttpCallRequestSetRequestBodyString @66 rva 0x126570
- XblHttpCallRequestSetRetryAllowed @67 rva 0x1265a0
- XblHttpCallRequestSetRetryCacheId @68 rva 0x1265d0
- XblHttpCallSetTracing @69 rva 0x126610
- XblInitialize @70 rva 0x3eb0
- XblLeaderboardGetLeaderboardAsync @71 rva 0xf2970
- XblLeaderboardGetLeaderboardResult @72 rva 0xb6dc0
- XblLeaderboardGetLeaderboardResultSize @73 rva 0xb6e10
- XblLeaderboardResultGetNextAsync @74 rva 0xf3280
- XblLeaderboardResultGetNextResult @75 rva 0xf3330
- XblLeaderboardResultGetNextResultSize @76 rva 0xb6e10
- XblMatchmakingCreateMatchTicketAsync @77 rva 0xb64e0
- XblMatchmakingCreateMatchTicketResult @78 rva 0xb6880
- XblMatchmakingDeleteMatchTicketAsync @79 rva 0xb68b0
- XblMatchmakingGetHopperStatisticsAsync @80 rva 0xb6b90
- XblMatchmakingGetHopperStatisticsResult @81 rva 0xb6dc0
- XblMatchmakingGetHopperStatisticsResultSize @82 rva 0xb6e10
- XblMatchmakingGetMatchTicketDetailsAsync @83 rva 0xb6e30
- XblMatchmakingGetMatchTicketDetailsResult @84 rva 0xb6dc0
- XblMatchmakingGetMatchTicketDetailsResultSize @85 rva 0xb6e10
- XblMemGetFunctions @86 rva 0x4020
- XblMemSetFunctions @87 rva 0x4060
- XblMultiplayerActivityDeleteActivityAsync @88 rva 0x127ea0
- XblMultiplayerActivityFlushRecentPlayersAsync @89 rva 0x127fd0
- XblMultiplayerActivityGetActivityAsync @90 rva 0x128100
- XblMultiplayerActivityGetActivityResult @91 rva 0x128270
- XblMultiplayerActivityGetActivityResultSize @92 rva 0xb6e10
- XblMultiplayerActivitySendInvitesAsync @93 rva 0x1282e0
- XblMultiplayerActivitySetActivityAsync @94 rva 0x128630
- XblMultiplayerActivityUpdateRecentPlayers @95 rva 0x1288b0
- XblMultiplayerAddConnectionIdChangedHandler @96 rva 0xab7f0
- XblMultiplayerAddSessionChangedHandler @97 rva 0xab8e0
- XblMultiplayerAddSubscriptionLostHandler @98 rva 0xaba60
- XblMultiplayerClearActivityAsync @99 rva 0xabb50
- XblMultiplayerCreateSearchHandleAsync @100 rva 0x12a740
- XblMultiplayerCreateSearchHandleResult @101 rva 0x12ae50
- XblMultiplayerDeleteSearchHandleAsync @102 rva 0x12aec0
- XblMultiplayerEventArgsFindMatchCompleted @103 rva 0x12be60
- XblMultiplayerEventArgsMember @104 rva 0x12bed0
- XblMultiplayerEventArgsMembers @105 rva 0x12bfe0
- XblMultiplayerEventArgsMembersCount @106 rva 0x12c250
- XblMultiplayerEventArgsPerformQoSMeasurements @107 rva 0x12c300
- XblMultiplayerEventArgsPropertiesJson @108 rva 0x12c390
- XblMultiplayerEventArgsTournamentGameSessionReady @109 rva 0x12c440
- XblMultiplayerEventArgsTournamentRegistrationStateChanged @110 rva 0x7ca50
- XblMultiplayerEventArgsXuid @111 rva 0x12c460
- XblMultiplayerGetActivitiesForSocialGroupAsync @112 rva 0xabd30
- XblMultiplayerGetActivitiesForSocialGroupResult @113 rva 0xac010
- XblMultiplayerGetActivitiesForSocialGroupResultCount @114 rva 0xac050
- XblMultiplayerGetActivitiesForUsersAsync @115 rva 0xac0a0
- XblMultiplayerGetActivitiesForUsersResult @116 rva 0xac2f0
- XblMultiplayerGetActivitiesForUsersResultCount @117 rva 0xac320
- XblMultiplayerGetActivitiesWithPropertiesForSocialGroupAsync @118 rva 0xac340
- XblMultiplayerGetActivitiesWithPropertiesForSocialGroupResult @119 rva 0xac620
- XblMultiplayerGetActivitiesWithPropertiesForSocialGroupResultSize @120 rva 0xac700
- XblMultiplayerGetActivitiesWithPropertiesForUsersAsync @121 rva 0xac730
- XblMultiplayerGetActivitiesWithPropertiesForUsersResult @122 rva 0xac980
- XblMultiplayerGetActivitiesWithPropertiesForUsersResultSize @123 rva 0xac9b0
- XblMultiplayerGetSearchHandlesAsync @124 rva 0x12b0a0
- XblMultiplayerGetSearchHandlesResult @125 rva 0x12b5f0
- XblMultiplayerGetSearchHandlesResultCount @126 rva 0x12b640
- XblMultiplayerGetSessionAsync @127 rva 0xac9d0
- XblMultiplayerGetSessionByHandleAsync @128 rva 0xaca00
- XblMultiplayerGetSessionByHandleResult @129 rva 0xaca30
- XblMultiplayerGetSessionResult @130 rva 0xaca30
- XblMultiplayerManagerAutoFillMembersDuringMatchmaking @131 rva 0x134de0
- XblMultiplayerManagerCancelMatch @132 rva 0x134e30
- XblMultiplayerManagerDoWork @133 rva 0x134e80
- XblMultiplayerManagerEstimatedMatchWaitTime @134 rva 0x134ee0
- XblMultiplayerManagerFindMatch @135 rva 0x134f30
- XblMultiplayerManagerGameSessionActive @136 rva 0x134f80
- XblMultiplayerManagerGameSessionConstants @137 rva 0x134fb0
- XblMultiplayerManagerGameSessionCorrelationId @138 rva 0x135000
- XblMultiplayerManagerGameSessionHost @139 rva 0x135050
- XblMultiplayerManagerGameSessionIsHost @140 rva 0x135080
- XblMultiplayerManagerGameSessionMembers @141 rva 0x1350c0
- XblMultiplayerManagerGameSessionMembersCount @142 rva 0x135100
- XblMultiplayerManagerGameSessionPropertiesJson @143 rva 0x135130
- XblMultiplayerManagerGameSessionSessionReference @144 rva 0x135180
- XblMultiplayerManagerGameSessionSetProperties @145 rva 0x1351d0
- XblMultiplayerManagerGameSessionSetSynchronizedHost @146 rva 0x135210
- XblMultiplayerManagerGameSessionSetSynchronizedProperties @147 rva 0x135250
- XblMultiplayerManagerInitialize @148 rva 0x135290
- XblMultiplayerManagerJoinGame @149 rva 0x1352e0
- XblMultiplayerManagerJoinGameFromLobby @150 rva 0x135340
- XblMultiplayerManagerJoinLobby @151 rva 0x135380
- XblMultiplayerManagerJoinability @152 rva 0x1353d0
- XblMultiplayerManagerLeaveGame @153 rva 0x135420
- XblMultiplayerManagerLobbySessionAddLocalUser @154 rva 0x135450
- XblMultiplayerManagerLobbySessionConstants @155 rva 0x135490
- XblMultiplayerManagerLobbySessionCorrelationId @156 rva 0x1354f0
- XblMultiplayerManagerLobbySessionDeleteLocalMemberProperties @157 rva 0x135530
- XblMultiplayerManagerLobbySessionHost @158 rva 0x135580
- XblMultiplayerManagerLobbySessionInviteFriends @159 rva 0x1355c0
- XblMultiplayerManagerLobbySessionInviteUsers @160 rva 0x135610
- XblMultiplayerManagerLobbySessionIsHost @161 rva 0x135680
- XblMultiplayerManagerLobbySessionLastTournamentTeamResult @162 rva 0x6e8d0
- XblMultiplayerManagerLobbySessionLocalMembers @163 rva 0x1356c0
- XblMultiplayerManagerLobbySessionLocalMembersCount @164 rva 0x135710
- XblMultiplayerManagerLobbySessionMembers @165 rva 0x135740
- XblMultiplayerManagerLobbySessionMembersCount @166 rva 0x135790
- XblMultiplayerManagerLobbySessionPropertiesJson @167 rva 0x1357c0
- XblMultiplayerManagerLobbySessionRemoveLocalUser @168 rva 0x135820
- XblMultiplayerManagerLobbySessionSessionReference @169 rva 0x135860
- XblMultiplayerManagerLobbySessionSetLocalMemberConnectionAddress @170 rva 0x1358a0
- XblMultiplayerManagerLobbySessionSetLocalMemberProperties @171 rva 0x1358f0
- XblMultiplayerManagerLobbySessionSetProperties @172 rva 0x135950
- XblMultiplayerManagerLobbySessionSetSynchronizedHost @173 rva 0x1359a0
- XblMultiplayerManagerLobbySessionSetSynchronizedProperties @174 rva 0x1359f0
- XblMultiplayerManagerMatchStatus @175 rva 0x135a40
- XblMultiplayerManagerMemberAreMembersOnSameDevice @176 rva 0x805d0
- XblMultiplayerManagerSetAutoFillMembersDuringMatchmaking @177 rva 0x135a90
- XblMultiplayerManagerSetJoinability @178 rva 0x135af0
- XblMultiplayerManagerSetQosMeasurements @179 rva 0x135b40
- XblMultiplayerQuerySessionsAsync @180 rva 0xaca60
- XblMultiplayerQuerySessionsResult @181 rva 0xaccc0
- XblMultiplayerQuerySessionsResultCount @182 rva 0xacd00
- XblMultiplayerRemoveConnectionIdChangedHandler @183 rva 0xacd50
- XblMultiplayerRemoveSessionChangedHandler @184 rva 0xace30
- XblMultiplayerRemoveSubscriptionLostHandler @185 rva 0xacf20
- XblMultiplayerSearchHandleCloseHandle @186 rva 0x7c970
- XblMultiplayerSearchHandleDuplicateHandle @187 rva 0x7e170
- XblMultiplayerSearchHandleGetCreationTime @188 rva 0x12b690
- XblMultiplayerSearchHandleGetCustomSessionPropertiesJson @189 rva 0x12b6d0
- XblMultiplayerSearchHandleGetId @190 rva 0x12b720
- XblMultiplayerSearchHandleGetJoinRestriction @191 rva 0x12b760
- XblMultiplayerSearchHandleGetMemberCounts @192 rva 0x12b790
- XblMultiplayerSearchHandleGetNumberAttributes @193 rva 0x12b7f0
- XblMultiplayerSearchHandleGetSessionClosed @194 rva 0x12b870
- XblMultiplayerSearchHandleGetSessionOwnerXuids @195 rva 0x12b8a0
- XblMultiplayerSearchHandleGetSessionReference @196 rva 0x12b910
- XblMultiplayerSearchHandleGetStringAttributes @197 rva 0x12b9d0
- XblMultiplayerSearchHandleGetTags @198 rva 0x12ba60
- XblMultiplayerSearchHandleGetVisibility @199 rva 0x12baf0
- XblMultiplayerSendInvitesAsync @200 rva 0xad000

## Portability

- category: **E** (ExternalService)
- rationale: talks to Microsoft/Xbox/PlayFab online services; needs official API access
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
