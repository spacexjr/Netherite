# v8_libplatform.dll

## Identity

- path: `./Minecraft26.63GDK/v8_libplatform.dll`
- size: 200144 bytes
- sha256: `1fc8b3a07bdd0f3f9e8795b014d9445a0354c61eaaa7e14fb50b61410e1d9fae`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x180000000
- entry point RVA: 0x1090
- alignment: section 0x1000, file 0x200
- timestamp: 1742556368
- TLS: false
- x64 exception-directory functions: 541
- relocation blocks (approx): 48

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1d024 | 0x400 | 0x1d200 | XR |
| .rdata | 0x1f000 | 0xac68 | 0x1d600 | 0xae00 | R |
| .data | 0x2a000 | 0x1449 | 0x28400 | 0xc00 | RW |
| .pdata | 0x2c000 | 0x1d10 | 0x29000 | 0x1e00 | R |
| .idata | 0x2e000 | 0x2c0d | 0x2ae00 | 0x2e00 | R |
| .gfids | 0x31000 | 0xb28 | 0x2dc00 | 0xc00 | R |
| .00cfg | 0x32000 | 0x151 | 0x2e800 | 0x200 | R |
| .reloc | 0x33000 | 0x4a6 | 0x2ea00 | 0x600 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 3 | no |
| KERNEL32.dll | 21 | no |
| v8_libbase.dll | 46 | no |
| MSVCP140.dll | 38 | no |
| VCRUNTIME140.dll | 13 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 14 | no |
| api-ms-win-crt-math-l1-1-0.dll | 2 | no |
| api-ms-win-crt-string-l1-1-0.dll | 1 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 3 | no |

## Exports

