# PlayFabMultiplayerGDK.dll

## Identity

- path: `./Minecraft26.63GDK/PlayFabMultiplayerGDK.dll`
- size: 1823776 bytes
- sha256: `c965c06d8d83991e3476df0567b0bae6676791ea6c7cb45cfb445979066462ba`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0xa0ad0
- alignment: section 0x1000, file 0x200
- timestamp: 1774376698
- TLS: true
- x64 exception-directory functions: 5358
- relocation blocks (approx): 325

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x141e7c | 0x400 | 0x142000 | XR |
| .rdata | 0x143000 | 0x60b82 | 0x142400 | 0x60c00 | R |
| .data | 0x1a4000 | 0x83f8 | 0x1a3000 | 0x6a00 | RW |
| .pdata | 0x1ad000 | 0xfb28 | 0x1a9a00 | 0xfc00 | R |
| .xbld | 0x1bd000 | 0xdc | 0x1b9600 | 0x200 | RW |
| .rsrc | 0x1be000 | 0x5a8 | 0x1b9800 | 0x600 | R |
| .reloc | 0x1bf000 | 0xcb4 | 0x1b9e00 | 0xe00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 47 | no |
| ADVAPI32.dll | 10 | no |
| api-ms-win-core-psm-appnotify-l1-1-0.dll | 2 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 3 | no |
| api-ms-win-core-registry-l1-1-0.dll | 3 | no |
| api-ms-win-core-registry-l2-1-0.dll | 1 | no |
| VCRUNTIME140.dll | 18 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 16 | no |
| api-ms-win-crt-math-l1-1-0.dll | 5 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 5 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 4 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 8 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |
| MSVCP140.dll | 73 | no |
| ole32.dll | 3 | no |
| CRYPT32.dll | 4 | no |
| WINHTTP.dll | 15 | no |
| api-ms-win-core-synch-l1-1-0.dll | 6 | no |
| api-ms-win-core-synch-l1-2-1.dll | 1 | no |
| api-ms-win-crt-time-l1-1-0.dll | 3 | no |

## Exports

