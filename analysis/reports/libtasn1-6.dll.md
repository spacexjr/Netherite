# libtasn1-6.dll

## Identity

- path: `./Minecraft26.63GDK/libtasn1-6.dll`
- size: 113467 bytes
- sha256: `95821132a7d4ea90f7c37540118ad1459809ff23162d6dc3d5600b15755a644b`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x1e4c10000
- entry point RVA: 0x11f0
- alignment: section 0x1000, file 0x200
- timestamp: 1768142987
- TLS: true
- TLS callbacks: 0xde10, 0xddf0
- x64 exception-directory functions: 196
- relocation blocks (approx): 52

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x14230 | 0x400 | 0x14400 | XR |
| .data | 0x16000 | 0xe0 | 0x14800 | 0x200 | RW |
| .rdata | 0x17000 | 0x3c40 | 0x14a00 | 0x3e00 | R |
| .pdata | 0x1b000 | 0x930 | 0x18800 | 0xa00 | R |
| .xdata | 0x1c000 | 0x864 | 0x19200 | 0xa00 | R |
| .bss | 0x1d000 | 0xd20 | 0x0 | 0x0 | RW |
| .edata | 0x1e000 | 0x4eb | 0x19c00 | 0x600 | R |
| .idata | 0x1f000 | 0x86c | 0x1a200 | 0xa00 | R |
| .tls | 0x20000 | 0x10 | 0x1ac00 | 0x200 | RW |
| .reloc | 0x21000 | 0x20c | 0x1ae00 | 0x400 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 17 | no |
| msvcrt.dll | 44 | no |

## Exports

- asn1_array2tree @1 rva 0xbd90
- asn1_bit_der @2 rva 0x43f0
- asn1_check_version @3 rva 0xd960
- asn1_copy_node @4 rva 0xd830
- asn1_create_element @5 rva 0xc3b0
- asn1_decode_simple_ber @6 rva 0x8d80
- asn1_decode_simple_der @7 rva 0x8d60
- asn1_delete_element @8 rva 0xc0d0
- asn1_delete_structure @9 rva 0xc0b0
- asn1_delete_structure2 @10 rva 0xc0c0
- asn1_der_coding @11 rva 0x4510
- asn1_der_decoding @12 rva 0x8560
- asn1_der_decoding2 @13 rva 0x7280
- asn1_der_decoding_element @14 rva 0x8580
- asn1_der_decoding_startEnd @15 rva 0x85d0
- asn1_dup_node @16 rva 0xd940
- asn1_encode_simple_der @17 rva 0x4110
- asn1_expand_any_defined_by @18 rva 0x86e0
- asn1_expand_octet_string @19 rva 0x8a80
- asn1_find_node @20 rva 0xa4a0
- asn1_find_structure_from_oid @21 rva 0xd720
- asn1_get_bit_der @22 rva 0x71a0
- asn1_get_length_ber @23 rva 0x64f0
- asn1_get_length_der @24 rva 0x5df0
- asn1_get_object_id_der @25 rva 0x7160
- asn1_get_octet_der @26 rva 0x70a0
- asn1_get_tag_der @27 rva 0x6180
- asn1_length_der @28 rva 0x4030
- asn1_number_of_elements @29 rva 0xd6b0
- asn1_object_id_der @30 rva 0x4370
- asn1_octet_der @31 rva 0x4050
- asn1_parser2array @32 rva 0x3900
- asn1_parser2tree @33 rva 0x37a0
- asn1_perror @34 rva 0xa280
- asn1_print_structure @35 rva 0xc810
- asn1_read_node_value @36 rva 0xa250
- asn1_read_tag @37 rva 0xa0f0
- asn1_read_value @38 rva 0xa0d0
- asn1_read_value_type @39 rva 0x9bd0
- asn1_strerror @40 rva 0xa2f0
- asn1_write_value @41 rva 0x9220

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
