# libwinpthread-1.dll

## Identity

- path: `./Minecraft26.63GDK/libwinpthread-1.dll`
- size: 65955 bytes
- sha256: `655ba5bd12bf5f2545f522a4b04a7475b0347837f04d1f42c9a292f2cb62c274`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2e3650000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783986810
- TLS: true
- TLS callbacks: 0x8f50, 0x8f30, 0x6ec0
- x64 exception-directory functions: 261
- relocation blocks (approx): 10

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x9940 | 0x400 | 0x9a00 | XR |
| .data | 0xb000 | 0x110 | 0x9e00 | 0x200 | RW |
| .rdata | 0xc000 | 0xe50 | 0xa000 | 0x1000 | R |
| .pdata | 0xd000 | 0xc3c | 0xb000 | 0xe00 | R |
| .xdata | 0xe000 | 0x940 | 0xbe00 | 0xa00 | R |
| .bss | 0xf000 | 0x1b0 | 0x0 | 0x0 | RW |
| .edata | 0x10000 | 0x136b | 0xc800 | 0x1400 | R |
| .idata | 0x12000 | 0xca4 | 0xdc00 | 0xe00 | R |
| .tls | 0x13000 | 0x10 | 0xea00 | 0x200 | RW |
| .rsrc | 0x14000 | 0x480 | 0xec00 | 0x600 | R |
| .reloc | 0x15000 | 0x64 | 0xf200 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 53 | no |
| msvcrt.dll | 32 | no |

## Exports