- ??0?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@IEAA@AEBV01@@Z @1 rva 0x22d0
- ??0?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@IEAA@XZ @2 rva 0x25f0
- ??0DefaultForegroundTaskRunner@platform@v8@@QEAA@W4IdleTaskSupport@12@P6ANXZ@Z @3 rva 0x1f30
- ??0DefaultJobHandle@platform@v8@@QEAA@V?$shared_ptr@VDefaultJobState@platform@v8@@@std@@@Z @4 rva 0x32e0
- ??0DefaultJobState@platform@v8@@QEAA@PEAVPlatform@2@V?$unique_ptr@VJobTask@v8@@U?$default_delete@VJobTask@v8@@@std@@@std@@W4TaskPriority@2@_K@Z @5 rva 0x32c0
- ??0DefaultPlatform@platform@v8@@QEAA@HW4IdleTaskSupport@12@V?$unique_ptr@VTracingController@v8@@U?$default_delete@VTracingController@v8@@@std@@@std@@@Z @6 rva 0x27e0
- ??0DefaultWorkerThreadsTaskRunner@platform@v8@@QEAA@IP6ANXZ@Z @7 rva 0x14d0
- ??0DelayedTaskQueue@platform@v8@@QEAA@P6ANXZ@Z @8 rva 0x19d0
- ??0Recorder@tracing@platform@v8@@QEAA@XZ @9 rva 0x1fa0
- ??0TaskQueue@platform@v8@@QEAA@XZ @10 rva 0x1710
- ??0TraceBuffer@tracing@platform@v8@@QEAA@XZ @11 rva 0x2d90
- ??0TraceBufferChunk@tracing@platform@v8@@QEAA@I@Z @12 rva 0x1cb0
- ??0TraceConfig@tracing@platform@v8@@QEAA@XZ @13 rva 0x1460
- ??0TraceData@tracing@platform@v8@@QEAA@$$QEAV0123@@Z @14 rva 0x2460
- ??0TraceData@tracing@platform@v8@@QEAA@XZ @15 rva 0x1aa0
- ??0TraceObject@tracing@platform@v8@@QEAA@XZ @16 rva 0x2f90
- ??0TraceWriter@tracing@platform@v8@@QEAA@XZ @17 rva 0x1590
- ??0TracingController@tracing@platform@v8@@QEAA@XZ @18 rva 0x1730
- ??0WorkerThread@platform@v8@@QEAA@PEAVTaskQueue@12@@Z @19 rva 0x1690
- ??1?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@IEAA@XZ @20 rva 0x11b0
- ??1DefaultForegroundTaskRunner@platform@v8@@UEAA@XZ @21 rva 0x2d80
- ??1DefaultJobHandle@platform@v8@@UEAA@XZ @22 rva 0x2230
- ??1DefaultJobState@platform@v8@@UEAA@XZ @23 rva 0x1b20
- ??1DefaultPlatform@platform@v8@@UEAA@XZ @24 rva 0x1420
- ??1DefaultWorkerThreadsTaskRunner@platform@v8@@UEAA@XZ @25 rva 0x31c0
- ??1DelayedTaskQueue@platform@v8@@QEAA@XZ @26 rva 0x16c0
- ??1Recorder@tracing@platform@v8@@QEAA@XZ @27 rva 0x2e40
- ??1TaskQueue@platform@v8@@QEAA@XZ @28 rva 0x2e80
- ??1TraceBuffer@tracing@platform@v8@@UEAA@XZ @29 rva 0x1750
- ??1TraceBufferChunk@tracing@platform@v8@@QEAA@XZ @30 rva 0x13b0
- ??1TraceConfig@tracing@platform@v8@@QEAA@XZ @31 rva 0x1f00
- ??1TraceData@tracing@platform@v8@@QEAA@XZ @32 rva 0x1830
- ??1TraceObject@tracing@platform@v8@@QEAA@XZ @33 rva 0x20e0
- ??1TraceWriter@tracing@platform@v8@@UEAA@XZ @34 rva 0x3170
- ??1TracingController@tracing@platform@v8@@UEAA@XZ @35 rva 0x2810
- ??1WorkerThread@platform@v8@@UEAA@XZ @36 rva 0x1260
- ??4?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@IEAAAEAV01@AEBV01@@Z @37 rva 0x1a60
- ??4Recorder@tracing@platform@v8@@QEAAAEAV0123@AEBV0123@@Z @38 rva 0x28a0
- ??4TraceData@tracing@platform@v8@@QEAAAEAV0123@$$QEAV0123@@Z @39 rva 0x2480
- ??_7DefaultForegroundTaskRunner@platform@v8@@6B@ @40 rva 0x1f9e8
- ??_7DefaultJobHandle@platform@v8@@6B@ @41 rva 0x1fbf8
- ??_7DefaultJobState@platform@v8@@6B@ @42 rva 0x1fbe8
- ??_7DefaultPlatform@platform@v8@@6B@ @43 rva 0x1fd30
- ??_7DefaultWorkerThreadsTaskRunner@platform@v8@@6B@ @44 rva 0x1fee8
- ??_7TraceBuffer@tracing@platform@v8@@6B@ @45 rva 0x1f9c0
- ??_7TraceWriter@tracing@platform@v8@@6B@ @46 rva 0x1f998
- ??_7TracingController@tracing@platform@v8@@6B@ @47 rva 0x203a0
- ??_7WorkerThread@platform@v8@@6B@ @48 rva 0x20448
- ??_FDefaultPlatform@platform@v8@@QEAAXXZ @49 rva 0x2530
- ?AcquireTaskId@DefaultJobState@platform@v8@@QEAAEXZ @50 rva 0x1a00
- ?AddEvent@Recorder@tracing@platform@v8@@QEAAXPEAVTraceObject@234@@Z @51 rva 0x1570
- ?AddIncludedCategory@TraceConfig@tracing@platform@v8@@QEAAXPEBD@Z @52 rva 0x2870
- ?AddTraceEvent@TraceBufferChunk@tracing@platform@v8@@QEAAPEAVTraceObject@234@PEA_K@Z @53 rva 0x2a00
- ?AddTraceEvent@TracingController@tracing@platform@v8@@UEAA_KDPEBEPEBD1_K2HPEAPEBD0PEB_KPEAV?$unique_ptr@VConvertableToTraceFormat@v8@@U?$default_delete@VConvertableToTraceFormat@v8@@@std@@@std@@I@Z @54 rva 0x2cb0
- ?AddTraceEventWithTimestamp@TracingController@tracing@platform@v8@@UEAA_KDPEBEPEBD1_K2HPEAPEBD0PEB_KPEAV?$unique_ptr@VConvertableToTraceFormat@v8@@U?$default_delete@VConvertableToTraceFormat@v8@@@std@@@std@@I_J@Z @55 rva 0x1f40
- ?AddTraceStateObserver@TracingController@tracing@platform@v8@@UEAAXPEAVTraceStateObserver@14@@Z @56 rva 0x1530
- ?Append@DelayedTaskQueue@platform@v8@@QEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @57 rva 0x3010
- ?Append@TaskQueue@platform@v8@@QEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @58 rva 0x2f10
- ?AppendDelayed@DelayedTaskQueue@platform@v8@@QEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@N@Z @59 rva 0x2550
- ?BlockUntilQueueEmptyForTesting@TaskQueue@platform@v8@@AEAAXXZ @60 rva 0x19f0
- ?CallDelayedOnWorkerThread@DefaultPlatform@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@N@Z @61 rva 0x21a0
- ?CallOnWorkerThread@DefaultJobState@platform@v8@@AEAAXW4TaskPriority@3@V?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @62 rva 0x1a20
- ?CallOnWorkerThread@DefaultPlatform@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @63 rva 0x31d0
- ?CanRunFirstTask@DefaultJobState@platform@v8@@QEAA_NXZ @64 rva 0x3210
- ?Cancel@DefaultJobHandle@platform@v8@@UEAAXXZ @65 rva 0x1410
- ?CancelAndDetach@DefaultJobHandle@platform@v8@@UEAAXXZ @66 rva 0x2f80
- ?CancelAndDetach@DefaultJobState@platform@v8@@QEAAXXZ @67 rva 0x2aa0
- ?CancelAndWait@DefaultJobState@platform@v8@@QEAAXXZ @68 rva 0x2c10
- ?CappedMaxConcurrency@DefaultJobState@platform@v8@@AEBA_K_K@Z @69 rva 0x26c0
- ?CreateDefaultTraceConfig@TraceConfig@tracing@platform@v8@@SAPEAV1234@XZ @70 rva 0x2260
- ?CreateJSONTraceWriter@TraceWriter@tracing@platform@v8@@SAPEAV1234@AEAV?$basic_ostream@DU?$char_traits@D@std@@@std@@@Z @71 rva 0x2330
- ?CreateJSONTraceWriter@TraceWriter@tracing@platform@v8@@SAPEAV1234@AEAV?$basic_ostream@DU?$char_traits@D@std@@@std@@AEBV?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@6@@Z @72 rva 0x1290
- ?CreateJSONTraceWriterCohtml@TraceWriter@tracing@platform@v8@@SAPEAV1234@XZ @73 rva 0x2ea0
- ?CreateSystemInstrumentationTraceWriter@TraceWriter@tracing@platform@v8@@SAPEAV1234@XZ @74 rva 0x26a0
- ?CreateTraceBufferRingBuffer@TraceBuffer@tracing@platform@v8@@SAPEAV1234@_KPEAVTraceWriter@234@@Z @75 rva 0x2e20
- ?CurrentClockTimeMillis@DefaultPlatform@platform@v8@@UEAANXZ @76 rva 0x23c0
- ?CurrentCpuTimestampMicroseconds@TracingController@tracing@platform@v8@@MEAA_JXZ @77 rva 0x1ca0
- ?CurrentTimestampMicroseconds@TracingController@tracing@platform@v8@@MEAA_JXZ @78 rva 0x3050
- ?DidRunTask@DefaultJobState@platform@v8@@QEAA_NXZ @79 rva 0x2c80
- ?EnableArgumentFilter@TraceConfig@tracing@platform@v8@@QEAAXXZ @80 rva 0x1c20
- ?EnableSystrace@TraceConfig@tracing@platform@v8@@QEAAXXZ @81 rva 0x20a0
- ?EnsureBackgroundTaskRunnerInitialized@DefaultPlatform@platform@v8@@QEAAXXZ @82 rva 0x26b0
- ?Finalize@TraceWriter@tracing@platform@v8@@UEAA?AVTraceData@234@XZ @83 rva 0x1eb0
- ?GetCategoryGroupEnabled@TracingController@tracing@platform@v8@@UEAAPEBEPEBD@Z @84 rva 0x1b90
- ?GetCategoryGroupName@TracingController@tracing@platform@v8@@SAPEBDPEBE@Z @85 rva 0x1c30
- ?GetEnabledCategories@TraceConfig@tracing@platform@v8@@QEBAAEBV?$vector@V?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@V?$allocator@V?$basic_string@DU?$char_traits@D@std@@V?$allocator@D@2@@std@@@2@@std@@XZ @86 rva 0x22b0
- ?GetEventAt@TraceBufferChunk@tracing@platform@v8@@QEAAPEAVTraceObject@234@_K@Z @87 rva 0x2fc0
- ?GetForegroundTaskRunner@DefaultPlatform@platform@v8@@UEAA?AV?$shared_ptr@VTaskRunner@v8@@@std@@PEAVIsolate@3@@Z @88 rva 0x1bc0
- ?GetNext@DefaultWorkerThreadsTaskRunner@platform@v8@@AEAA?AV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@XZ @89 rva 0x1b80
- ?GetNext@DelayedTaskQueue@platform@v8@@QEAA?AV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@XZ @90 rva 0x30c0
- ?GetNext@TaskQueue@platform@v8@@QEAA?AV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@XZ @91 rva 0x1a30
- ?GetPageAllocator@DefaultPlatform@platform@v8@@UEAAPEAVPageAllocator@3@XZ @92 rva 0x17d0
- ?GetStackTracePrinter@DefaultPlatform@platform@v8@@UEAAP6AXXZXZ @93 rva 0x24b0
- ?GetTraceRecordMode@TraceConfig@tracing@platform@v8@@QEBA?AW4TraceRecordMode@234@XZ @94 rva 0x1ae0
- ?GetTracingController@DefaultPlatform@platform@v8@@UEAAPEAVTracingController@3@XZ @95 rva 0x2ee0
- ?HasPoppableTaskInQueue@DefaultForegroundTaskRunner@platform@v8@@AEBA_NXZ @96 rva 0x3350
- ?IdleTasksEnabled@DefaultForegroundTaskRunner@platform@v8@@UEAA_NXZ @97 rva 0x2c00
- ?IdleTasksEnabled@DefaultPlatform@platform@v8@@UEAA_NPEAVIsolate@3@@Z @98 rva 0x2ed0
- ?IdleTasksEnabled@DefaultWorkerThreadsTaskRunner@platform@v8@@UEAA_NXZ @99 rva 0x2d70
- ?Initialize@TraceObject@tracing@platform@v8@@QEAAXDPEBEPEBD1_K2HPEAPEBD0PEB_KPEAV?$unique_ptr@VConvertableToTraceFormat@v8@@U?$default_delete@VConvertableToTraceFormat@v8@@@std@@@std@@I_J6@Z @100 rva 0x2a70
- ?Initialize@TracingController@tracing@platform@v8@@QEAAXPEAVTraceBuffer@234@@Z @101 rva 0x12a0
- ?InitializeForTesting@TraceObject@tracing@platform@v8@@QEAAXDPEBEPEBD1_K2HPEAPEBD0PEB_KPEAV?$unique_ptr@VConvertableToTraceFormat@v8@@U?$default_delete@VConvertableToTraceFormat@v8@@@std@@@std@@IHH_J622@Z @102 rva 0x2040
- ?IsActive@DefaultJobHandle@platform@v8@@UEAA_NXZ @103 rva 0x13f0
- ?IsActive@DefaultJobState@platform@v8@@QEAA_NXZ @104 rva 0x2210
- ?IsArgumentFilterEnabled@TraceConfig@tracing@platform@v8@@QEBA_NXZ @105 rva 0x1020
- ?IsCategoryGroupEnabled@TraceConfig@tracing@platform@v8@@QEBA_NPEBD@Z @106 rva 0x3240
- ?IsEnabled@Recorder@tracing@platform@v8@@QEAA_NE@Z @107 rva 0x1600
- ?IsEnabled@Recorder@tracing@platform@v8@@QEAA_NXZ @108 rva 0x1550
- ?IsFull@TraceBufferChunk@tracing@platform@v8@@QEBA_NXZ @109 rva 0x2890
- ?IsSystraceEnabled@TraceConfig@tracing@platform@v8@@QEBA_NXZ @110 rva 0x2fe0
- ?IsValid@DefaultJobHandle@platform@v8@@UEAA_NXZ @111 rva 0x13e0
- ?Join@DefaultJobHandle@platform@v8@@UEAAXXZ @112 rva 0x2a60
- ?Join@DefaultJobState@platform@v8@@QEAAXXZ @113 rva 0x18c0
- ?MonotonicallyIncreasingTime@DefaultForegroundTaskRunner@platform@v8@@QEAANXZ @114 rva 0x1450
- ?MonotonicallyIncreasingTime@DefaultPlatform@platform@v8@@UEAANXZ @115 rva 0x1670
- ?MonotonicallyIncreasingTime@DefaultWorkerThreadsTaskRunner@platform@v8@@QEAANXZ @116 rva 0x1d40
- ?MonotonicallyIncreasingTime@DelayedTaskQueue@platform@v8@@QEAANXZ @117 rva 0x1e80
- ?MoveExpiredDelayedTasks@DefaultForegroundTaskRunner@platform@v8@@AEAAXAEBV?$LockGuard@VMutex@base@v8@@$0A@@base@3@@Z @118 rva 0x2920
- ?NewDefaultJobHandle@platform@v8@@YA?AV?$unique_ptr@VJobHandle@v8@@U?$default_delete@VJobHandle@v8@@@std@@@std@@PEAVPlatform@2@W4TaskPriority@2@V?$unique_ptr@VJobTask@v8@@U?$default_delete@VJobTask@v8@@@std@@@4@_K@Z @119 rva 0x2da0
- ?NewDefaultPlatform@platform@v8@@YA?AV?$unique_ptr@VPlatform@v8@@U?$default_delete@VPlatform@v8@@@std@@@std@@HW4IdleTaskSupport@12@W4InProcessStackDumping@12@V?$unique_ptr@VTracingController@v8@@U?$default_delete@VTracingController@v8@@@std@@@4@@Z @120 rva 0x3030
- ?NewSingleThreadedDefaultPlatform@platform@v8@@YA?AV?$unique_ptr@VPlatform@v8@@U?$default_delete@VPlatform@v8@@@std@@@std@@W4IdleTaskSupport@12@W4InProcessStackDumping@12@V?$unique_ptr@VTracingController@v8@@U?$default_delete@VTracingController@v8@@@std@@@4@@Z @121 rva 0x2770
- ?NonNestableTasksEnabled@DefaultForegroundTaskRunner@platform@v8@@UEBA_NXZ @122 rva 0x1810
- ?NotifyConcurrencyIncrease@DefaultJobHandle@platform@v8@@UEAAXXZ @123 rva 0x1dc0
- ?NotifyConcurrencyIncrease@DefaultJobState@platform@v8@@QEAAXXZ @124 rva 0x2f20
- ?NotifyIsolateShutdown@DefaultPlatform@platform@v8@@QEAAXPEAVIsolate@3@@Z @125 rva 0x2ab0
- ?NotifyIsolateShutdown@platform@v8@@YAXPEAVPlatform@2@PEAVIsolate@2@@Z @126 rva 0x17f0
- ?NumberOfWorkerThreads@DefaultPlatform@platform@v8@@UEAAHXZ @127 rva 0x1390
- ?PopTaskFromDelayedQueue@DelayedTaskQueue@platform@v8@@AEAA?AV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@N@Z @128 rva 0x21d0
- ?PopTaskFromDelayedQueueLocked@DefaultForegroundTaskRunner@platform@v8@@AEAA?AV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@AEBV?$LockGuard@VMutex@base@v8@@$0A@@base@3@PEAW4Nestability@123@@Z @129 rva 0x1a40
- ?PopTaskFromIdleQueue@DefaultForegroundTaskRunner@platform@v8@@QEAA?AV?$unique_ptr@VIdleTask@v8@@U?$default_delete@VIdleTask@v8@@@std@@@std@@XZ @130 rva 0x3220
- ?PopTaskFromQueue@DefaultForegroundTaskRunner@platform@v8@@QEAA?AV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@W4MessageLoopBehavior@23@@Z @131 rva 0x28f0
- ?PostDelayedTask@DefaultForegroundTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@N@Z @132 rva 0x18e0
- ?PostDelayedTask@DefaultWorkerThreadsTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@N@Z @133 rva 0x1740
- ?PostDelayedTaskLocked@DefaultForegroundTaskRunner@platform@v8@@AEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@NW4Nestability@123@AEBV?$LockGuard@VMutex@base@v8@@$0A@@base@3@@Z @134 rva 0x2370
- ?PostIdleTask@DefaultForegroundTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VIdleTask@v8@@U?$default_delete@VIdleTask@v8@@@std@@@std@@@Z @135 rva 0x2540
- ?PostIdleTask@DefaultWorkerThreadsTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VIdleTask@v8@@U?$default_delete@VIdleTask@v8@@@std@@@std@@@Z @136 rva 0x1a10
- ?PostJob@DefaultPlatform@platform@v8@@UEAA?AV?$unique_ptr@VJobHandle@v8@@U?$default_delete@VJobHandle@v8@@@std@@@std@@W4TaskPriority@3@V?$unique_ptr@VJobTask@v8@@U?$default_delete@VJobTask@v8@@@std@@@5@@Z @137 rva 0x1e00
- ?PostNonNestableDelayedTask@DefaultForegroundTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@N@Z @138 rva 0x1ce0
- ?PostNonNestableTask@DefaultForegroundTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @139 rva 0x2f40
- ?PostTask@DefaultForegroundTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @140 rva 0x15a0
- ?PostTask@DefaultWorkerThreadsTaskRunner@platform@v8@@UEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@@Z @141 rva 0x2dd0
- ?PostTaskLocked@DefaultForegroundTaskRunner@platform@v8@@AEAAXV?$unique_ptr@VTask@v8@@U?$default_delete@VTask@v8@@@std@@@std@@W4Nestability@123@AEBV?$LockGuard@VMutex@base@v8@@$0A@@base@3@@Z @142 rva 0x11f0
- ?PumpMessageLoop@DefaultPlatform@platform@v8@@QEAA_NPEAVIsolate@3@W4MessageLoopBehavior@23@@Z @143 rva 0x2490
- ?PumpMessageLoop@platform@v8@@YA_NPEAVPlatform@2@PEAVIsolate@2@W4MessageLoopBehavior@12@@Z @144 rva 0x2510
- ?ReleaseTaskId@DefaultJobState@platform@v8@@QEAAXE@Z @145 rva 0x14b0
- ?RemoveTraceStateObserver@TracingController@tracing@platform@v8@@UEAAXPEAVTraceStateObserver@14@@Z @146 rva 0x27f0
- ?Reset@TraceBufferChunk@tracing@platform@v8@@QEAAXI@Z @147 rva 0x1920
- ?Run@WorkerThread@platform@v8@@UEAAXXZ @148 rva 0x11e0
- ?RunIdleTasks@DefaultPlatform@platform@v8@@QEAAXPEAVIsolate@3@N@Z @149 rva 0x1720
- ?RunIdleTasks@platform@v8@@YAXPEAVPlatform@2@PEAVIsolate@2@N@Z @150 rva 0x2910
- ?SetTimeFunctionForTesting@DefaultPlatform@platform@v8@@QEAAXP6ANXZ@Z @151 rva 0x2b90
- ?SetTraceRecordMode@TraceConfig@tracing@platform@v8@@QEAAXW4TraceRecordMode@234@@Z @152 rva 0x2bc0
- ?SetTracingController@DefaultPlatform@platform@v8@@QEAAXV?$unique_ptr@VTracingController@v8@@U?$default_delete@VTracingController@v8@@@std@@@std@@@Z @153 rva 0x2b20
- ?SetTracingController@platform@v8@@YAXPEAVPlatform@2@PEAVTracingController@tracing@12@@Z @154 rva 0x11d0
- ?StartTracing@TracingController@tracing@platform@v8@@QEAAXPEAVTraceConfig@234@@Z @155 rva 0x2880
- ?StopTracing@TracingController@tracing@platform@v8@@QEAAXXZ @156 rva 0x32a0
- ?Terminate@DefaultForegroundTaskRunner@platform@v8@@QEAAXXZ @157 rva 0x2030
- ?Terminate@DefaultWorkerThreadsTaskRunner@platform@v8@@QEAAXXZ @158 rva 0x3250
- ?Terminate@DelayedTaskQueue@platform@v8@@QEAAXXZ @159 rva 0x1790
- ?Terminate@TaskQueue@platform@v8@@QEAAXXZ @160 rva 0x2740
- ?UpdateCategoryGroupEnabledFlag@TracingController@tracing@platform@v8@@AEAAX_K@Z @161 rva 0x10d0
- ?UpdateCategoryGroupEnabledFlags@TracingController@tracing@platform@v8@@AEAAXXZ @162 rva 0x1bf0
- ?UpdateDuration@TraceObject@tracing@platform@v8@@QEAAX_J0@Z @163 rva 0x2c90
- ?UpdatePriority@DefaultJobHandle@platform@v8@@UEAAXW4TaskPriority@3@@Z @164 rva 0x29a0
- ?UpdatePriority@DefaultJobState@platform@v8@@QEAAXW4TaskPriority@3@@Z @165 rva 0x1170
- ?UpdatePriorityEnabled@DefaultJobHandle@platform@v8@@UEBA_NXZ @166 rva 0x3150
- ?UpdateTraceEventDuration@TracingController@tracing@platform@v8@@UEAAXPEBEPEBD_K@Z @167 rva 0x26e0
- ?WaitForParticipationOpportunityLockRequired@DefaultJobState@platform@v8@@AEAA_NXZ @168 rva 0x1230
- ?WaitForTaskLocked@DefaultForegroundTaskRunner@platform@v8@@AEAAXAEBV?$LockGuard@VMutex@base@v8@@$0A@@base@3@@Z @169 rva 0x27a0
- ?arg_convertables@TraceObject@tracing@platform@v8@@QEAAPEAV?$unique_ptr@VConvertableToTraceFormat@v8@@U?$default_delete@VConvertableToTraceFormat@v8@@@std@@@std@@XZ @170 rva 0x2a90
- ?arg_names@TraceObject@tracing@platform@v8@@QEAAPEAPEBDXZ @171 rva 0x19a0
- ?arg_types@TraceObject@tracing@platform@v8@@QEAAPEAEXZ @172 rva 0x3340
- ?arg_values@TraceObject@tracing@platform@v8@@QEAAPEATArgValue@1234@XZ @173 rva 0x2070
- ?bind_id@TraceObject@tracing@platform@v8@@QEBA_KXZ @174 rva 0x27c0
- ?category_enabled_flag@TraceObject@tracing@platform@v8@@QEBAPEBEXZ @175 rva 0x1870
- ?cpu_duration@TraceObject@tracing@platform@v8@@QEAA_KXZ @176 rva 0x31f0
- ?duration@TraceObject@tracing@platform@v8@@QEAA_KXZ @177 rva 0x1d30
- ?flags@TraceObject@tracing@platform@v8@@QEBAIXZ @178 rva 0x1160
- ?id@TraceObject@tracing@platform@v8@@QEBA_KXZ @179 rva 0x1900
- ?kChunkSize@TraceBufferChunk@tracing@platform@v8@@2_KB @180 rva 0x1f888
- ?kRingBufferChunks@TraceBuffer@tracing@platform@v8@@2_KB @181 rva 0x1f898
- ?name@TraceObject@tracing@platform@v8@@QEBAPEBDXZ @182 rva 0x2850
- ?num_args@TraceObject@tracing@platform@v8@@QEBAHXZ @183 rva 0x23b0
- ?phase@TraceObject@tracing@platform@v8@@QEBADXZ @184 rva 0x30e0
- ?pid@TraceObject@tracing@platform@v8@@QEBAHXZ @185 rva 0x2250
- ?scope@TraceObject@tracing@platform@v8@@QEBAPEBDXZ @186 rva 0x1300
- ?seq@TraceBufferChunk@tracing@platform@v8@@QEBAIXZ @187 rva 0x1840
- ?shared_from_this@?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@QEAA?AV?$shared_ptr@VDefaultJobState@platform@v8@@@2@XZ @188 rva 0x20d0
- ?shared_from_this@?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@QEBA?AV?$shared_ptr@$$CBVDefaultJobState@platform@v8@@@2@XZ @189 rva 0x1960
- ?size@TraceBufferChunk@tracing@platform@v8@@QEBA_KXZ @190 rva 0x2290
- ?tid@TraceObject@tracing@platform@v8@@QEBAHXZ @191 rva 0x1dd0
- ?ts@TraceObject@tracing@platform@v8@@QEAA_JXZ @192 rva 0x22c0
- ?tts@TraceObject@tracing@platform@v8@@QEAA_JXZ @193 rva 0x1b00
- ?weak_from_this@?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@QEAA?AV?$weak_ptr@VDefaultJobState@platform@v8@@@2@XZ @194 rva 0x25a0
- ?weak_from_this@?$enable_shared_from_this@VDefaultJobState@platform@v8@@@std@@QEBA?AV?$weak_ptr@$$CBVDefaultJobState@platform@v8@@@2@XZ @195 rva 0x1940

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 20

## Status

- analysis: parsed
- implementation: not started
- validation: none