- PFLobbyAddMemberWithEntityHandle @1 rva 0x18bc0
- PFLobbyLeaveWithEntityHandle @2 rva 0x18d10
- PFLobbyPostUpdateWithEntityHandle @3 rva 0x18e30
- PFLobbySendInviteWithEntityHandle @4 rva 0x18f70
- PFMultiplayerClaimServerLobbyWithEntityHandle @5 rva 0x190a0
- PFMultiplayerConnectToLobbyWithEntityHandle @6 rva 0x191e0
- PFMultiplayerCreateAndClaimServerLobbyWithEntityHandle @7 rva 0x19320
- PFMultiplayerCreateAndJoinLobbyWithEntityHandle @8 rva 0x19460
- PFMultiplayerCreateMatchmakingTicketWithEntityHandles @9 rva 0x195b0
- PFMultiplayerCreateServerBackfillTicketWithEntityHandle @10 rva 0x19710
- PFMultiplayerFindLobbiesWithEntityHandle @11 rva 0x19850
- PFMultiplayerJoinArrangedLobbyWithEntityHandle @12 rva 0x19980
- PFMultiplayerJoinLobbyAsServerWithEntityHandle @13 rva 0x19ad0
- PFMultiplayerJoinLobbyWithEntityHandle @14 rva 0x19c20
- PFMultiplayerJoinMatchmakingTicketFromIdWithEntityHandles @15 rva 0x19d70
- PFMultiplayerStartListeningForLobbyInvitesWithEntityHandle @16 rva 0x19ee0
- PFMultiplayerStopListeningForLobbyInvitesWithEntityHandle @17 rva 0x19ff0
- PFLobbyAddMember @18 rva 0x1a110
- PFLobbyForceRemoveMember @19 rva 0x1a470
- PFLobbyGetAccessPolicy @20 rva 0x1a660
- PFLobbyGetConnectionString @21 rva 0x1a7f0
- PFLobbyGetCustomContext @22 rva 0x1a980
- PFLobbyGetLobbyId @23 rva 0x1ab40
- PFLobbyGetLobbyProperty @24 rva 0x1acd0
- PFLobbyGetLobbyPropertyKeys @25 rva 0x1ae90
- PFLobbyGetMaxMemberCount @26 rva 0x1b060
- PFLobbyGetMemberConnectionStatus @27 rva 0x1b1f0
- PFLobbyGetMemberProperty @28 rva 0x1b3c0
- PFLobbyGetMemberPropertyKeys @29 rva 0x1b5a0
- PFLobbyGetMembers @30 rva 0x1b780
- PFLobbyGetMembershipLock @31 rva 0x1b910
- PFLobbyGetOwner @32 rva 0x1baa0
- PFLobbyGetOwnerMigrationPolicy @33 rva 0x1bc30
- PFLobbyGetRestrictInvitesToLobbyOwner @34 rva 0x1bdc0
- PFLobbyGetSearchProperty @35 rva 0x1bf40
- PFLobbyGetSearchPropertyKeys @36 rva 0x1c100
- PFLobbyGetServer @37 rva 0x1c2d0
- PFLobbyGetServerConnectionStatus @38 rva 0x1c460
- PFLobbyGetServerProperty @39 rva 0x1c5f0
- PFLobbyGetServerPropertyKeys @40 rva 0x1c780
- PFLobbyLeave @41 rva 0x1c910
- PFLobbyPostUpdate @42 rva 0x1cbd0
- PFLobbySendInvite @43 rva 0x1ce50
- PFLobbyServerDeleteLobby @44 rva 0x1d0e0
- PFLobbyServerLeaveAsServer @45 rva 0x1d260
- PFLobbyServerPostUpdate @46 rva 0x1d3e0
- PFLobbyServerPostUpdateAsServer @47 rva 0x1d560
- PFLobbySetCustomContext @48 rva 0x1d6e0
- PFMatchmakingTicketCancel @49 rva 0x1d8a0
- PFMatchmakingTicketGetCustomContext @50 rva 0x1da20
- PFMatchmakingTicketGetMatch @51 rva 0x1dbe0
- PFMatchmakingTicketGetStatus @52 rva 0x1dd70
- PFMatchmakingTicketGetTicketId @53 rva 0x1df30
- PFMatchmakingTicketSetCustomContext @54 rva 0x1e100
- PFMultiplayerClaimServerLobby @55 rva 0x1e2c0
- PFMultiplayerConnectToLobby @56 rva 0x1e6a0
- PFMultiplayerCreateAndClaimServerLobby @57 rva 0x1ea80
- PFMultiplayerCreateAndJoinLobby @58 rva 0x1ee60
- PFMultiplayerCreateMatchmakingTicket @59 rva 0x1f260
- PFMultiplayerCreateServerBackfillTicket @60 rva 0x1f760
- PFMultiplayerDestroyMatchmakingTicket @61 rva 0x1fa70
- PFMultiplayerFindLobbies @62 rva 0x1fca0
- PFMultiplayerFinishProcessingLobbyStateChanges @63 rva 0x1ff90
- PFMultiplayerFinishProcessingMatchmakingStateChanges @64 rva 0x201d0
- PFMultiplayerGetErrorMessage @65 rva 0x20410
- PFMultiplayerGetLobbyInviteListenerStatus @66 rva 0x20ab0
- PFMultiplayerInitialize @67 rva 0x20d60
- PFMultiplayerJoinArrangedLobby @68 rva 0x20ef0
- PFMultiplayerJoinLobby @69 rva 0x212f0
- PFMultiplayerJoinLobbyAsServer @70 rva 0x216f0
- PFMultiplayerJoinMatchmakingTicketFromId @71 rva 0x21af0
- PFMultiplayerSetEntityToken @72 rva 0x22020
- PFMultiplayerSetMemoryCallbacks @73 rva 0x22290
- PFMultiplayerSetThreadAffinityMask @74 rva 0x22370
- PFMultiplayerStartListeningForLobbyInvites @75 rva 0x22480
- PFMultiplayerStartProcessingLobbyStateChanges @76 rva 0x22750
- PFMultiplayerStartProcessingMatchmakingStateChanges @77 rva 0x22960
- PFMultiplayerStopListeningForLobbyInvites @78 rva 0x22b70
- PFMultiplayerUninitialize @79 rva 0x22db0

## Portability

- category: **E** (ExternalService)
- rationale: talks to Microsoft/Xbox/PlayFab online services; needs official API access
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