- __pth_gpointer_locked @1 rva 0x7110
- _pthread_cleanup_dest @2 rva 0x7880
- _pthread_get_state @3 rva 0x80f0
- _pthread_invoke_cancel @4 rva 0x7a60
- _pthread_key_dest @5 rva 0xf040
- _pthread_set_state @6 rva 0x8100
- _pthread_tryjoin @7 rva 0x87e0
- clock_getres @8 rva 0x1d40
- clock_getres32 @9 rva 0x1de0
- clock_getres64 @10 rva 0x1d70
- clock_gettime @11 rva 0x1d50
- clock_gettime32 @12 rva 0x1e50
- clock_gettime64 @13 rva 0x1d80
- clock_nanosleep @14 rva 0x1d00
- clock_nanosleep32 @15 rva 0x1f90
- clock_nanosleep64 @16 rva 0x1da0
- clock_settime @17 rva 0x1d60
- clock_settime32 @18 rva 0x1ed0
- clock_settime64 @19 rva 0x1d90
- nanosleep @20 rva 0x3f50
- nanosleep32 @21 rva 0x3f70
- nanosleep64 @22 rva 0x3f60
- pthread_attr_destroy @23 rva 0x8140
- pthread_attr_getdetachstate @24 rva 0x8180
- pthread_attr_getinheritsched @25 rva 0x81c0
- pthread_attr_getschedparam @26 rva 0x5f10
- pthread_attr_getschedpolicy @27 rva 0x5f50
- pthread_attr_getscope @28 rva 0x8200
- pthread_attr_getstack @29 rva 0x8210
- pthread_attr_getstackaddr @30 rva 0x8240
- pthread_attr_getstacksize @31 rva 0x8260
- pthread_attr_init @32 rva 0x8120
- pthread_attr_setdetachstate @33 rva 0x8150
- pthread_attr_setinheritsched @34 rva 0x8190
- pthread_attr_setschedparam @35 rva 0x5ef0
- pthread_attr_setschedpolicy @36 rva 0x5f30
- pthread_attr_setscope @37 rva 0x81d0
- pthread_attr_setstack @38 rva 0x8230
- pthread_attr_setstackaddr @39 rva 0x8250
- pthread_attr_setstacksize @40 rva 0x8270
- pthread_barrier_destroy @41 rva 0x14b0
- pthread_barrier_init @42 rva 0x15d0
- pthread_barrier_wait @43 rva 0x16e0
- pthread_barrierattr_destroy @44 rva 0x1800
- pthread_barrierattr_getpshared @45 rva 0x1870
- pthread_barrierattr_init @46 rva 0x17d0
- pthread_barrierattr_setpshared @47 rva 0x1840
- pthread_cancel @48 rva 0x7de0
- pthread_cond_broadcast @49 rva 0x2960
- pthread_cond_destroy @50 rva 0x2670
- pthread_cond_init @51 rva 0x21e0
- pthread_cond_signal @52 rva 0x2820
- pthread_cond_timedwait @53 rva 0x31e0
- pthread_cond_timedwait32 @54 rva 0x3110
- pthread_cond_timedwait32_relative_np @55 rva 0x3180
- pthread_cond_timedwait64 @56 rva 0x3100
- pthread_cond_timedwait64_relative_np @57 rva 0x3170
- pthread_cond_timedwait_relative_np @58 rva 0x31f0
- pthread_cond_wait @59 rva 0x2bf0
- pthread_condattr_destroy @60 rva 0x2110
- pthread_condattr_getclock @61 rva 0x2170
- pthread_condattr_getpshared @62 rva 0x2150
- pthread_condattr_init @63 rva 0x2130
- pthread_condattr_setclock @64 rva 0x2190
- pthread_condattr_setpshared @65 rva 0x21b0
- pthread_create @66 rva 0x8380
- pthread_create_wrapper @67 rva 0x6bc0
- pthread_delay32_np @68 rva 0x7d60
- pthread_delay64_np @69 rva 0x7dc0
- pthread_delay_np @70 rva 0x7dd0
- pthread_detach @71 rva 0x89f0
- pthread_equal @72 rva 0x7870
- pthread_exit @73 rva 0x7980
- pthread_get_concurrency @74 rva 0x7960
- pthread_getclean @75 rva 0x7940
- pthread_getconcurrency @76 rva 0x8b90
- pthread_getevent @77 rva 0x78d0
- pthread_gethandle @78 rva 0x78f0
- pthread_getname_np @79 rva 0x8d50
- pthread_getschedparam @80 rva 0x5f70
- pthread_getspecific @81 rva 0x7710
- pthread_join @82 rva 0x8640
- pthread_key_create @83 rva 0x7460
- pthread_key_delete @84 rva 0x7610
- pthread_kill @85 rva 0x8050
- pthread_mutex_destroy @86 rva 0x3c80
- pthread_mutex_init @87 rva 0x3c30
- pthread_mutex_lock @88 rva 0x3890
- pthread_mutex_timedlock @89 rva 0x3830
- pthread_mutex_timedlock32 @90 rva 0x3a60
- pthread_mutex_timedlock64 @91 rva 0x3a00
- pthread_mutex_trylock @92 rva 0x3b90
- pthread_mutex_unlock @93 rva 0x3ae0
- pthread_mutexattr_destroy @94 rva 0x3ce0
- pthread_mutexattr_getprioceiling @95 rva 0x3dd0
- pthread_mutexattr_getprotocol @96 rva 0x3da0
- pthread_mutexattr_getpshared @97 rva 0x3d40
- pthread_mutexattr_gettype @98 rva 0x3cf0
- pthread_mutexattr_init @99 rva 0x3cd0
- pthread_mutexattr_setprioceiling @100 rva 0x3de0
- pthread_mutexattr_setprotocol @101 rva 0x3db0
- pthread_mutexattr_setpshared @102 rva 0x3d70
- pthread_mutexattr_settype @103 rva 0x3d10
- pthread_num_processors_np @104 rva 0x7160
- pthread_once @105 rva 0x7300
- pthread_rwlock_destroy @106 rva 0x4700
- pthread_rwlock_init @107 rva 0x4460
- pthread_rwlock_rdlock @108 rva 0x4850
- pthread_rwlock_timedrdlock @109 rva 0x4660
- pthread_rwlock_timedrdlock32 @110 rva 0x4950
- pthread_rwlock_timedrdlock64 @111 rva 0x4910
- pthread_rwlock_timedwrlock @112 rva 0x46a0
- pthread_rwlock_timedwrlock32 @113 rva 0x4e70
- pthread_rwlock_timedwrlock64 @114 rva 0x4e10
- pthread_rwlock_tryrdlock @115 rva 0x49c0
- pthread_rwlock_trywrlock @116 rva 0x4a80
- pthread_rwlock_unlock @117 rva 0x4b50
- pthread_rwlock_wrlock @118 rva 0x4c20
- pthread_rwlockattr_destroy @119 rva 0x4ef0
- pthread_rwlockattr_getpshared @120 rva 0x4f20
- pthread_rwlockattr_init @121 rva 0x4f00
- pthread_rwlockattr_setpshared @122 rva 0x4f40
- pthread_self @123 rva 0x78a0
- pthread_set_concurrency @124 rva 0x7970
- pthread_set_num_processors_np @125 rva 0x71f0
- pthread_setcancelstate @126 rva 0x8280
- pthread_setcanceltype @127 rva 0x8300
- pthread_setconcurrency @128 rva 0x8ba0
- pthread_setname_np @129 rva 0x8bb0
- pthread_setschedparam @130 rva 0x6000
- pthread_setspecific @131 rva 0x7780
- pthread_spin_destroy @132 rva 0x5970
- pthread_spin_init @133 rva 0x58d0
- pthread_spin_lock @134 rva 0x5a00
- pthread_spin_trylock @135 rva 0x5b60
- pthread_spin_unlock @136 rva 0x5cb0
- pthread_testcancel @137 rva 0x7bc0
- pthread_timechange_handler_np @138 rva 0x7150
- pthread_tls_init @139 rva 0x6560
- sched_get_priority_max @140 rva 0x5ec0
- sched_get_priority_min @141 rva 0x5e90
- sched_getscheduler @142 rva 0x60e0
- sched_setscheduler @143 rva 0x6150
- sched_yield @144 rva 0x61f0
- sem_close @145 rva 0x5800
- sem_destroy @146 rva 0x5190
- sem_getvalue @147 rva 0x5840
- sem_init @148 rva 0x50a0
- sem_open @149 rva 0x57e0
- sem_post @150 rva 0x5620
- sem_post_multiple @151 rva 0x5700
- sem_timedwait32 @152 rva 0x55c0
- sem_timedwait64 @153 rva 0x55b0
- sem_trywait @154 rva 0x5240
- sem_unlink @155 rva 0x5820
- sem_wait @156 rva 0x52e0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
