# libffi-8.dll

## Identity

- path: `./Minecraft26.63GDK/libffi-8.dll`
- size: 40945 bytes
- sha256: `390e4bf8abd037abd0e1dd1f311606715e43f8efe812e5c5b8775acf2cb2f21e`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x359b60000
- entry point RVA: 0x1210
- alignment: section 0x1000, file 0x200
- timestamp: 1783752149
- TLS: true
- TLS callbacks: 0x6910, 0x68f0
- x64 exception-directory functions: 97
- relocation blocks (approx): 10

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x6a30 | 0x400 | 0x6c00 | XR |
| .data | 0x8000 | 0xc0 | 0x7000 | 0x200 | RW |
| .rdata | 0x9000 | 0xc00 | 0x7200 | 0xc00 | R |
| .pdata | 0xa000 | 0x48c | 0x7e00 | 0x600 | R |
| .xdata | 0xb000 | 0x364 | 0x8400 | 0x400 | R |
| .bss | 0xc000 | 0x530 | 0x0 | 0x0 | RW |
| .edata | 0xd000 | 0x75d | 0x8800 | 0x800 | R |
| .idata | 0xe000 | 0x544 | 0x9000 | 0x600 | R |
| .tls | 0xf000 | 0x10 | 0x9600 | 0x200 | RW |
| .reloc | 0x10000 | 0x64 | 0x9800 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 19 | no |
| msvcrt.dll | 16 | no |

## Exports

- dlbulk_free @1 rva 0x5cd0
- dlmalloc_footprint_limit @2 rva 0x5e50
- dlmalloc_set_footprint_limit @3 rva 0x5e70
- dlposix_memalign @4 rva 0x59f0
- dlrealloc_in_place @5 rva 0x5400
- ffi_call @6 rva 0x6490
- ffi_call_go @7 rva 0x64b0
- ffi_call_plan_alloc @8 rva 0x1640
- ffi_call_plan_free @9 rva 0x1670
- ffi_call_plan_invoke @10 rva 0x1660
- ffi_call_win64 @11 rva 0x6670
- ffi_closure_alloc @12 rva 0x5ea0
- ffi_closure_free @13 rva 0x5fe0
- ffi_closure_win64 @14 rva 0x67a8
- ffi_closure_win64_inner @15 rva 0x6540
- ffi_data_to_code_pointer @16 rva 0x5f80
- ffi_get_closure_size @17 rva 0x16b0
- ffi_get_default_abi @18 rva 0x16a0
- ffi_get_struct_offsets @19 rva 0x1600
- ffi_get_version @20 rva 0x1680
- ffi_get_version_number @21 rva 0x1690
- ffi_go_closure_win64 @22 rva 0x6780
- ffi_java_ptrarray_to_raw @23 rva 0x1bf0
- ffi_java_raw_call @24 rva 0x1d90
- ffi_java_raw_size @25 rva 0x1b00
- ffi_java_raw_to_ptrarray @26 rva 0x1b80
- ffi_prep_cif @27 rva 0x1500
- ffi_prep_cif_core @28 rva 0x1440
- ffi_prep_cif_machdep @29 rva 0x63b0
- ffi_prep_cif_var @30 rva 0x1530
- ffi_prep_closure @31 rva 0x15e0
- ffi_prep_closure_loc @32 rva 0x64c0
- ffi_prep_go_closure @33 rva 0x6510
- ffi_prep_java_raw_closure @34 rva 0x1e50
- ffi_prep_java_raw_closure_loc @35 rva 0x1e10
- ffi_prep_raw_closure @36 rva 0x1aa0
- ffi_prep_raw_closure_loc @37 rva 0x1a60
- ffi_ptrarray_to_raw @38 rva 0x17d0
- ffi_raw_call @39 rva 0x19e0
- ffi_raw_size @40 rva 0x16c0
- ffi_raw_to_ptrarray @41 rva 0x1750
- ffi_tramp_alloc @42 rva 0x6090
- ffi_tramp_free @43 rva 0x60c0
- ffi_tramp_get_addr @44 rva 0x60b0
- ffi_tramp_is_present @45 rva 0x6020
- ffi_tramp_is_supported @46 rva 0x6080
- ffi_tramp_set_parms @47 rva 0x60a0
- ffi_type_complex_double @48 rva 0x9030
- ffi_type_complex_float @49 rva 0x9050
- ffi_type_complex_longdouble @50 rva 0x9010
- ffi_type_double @51 rva 0x9090
- ffi_type_float @52 rva 0x90b0
- ffi_type_longdouble @53 rva 0x9070
- ffi_type_pointer @54 rva 0x90d0
- ffi_type_sint16 @55 rva 0x9170
- ffi_type_sint32 @56 rva 0x9130
- ffi_type_sint64 @57 rva 0x90f0
- ffi_type_sint8 @58 rva 0x91b0
- ffi_type_uint16 @59 rva 0x9190
- ffi_type_uint32 @60 rva 0x9150
- ffi_type_uint64 @61 rva 0x9110
- ffi_type_uint8 @62 rva 0x91d0
- ffi_type_void @63 rva 0x91f0

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
