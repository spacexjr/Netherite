# fmod.dll

## Identity

- path: `./Minecraft26.63GDK/fmod.dll`
- size: 1767424 bytes
- sha256: `32baeef49dcdb8ca530dd63a216db79bf9bb9ac708b6b47e5c3f4787f3b52d1d`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x13d9dc
- alignment: section 0x1000, file 0x200
- timestamp: 1785217847
- TLS: true
- x64 exception-directory functions: 3334
- relocation blocks (approx): 400

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x141aae | 0x400 | 0x141c00 | XR |
| .rdata | 0x143000 | 0x5153e | 0x142000 | 0x51600 | R |
| .data | 0x195000 | 0x4a788 | 0x193600 | 0xc800 | RW |
| .pdata | 0x1e0000 | 0x9c48 | 0x19fe00 | 0x9e00 | R |
| _RDATA | 0x1ea000 | 0x4910 | 0x1a9c00 | 0x4a00 | R |
| .rsrc | 0x1ef000 | 0x1e0 | 0x1ae600 | 0x200 | R |
| .reloc | 0x1f0000 | 0xfa4 | 0x1ae800 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| WS2_32.dll | 21 | no |
| ole32.dll | 6 | no |
| KERNEL32.dll | 51 | no |
| VCRUNTIME140_1.dll | 1 | no |
| VCRUNTIME140.dll | 11 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 3 | no |
| api-ms-win-crt-math-l1-1-0.dll | 12 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 12 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-crt-convert-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- ?addDSP@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAVDSP@2@@Z @1 rva 0x2fae0
- ?addFadePoint@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@_KM@Z @2 rva 0x2f0e0
- ?addGroup@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAV12@_NPEAPEAVDSPConnection@2@@Z @3 rva 0x38410
- ?addInput@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAV12@PEAPEAVDSPConnection@2@W4FMOD_DSPCONNECTION_TYPE@@@Z @4 rva 0x784d0
- ?addPolygon@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@MM_NHPEBUFMOD_VECTOR@@PEAH@Z @5 rva 0xdac70
- ?addSyncPoint@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@IIPEBDPEAPEAUFMOD_SYNCPOINT@@@Z @6 rva 0xf15b0
- ?attachChannelGroupToPort@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_PORT_TYPE@@_KPEAVChannelGroup@2@_N@Z @7 rva 0x100fc0
- ?attachFileSystem@System@FMOD@@QEAA?AW4FMOD_RESULT@@P6A?AW43@PEBDPEAIPEAPEAXPEAX@ZP6A?AW43@33@ZP6A?AW43@33I13@ZP6A?AW43@3I3@Z@Z @8 rva 0xfada0
- ?close@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ @9 rva 0xfd5d0
- ?createChannelGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDPEAPEAVChannelGroup@2@@Z @10 rva 0x100020
- ?createClientProfile@SystemI@FMOD@@QEAA?AW4FMOD_RESULT@@XZ @11 rva 0x106800
- ?createDSP@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBUFMOD_DSP_DESCRIPTION@@PEAPEAVDSP@2@@Z @12 rva 0xffc10
- ?createDSPByPlugin@System@FMOD@@QEAA?AW4FMOD_RESULT@@IPEAPEAVDSP@2@@Z @13 rva 0xfc980
- ?createDSPByType@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_DSP_TYPE@@PEAPEAVDSP@2@@Z @14 rva 0xffe20
- ?createDiskFile@SystemI@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVFile@2@PEA_N@Z @15 rva 0x120a10
- ?createGeometry@System@FMOD@@QEAA?AW4FMOD_RESULT@@HHPEAPEAVGeometry@2@@Z @16 rva 0x102820
- ?createMemoryFile@SystemI@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVFile@2@@Z @17 rva 0x120940
- ?createReverb3D@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVReverb3D@2@@Z @18 rva 0x1003d0
- ?createSound@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDIPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVSound@2@@Z @19 rva 0xff950
- ?createSoundGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDPEAPEAVSoundGroup@2@@Z @20 rva 0x100200
- ?createStream@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDIPEAUFMOD_CREATESOUNDEXINFO@@PEAPEAVSound@2@@Z @21 rva 0xffab0
- ?deleteSyncPoint@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_SYNCPOINT@@@Z @22 rva 0xf1770
- ?detachChannelGroupFromPort@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAVChannelGroup@2@@Z @23 rva 0x101240
- ?disconnectAll@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@_N0@Z @24 rva 0x78940
- ?disconnectFrom@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAV12@PEAVDSPConnection@2@@Z @25 rva 0x78750
- ?get3DAttributes@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_VECTOR@@0@Z @26 rva 0x30750
- ?get3DAttributes@Reverb3D@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_VECTOR@@PEAM1@Z @27 rva 0xeccb0
- ?get3DConeOrientation@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_VECTOR@@@Z @28 rva 0x31260
- ?get3DConeSettings@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM00@Z @29 rva 0x30ee0
- ?get3DConeSettings@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM00@Z @30 rva 0xef890
- ?get3DCustomRolloff@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAUFMOD_VECTOR@@PEAH@Z @31 rva 0x315d0
- ?get3DCustomRolloff@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAUFMOD_VECTOR@@PEAH@Z @32 rva 0xefb70
- ?get3DDistanceFilter@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_NPEAM1@Z @33 rva 0x32720
- ?get3DDopplerLevel@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @34 rva 0x323b0
- ?get3DLevel@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @35 rva 0x32010
- ?get3DListenerAttributes@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAUFMOD_VECTOR@@000@Z @36 rva 0xfe750
- ?get3DMinMaxDistance@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM0@Z @37 rva 0x30b90
- ?get3DMinMaxDistance@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM0@Z @38 rva 0xef590
- ?get3DNumListeners@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @39 rva 0xfe420
- ?get3DOcclusion@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM0@Z @40 rva 0x31900
- ?get3DSettings@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM00@Z @41 rva 0xfe110
- ?get3DSpread@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @42 rva 0x31c70
- ?getActive@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @43 rva 0x792b0
- ?getActive@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @44 rva 0xdb070
- ?getActive@Reverb3D@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @45 rva 0xed0f0
- ?getAdvancedSettings@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_ADVANCEDSETTINGS@@@Z @46 rva 0xfb0a0
- ?getAudibility@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @47 rva 0x2c9a0
- ?getBypass@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @48 rva 0x795f0
- ?getCPUUsage@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI0@Z @49 rva 0x7c600
- ?getCPUUsage@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_CPU_USAGE@@@Z @50 rva 0xff6a0
- ?getChannel@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAVChannel@2@@Z @51 rva 0x38e70
- ?getChannel@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAVChannel@2@@Z @52 rva 0x100940
- ?getChannelFormat@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAIPEAHPEAW4FMOD_SPEAKERMODE@@@Z @53 rva 0x79c80
- ?getChannelGroup@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVChannelGroup@2@@Z @54 rva 0x2a170
- ?getChannelsPlaying@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH0@Z @55 rva 0xff580
- ?getCurrentSound@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSound@2@@Z @56 rva 0x2a9f0
- ?getDSP@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAVDSP@2@@Z @57 rva 0x2f8c0
- ?getDSPBufferSize@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAIPEAH@Z @58 rva 0xfa940
- ?getDSPClock@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_K0@Z @59 rva 0x2ea30
- ?getDSPIndex@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAVDSP@2@PEAH@Z @60 rva 0x30280
- ?getDSPInfoByPlugin@System@FMOD@@QEAA?AW4FMOD_RESULT@@IPEAPEBUFMOD_DSP_DESCRIPTION@@@Z @61 rva 0xfcbe0
- ?getDSPInfoByType@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_DSP_TYPE@@PEAPEBUFMOD_DSP_DESCRIPTION@@@Z @62 rva 0x100ac0
- ?getDataParameterIndex@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAH@Z @63 rva 0x7b470
- ?getDefaultMixMatrix@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_SPEAKERMODE@@0PEAMH@Z @64 rva 0xff030
- ?getDefaults@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAMPEAH@Z @65 rva 0xef1f0
- ?getDelay@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_K0PEA_N@Z @66 rva 0x2ef20
- ?getDriver@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @67 rva 0xf9ed0
- ?getDriverInfo@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEADHPEAUFMOD_GUID@@PEAHPEAW4FMOD_SPEAKERMODE@@2@Z @68 rva 0xf9b30
- ?getFadePoints@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAIPEA_KPEAM@Z @69 rva 0x2f650
- ?getFileUsage@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_J00@Z @70 rva 0xff820
- ?getFormat@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_SOUND_TYPE@@PEAW4FMOD_SOUND_FORMAT@@PEAH2@Z @71 rva 0xf0190
- ?getFrequency@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @72 rva 0x2a590
- ?getGeometryOcclusion@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBUFMOD_VECTOR@@0PEAM1@Z @73 rva 0x103110
- ?getGeometrySettings@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @74 rva 0x102c00
- ?getGlobals@FMOD@@YAXPEAPEAVGlobal@1@@Z @75 rva 0xde160
- ?getGroup@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAV12@@Z @76 rva 0x387a0
- ?getIdle@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @77 rva 0x7bba0
- ?getIndex@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @78 rva 0x2ac00
- ?getInfo@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEADPEAIPEAH22@Z @79 rva 0x7b8d0
- ?getInput@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAV12@PEAPEAVDSPConnection@2@@Z @80 rva 0x78e30
- ?getInput@DSPConnection@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVDSP@2@@Z @81 rva 0x8b400
- ?getLength@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAII@Z @82 rva 0xf0000
- ?getLoopCount@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @83 rva 0x2b030
- ?getLoopCount@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @84 rva 0xf1dc0
- ?getLoopPoints@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAII0I@Z @85 rva 0x2b470
- ?getLoopPoints@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAII0I@Z @86 rva 0xf20c0
- ?getLowPassGain@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @87 rva 0x2d780
- ?getMasterChannelGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVChannelGroup@2@@Z @88 rva 0x100d00
- ?getMasterSoundGroup@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSoundGroup@2@@Z @89 rva 0x100e40
- ?getMaxAudible@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @90 rva 0xf4060
- ?getMaxAudibleBehavior@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_SOUNDGROUP_BEHAVIOR@@@Z @91 rva 0xf43a0
- ?getMaxPolygons@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH0@Z @92 rva 0xdaca0
- ?getMeteringEnabled@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N0@Z @93 rva 0x7c0e0
- ?getMeteringInfo@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_DSP_METERING_INFO@@0@Z @94 rva 0x7c410
- ?getMix@DSPConnection@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @95 rva 0x8b880
- ?getMixMatrix@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAMPEAH1H@Z @96 rva 0x2e880
- ?getMixMatrix@DSPConnection@FMOD@@QEAA?AW4FMOD_RESULT@@PEAMPEAH1H@Z @97 rva 0x8bb80
- ?getMode@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z @98 rva 0x2daf0
- ?getMode@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z @99 rva 0xf1ac0
- ?getMusicChannelVolume@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAM@Z @100 rva 0xf25d0
- ?getMusicNumChannels@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @101 rva 0xf2270
- ?getMusicSpeed@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @102 rva 0xf2950
- ?getMute@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @103 rva 0x2d0a0
- ?getMuteFadeSpeed@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @104 rva 0xf4690
- ?getName@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEADH@Z @105 rva 0x38b50
- ?getName@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEADH@Z @106 rva 0xefe70
- ?getName@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEADH@Z @107 rva 0xf4d80
- ?getNestedPlugin@System@FMOD@@QEAA?AW4FMOD_RESULT@@IHPEAI@Z @108 rva 0xfbc00
- ?getNetworkProxy@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEADH@Z @109 rva 0x103440
- ?getNetworkTimeout@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @110 rva 0x103730
- ?getNumChannels@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @111 rva 0x38ce0
- ?getNumDSPs@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @112 rva 0x2fea0
- ?getNumDrivers@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @113 rva 0xf99b0
- ?getNumGroups@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @114 rva 0x38600
- ?getNumInputs@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @115 rva 0x78ab0
- ?getNumNestedPlugins@System@FMOD@@QEAA?AW4FMOD_RESULT@@IPEAH@Z @116 rva 0xfb930
- ?getNumOutputs@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @117 rva 0x78ca0
- ?getNumParameters@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @118 rva 0x7b120
- ?getNumPlaying@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @119 rva 0xf5290
- ?getNumPlugins@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_PLUGINTYPE@@PEAH@Z @120 rva 0xfbe40
- ?getNumPolygons@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @121 rva 0xdac80
- ?getNumSounds@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @122 rva 0xf4ef0
- ?getNumSubSounds@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @123 rva 0xf02e0
- ?getNumSyncPoints@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @124 rva 0xf1000
- ?getNumTags@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH0@Z @125 rva 0xf0430
- ?getOpenState@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_OPENSTATE@@PEAIPEA_N2@Z @126 rva 0xf0850
- ?getOutput@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAV12@PEAPEAVDSPConnection@2@@Z @127 rva 0x78fb0
- ?getOutput@DSPConnection@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVDSP@2@@Z @128 rva 0x8b570
- ?getOutput@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_OUTPUTTYPE@@@Z @129 rva 0xf9840
- ?getOutputByPlugin@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z @130 rva 0xfc7f0
- ?getOutputChannelFormat@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@IHW4FMOD_SPEAKERMODE@@PEAIPEAHPEAW44@@Z @131 rva 0x79e10
- ?getOutputHandle@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @132 rva 0xff3f0
- ?getParameterBool@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEA_NPEADH@Z @133 rva 0x7ae10
- ?getParameterData@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAXPEAIPEADH@Z @134 rva 0x7afe0
- ?getParameterFloat@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAMPEADH@Z @135 rva 0x7aa60
- ?getParameterInfo@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAUFMOD_DSP_PARAMETER_DESC@@@Z @136 rva 0x7b270
- ?getParameterInt@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAHPEADH@Z @137 rva 0x7ac40
- ?getParentGroup@ChannelGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAV12@@Z @138 rva 0x389e0
- ?getPaused@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @139 rva 0x2c0c0
- ?getPitch@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @140 rva 0x2cd40
- ?getPluginHandle@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_PLUGINTYPE@@HPEAI@Z @141 rva 0xfc110
- ?getPluginInfo@System@FMOD@@QEAA?AW4FMOD_RESULT@@IPEAW4FMOD_PLUGINTYPE@@PEADHPEAI@Z @142 rva 0xfc370
- ?getPolygonAttributes@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAM0PEA_N@Z @143 rva 0xdb010
- ?getPolygonNumVertices@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAH@Z @144 rva 0xdacd0
- ?getPolygonVertex@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@HHPEAUFMOD_VECTOR@@@Z @145 rva 0xdae90
- ?getPosition@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAII@Z @146 rva 0x29d80
- ?getPosition@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_VECTOR@@@Z @147 rva 0xdb0f0
- ?getPriority@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @148 rva 0x29980
- ?getProperties@Reverb3D@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_REVERB_PROPERTIES@@@Z @149 rva 0xeced0
- ?getRecordDriverInfo@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEADHPEAUFMOD_GUID@@PEAHPEAW4FMOD_SPEAKERMODE@@2PEAI@Z @150 rva 0x101b50
- ?getRecordNumDrivers@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH0@Z @151 rva 0x1019d0
- ?getRecordPosition@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAI@Z @152 rva 0x101df0
- ?getReverbProperties@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAM@Z @153 rva 0x2d410
- ?getReverbProperties@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAUFMOD_REVERB_PROPERTIES@@@Z @154 rva 0x1015b0
- ?getRotation@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_VECTOR@@0@Z @155 rva 0xdb0a0
- ?getScale@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_VECTOR@@@Z @156 rva 0xdb130
- ?getSoftwareChannels@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAH@Z @157 rva 0xfa1f0
- ?getSoftwareFormat@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAHPEAW4FMOD_SPEAKERMODE@@0@Z @158 rva 0xfa560
- ?getSound@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAVSound@2@@Z @159 rva 0xf50c0
- ?getSoundGroup@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSoundGroup@2@@Z @160 rva 0xf0ec0
- ?getSpeakerModeChannels@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_SPEAKERMODE@@PEAH@Z @161 rva 0xfeea0
- ?getSpeakerPosition@System@FMOD@@QEAA?AW4FMOD_RESULT@@W4FMOD_SPEAKER@@PEAM1PEA_N@Z @162 rva 0xfda20
- ?getStreamBufferSize@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI0@Z @163 rva 0xfdd90
- ?getSubSound@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAV12@@Z @164 rva 0xefcb0
- ?getSubSoundParent@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAV12@@Z @165 rva 0xefe40
- ?getSyncPoint@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@HPEAPEAUFMOD_SYNCPOINT@@@Z @166 rva 0xf11b0
- ?getSyncPointInfo@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAUFMOD_SYNCPOINT@@PEADHPEAII@Z @167 rva 0xf13e0
- ?getSystemObject@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSystem@2@@Z @168 rva 0x2bc60
- ?getSystemObject@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSystem@2@@Z @169 rva 0x783b0
- ?getSystemObject@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSystem@2@@Z @170 rva 0xeeac0
- ?getSystemObject@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAVSystem@2@@Z @171 rva 0xf3d90
- ?getTag@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDHPEAUFMOD_TAG@@@Z @172 rva 0xf05c0
- ?getType@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_DSP_TYPE@@@Z @173 rva 0x7ba20
- ?getType@DSPConnection@FMOD@@QEAA?AW4FMOD_RESULT@@PEAW4FMOD_DSPCONNECTION_TYPE@@@Z @174 rva 0x8bcf0
- ?getUserData@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @175 rva 0x32a50
- ?getUserData@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @176 rva 0x7be50
- ?getUserData@DSPConnection@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @177 rva 0x8bfc0
- ?getUserData@Geometry@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @178 rva 0xdb1f0
- ?getUserData@GeometryI@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @179 rva 0xdd790
- ?getUserData@Reverb3D@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @180 rva 0xed330
- ?getUserData@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @181 rva 0xf2c40
- ?getUserData@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @182 rva 0xf5560
- ?getUserData@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @183 rva 0x1039e0
- ?getUserDataInternal@SoundI@FMOD@@QEAA?AW4FMOD_RESULT@@PEAPEAX@Z @184 rva 0xf8820
- ?getVersion@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAI@Z @185 rva 0xff260
- ?getVolume@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @186 rva 0x2c470
- ?getVolume@SoundGroup@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM@Z @187 rva 0xf4a90
- ?getVolumeRamp@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @188 rva 0x2c7d0
- ?getWetDryMix@DSP@FMOD@@QEAA?AW4FMOD_RESULT@@PEAM00@Z @189 rva 0x79930
- ?init@System@FMOD@@QEAA?AW4FMOD_RESULT@@HIPEAX@Z @190 rva 0xfd490
- ?isPlaying@ChannelControl@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @191 rva 0x2de50
- ?isRecording@System@FMOD@@QEAA?AW4FMOD_RESULT@@HPEA_N@Z @192 rva 0x1025b0
- ?isVirtual@Channel@FMOD@@QEAA?AW4FMOD_RESULT@@PEA_N@Z @193 rva 0x2a7c0
- ?loadGeometry@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBXHPEAPEAVGeometry@2@@Z @194 rva 0x102d90
- ?loadPlugin@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEBDPEAII@Z @195 rva 0xfb610
- ?lock@Sound@FMOD@@QEAA?AW4FMOD_RESULT@@IIPEAPEAX0PEAI1@Z @196 rva 0xeebe0
- ?lockDSP@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ @197 rva 0x1017b0
- ?mixerResume@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ @198 rva 0xfec70
- ?mixerSuspend@System@FMOD@@QEAA?AW4FMOD_RESULT@@XZ @199 rva 0xfea50
- ?playDSP@System@FMOD@@QEAA?AW4FMOD_RESULT@@PEAVDSP@2@PEAVChannelGroup@2@_NPEAPEAVChannel@2@@Z @200 rva 0x1007c0

## Portability

- category: **C** (NativeCpp)
- rationale: third-party C++ audio engine; decide between port and native reimplementation
- priority: 20

## Status

- analysis: parsed
- implementation: not started
- validation: none
