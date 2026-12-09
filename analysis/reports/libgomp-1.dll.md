# libgomp-1.dll

## Identity

- path: `./Minecraft26.63GDK/libgomp-1.dll`
- size: 330358 bytes
- sha256: `d40d5850b92e3dddc488781b7e04ea1ca531c728ce003657329cfd319eb6efd1`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x2a2300000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1779041058
- TLS: true
- TLS callbacks: 0x337f0, 0x337d0
- x64 exception-directory functions: 872
- relocation blocks (approx): 40

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x3be50 | 0x400 | 0x3c000 | XR |
| .data | 0x3d000 | 0x4c0 | 0x3c400 | 0x600 | RW |
| .rdata | 0x3e000 | 0x68a8 | 0x3ca00 | 0x6a00 | R |
| .pdata | 0x45000 | 0x28e0 | 0x43400 | 0x2a00 | R |
| .xdata | 0x48000 | 0x2568 | 0x45e00 | 0x2600 | R |
| .bss | 0x4b000 | 0xe50 | 0x0 | 0x0 | RW |
| .edata | 0x4c000 | 0x64f0 | 0x48400 | 0x6600 | R |
| .idata | 0x53000 | 0xd60 | 0x4ea00 | 0xe00 | R |
| .tls | 0x54000 | 0x98 | 0x4f800 | 0x200 | RW |
| .reloc | 0x55000 | 0x190 | 0x4fa00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 20 | no |
| msvcrt.dll | 48 | no |
| libwinpthread-1.dll | 24 | no |

## Exports

- GOACC_data_end @1 rva 0x27020
- GOACC_data_start @2 rva 0x26c50
- GOACC_declare @3 rva 0x2bab0
- GOACC_enter_data @4 rva 0x2b9b0
- GOACC_enter_exit_data @5 rva 0x2b850
- GOACC_exit_data @6 rva 0x2ba30
- GOACC_get_num_threads @7 rva 0x27680
- GOACC_get_thread_num @8 rva 0x27690
- GOACC_parallel @9 rva 0x26c20
- GOACC_parallel_keyed @10 rva 0x264e0
- GOACC_update @11 rva 0x27260
- GOACC_wait @12 rva 0x2c7a0
- GOMP_PLUGIN_acc_default_dim @13 rva 0x2cab0
- GOMP_PLUGIN_acc_thread @14 rva 0x2ca80
- GOMP_PLUGIN_async_unmap_vars @15 rva 0x2ca40
- GOMP_PLUGIN_debug @16 rva 0x263c0
- GOMP_PLUGIN_error @17 rva 0x26430
- GOMP_PLUGIN_fatal @18 rva 0x26480
- GOMP_PLUGIN_goacc_profiling_dispatch @19 rva 0x2cae0
- GOMP_PLUGIN_goacc_thread @20 rva 0x2ca60
- GOMP_PLUGIN_malloc @21 rva 0x26390
- GOMP_PLUGIN_malloc_cleared @22 rva 0x263a0
- GOMP_PLUGIN_realloc @23 rva 0x263b0
- GOMP_PLUGIN_target_rev @24 rva 0x264c0
- GOMP_PLUGIN_target_task_completion @25 rva 0xdc70
- GOMP_add_alloc @26 rva 0x2f090
- GOMP_alloc @27 rva 0x2f870
- GOMP_atomic_end @28 rva 0x1420
- GOMP_atomic_start @29 rva 0x1410
- GOMP_barrier @30 rva 0x1430
- GOMP_barrier_cancel @31 rva 0x1470
- GOMP_cancel @32 rva 0xb090
- GOMP_cancellation_point @33 rva 0xaff0
- GOMP_critical_end @34 rva 0x14b0
- GOMP_critical_name_end @35 rva 0x1540
- GOMP_critical_name_start @36 rva 0x14c0
- GOMP_critical_start @37 rva 0x14a0
- GOMP_doacross_post @38 rva 0xa180
- GOMP_doacross_ull_post @39 rva 0xa860
- GOMP_doacross_ull_wait @40 rva 0xa9a0
- GOMP_doacross_wait @41 rva 0xa2a0
- GOMP_error @42 rva 0x4a40
- GOMP_free @43 rva 0x2f8f0
- GOMP_interop @44 rva 0x258c0
- GOMP_is_alloc @45 rva 0x2f160
- GOMP_loop_doacross_dynamic_start @46 rva 0x69f0
- GOMP_loop_doacross_guided_start @47 rva 0x6b10
- GOMP_loop_doacross_runtime_start @48 rva 0x6be0
- GOMP_loop_doacross_start @49 rva 0x6fe0
- GOMP_loop_doacross_static_start @50 rva 0x6930
- GOMP_loop_dynamic_next @51 rva 0x6cd0
- GOMP_loop_dynamic_start @52 rva 0x5b20
- GOMP_loop_end @53 rva 0x7e90
- GOMP_loop_end_cancel @54 rva 0x7ea0
- GOMP_loop_end_nowait @55 rva 0x7eb0
- GOMP_loop_guided_next @56 rva 0x6ce0
- GOMP_loop_guided_start @57 rva 0x5ca0
- GOMP_loop_maybe_nonmonotonic_runtime_next @58 rva 0x6cf0
- GOMP_loop_maybe_nonmonotonic_runtime_start @59 rva 0x5d60
- GOMP_loop_nonmonotonic_dynamic_next @60 rva 0x6cd0
- GOMP_loop_nonmonotonic_dynamic_start @61 rva 0x5b20
- GOMP_loop_nonmonotonic_guided_next @62 rva 0x6ce0
- GOMP_loop_nonmonotonic_guided_start @63 rva 0x5ca0
- GOMP_loop_nonmonotonic_runtime_next @64 rva 0x6cf0
- GOMP_loop_nonmonotonic_runtime_start @65 rva 0x5d60
- GOMP_loop_ordered_dynamic_next @66 rva 0x7270
- GOMP_loop_ordered_dynamic_start @67 rva 0x60b0
- GOMP_loop_ordered_guided_next @68 rva 0x72f0
- GOMP_loop_ordered_guided_start @69 rva 0x6280
- GOMP_loop_ordered_runtime_next @70 rva 0x7370
- GOMP_loop_ordered_runtime_start @71 rva 0x6380
- GOMP_loop_ordered_start @72 rva 0x6470
- GOMP_loop_ordered_static_next @73 rva 0x7200
- GOMP_loop_ordered_static_start @74 rva 0x5fe0
- GOMP_loop_runtime_next @75 rva 0x6cf0
- GOMP_loop_runtime_start @76 rva 0x5d60
- GOMP_loop_start @77 rva 0x6d60
- GOMP_loop_static_next @78 rva 0x6cb0
- GOMP_loop_static_start @79 rva 0x5a60
- GOMP_loop_ull_doacross_dynamic_start @80 rva 0x8e50
- GOMP_loop_ull_doacross_guided_start @81 rva 0x8f50
- GOMP_loop_ull_doacross_runtime_start @82 rva 0x9050
- GOMP_loop_ull_doacross_start @83 rva 0x9520
- GOMP_loop_ull_doacross_static_start @84 rva 0x8d90
- GOMP_loop_ull_dynamic_next @85 rva 0x9140
- GOMP_loop_ull_dynamic_start @86 rva 0x8090
- GOMP_loop_ull_guided_next @87 rva 0x91a0
- GOMP_loop_ull_guided_start @88 rva 0x81c0
- GOMP_loop_ull_maybe_nonmonotonic_runtime_next @89 rva 0x9200
- GOMP_loop_ull_maybe_nonmonotonic_runtime_start @90 rva 0x82e0
- GOMP_loop_ull_nonmonotonic_dynamic_next @91 rva 0x9140
- GOMP_loop_ull_nonmonotonic_dynamic_start @92 rva 0x8090
- GOMP_loop_ull_nonmonotonic_guided_next @93 rva 0x91a0
- GOMP_loop_ull_nonmonotonic_guided_start @94 rva 0x81c0
- GOMP_loop_ull_nonmonotonic_runtime_next @95 rva 0x9200
- GOMP_loop_ull_nonmonotonic_runtime_start @96 rva 0x82e0
- GOMP_loop_ull_ordered_dynamic_next @97 rva 0x98a0
- GOMP_loop_ull_ordered_dynamic_start @98 rva 0x8530
- GOMP_loop_ull_ordered_guided_next @99 rva 0x9920
- GOMP_loop_ull_ordered_guided_start @100 rva 0x8690
- GOMP_loop_ull_ordered_runtime_next @101 rva 0x99a0
- GOMP_loop_ull_ordered_runtime_start @102 rva 0x87e0
- GOMP_loop_ull_ordered_start @103 rva 0x8910
- GOMP_loop_ull_ordered_static_next @104 rva 0x9830
- GOMP_loop_ull_ordered_static_start @105 rva 0x8410
- GOMP_loop_ull_runtime_next @106 rva 0x9200
- GOMP_loop_ull_runtime_start @107 rva 0x82e0
- GOMP_loop_ull_start @108 rva 0x92e0
- GOMP_loop_ull_static_next @109 rva 0x9120
- GOMP_loop_ull_static_start @110 rva 0x7f70
- GOMP_offload_register @111 rva 0x23160
- GOMP_offload_register_ver @112 rva 0x22fb0
- GOMP_offload_unregister @113 rva 0x23210
- GOMP_offload_unregister_ver @114 rva 0x23170
- GOMP_ordered_end @115 rva 0x9de0
- GOMP_ordered_start @116 rva 0x9d70
- GOMP_parallel @117 rva 0xae90
- GOMP_parallel_end @118 rva 0xae40
- GOMP_parallel_loop_dynamic @119 rva 0x7a40
- GOMP_parallel_loop_dynamic_start @120 rva 0x7560
- GOMP_parallel_loop_guided @121 rva 0x7c10
- GOMP_parallel_loop_guided_start @122 rva 0x7720
- GOMP_parallel_loop_maybe_nonmonotonic_runtime @123 rva 0x7ce0
- GOMP_parallel_loop_nonmonotonic_dynamic @124 rva 0x7a40
- GOMP_parallel_loop_nonmonotonic_guided @125 rva 0x7c10
- GOMP_parallel_loop_nonmonotonic_runtime @126 rva 0x7ce0
- GOMP_parallel_loop_runtime @127 rva 0x7ce0
- GOMP_parallel_loop_runtime_start @128 rva 0x77d0
- GOMP_parallel_loop_static @129 rva 0x7970
- GOMP_parallel_loop_static_start @130 rva 0x74b0
- GOMP_parallel_reductions @131 rva 0xaf30
- GOMP_parallel_sections @132 rva 0xb8c0
- GOMP_parallel_sections_start @133 rva 0xb800
- GOMP_parallel_start @134 rva 0xadf0
- GOMP_scope_start @135 rva 0xb3c0
- GOMP_sections2_start @136 rva 0xb560
- GOMP_sections_end @137 rva 0xb990
- GOMP_sections_end_cancel @138 rva 0xb9a0
- GOMP_sections_end_nowait @139 rva 0xb9b0
- GOMP_sections_next @140 rva 0xb7b0
- GOMP_sections_start @141 rva 0xb470
- GOMP_single_copy_end @142 rva 0xba90
- GOMP_single_copy_start @143 rva 0xba10
- GOMP_single_start @144 rva 0xb9c0
- GOMP_target @145 rva 0x236a0
- GOMP_target_data @146 rva 0x24050
- GOMP_target_data_ext @147 rva 0x24070
- GOMP_target_end_data @148 rva 0x24090
- GOMP_target_enter_exit_data @149 rva 0x24230
- GOMP_target_ext @150 rva 0x236d0
- GOMP_target_map_indirect_ptr @151 rva 0x3cdc0
- GOMP_target_update @152 rva 0x240e0
- GOMP_target_update_ext @153 rva 0x240f0
- GOMP_task @154 rva 0x10340
- GOMP_task_reduction_remap @155 rva 0x13780
- GOMP_taskgroup_end @156 rva 0x10ef0
- GOMP_taskgroup_reduction_register @157 rva 0x116b0
- GOMP_taskgroup_reduction_unregister @158 rva 0x13740
- GOMP_taskgroup_start @159 rva 0x10e60
- GOMP_taskloop @160 rva 0x118b0
- GOMP_taskloop_ull @161 rva 0x12750
- GOMP_taskwait @162 rva 0xeee0
- GOMP_taskwait_depend @163 rva 0x10dc0
- GOMP_taskwait_depend_nowait @164 rva 0x10d60
- GOMP_taskyield @165 rva 0x10e50
- GOMP_teams @166 rva 0x24650
- GOMP_teams4 @167 rva 0x246a0
- GOMP_teams_reg @168 rva 0x2ede0
- GOMP_warning @169 rva 0x4980
- GOMP_workshare_task_reduction_unregister @170 rva 0x13d80
- _goacc_profiling_dispatch_p @171 rva 0x31ae0
- _goacc_profiling_setup_p @172 rva 0x31ca0
- acc_async_test @173 rva 0x2be70
- acc_async_test_all @174 rva 0x2bfe0
- acc_async_test_all_h_ @175 rva 0x3224b
- acc_async_test_h_ @176 rva 0x3221e
- acc_async_wait @177 rva 0x2c110
- acc_async_wait_all @178 rva 0x2c3d0
- acc_attach @179 rva 0x2b800
- acc_attach_async @180 rva 0x2b6e0
- acc_copyin @181 rva 0x2b4f0
- acc_copyin_32_h_ @182 rva 0x32357
- acc_copyin_64_h_ @183 rva 0x32383
- acc_copyin_array_h_ @184 rva 0x323ad
- acc_copyin_async @185 rva 0x2b550
- acc_copyin_async_32_h_ @186 rva 0x32f15
- acc_copyin_async_64_h_ @187 rva 0x32f4e
- acc_copyin_async_array_h_ @188 rva 0x32f85
- acc_copyout @189 rva 0x2b610
- acc_copyout_32_h_ @190 rva 0x32727
- acc_copyout_64_h_ @191 rva 0x32753
- acc_copyout_array_h_ @192 rva 0x3277d
- acc_copyout_async @193 rva 0x2b630
- acc_copyout_async_32_h_ @194 rva 0x3314b
- acc_copyout_async_64_h_ @195 rva 0x33184
- acc_copyout_async_array_h_ @196 rva 0x331bb
- acc_copyout_finalize @197 rva 0x2b640
- acc_copyout_finalize_32_h_ @198 rva 0x3281b
- acc_copyout_finalize_64_h_ @199 rva 0x32847
- acc_copyout_finalize_array_h_ @200 rva 0x32871

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
