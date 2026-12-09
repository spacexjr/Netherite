# MRM.dll

## Identity

- path: `./Minecraft26.63GDK/MRM.dll`
- size: 305184 bytes
- sha256: `e2ebeb81f0363519745ac7bb9098ada5259d24c02b68466e6fbbf1fc80944666`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x32df0
- alignment: section 0x1000, file 0x200
- timestamp: 2457370076
- TLS: true
- x64 exception-directory functions: 917
- relocation blocks (approx): 241

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x38c8c | 0x400 | 0x38e00 | XR |
| .rdata | 0x3a000 | 0xaa5c | 0x39200 | 0xac00 | R |
| .data | 0x45000 | 0x12f0 | 0x43e00 | 0x600 | RW |
| .pdata | 0x47000 | 0x2afc | 0x44400 | 0x2c00 | R |
| .rsrc | 0x4a000 | 0x518 | 0x47000 | 0x600 | R |
| .reloc | 0x4b000 | 0x96c | 0x47600 | 0xa00 | R |

## Imports

| library | functions | delay |
|---|---|---|
| KERNEL32.dll | 80 | no |
| ole32.dll | 2 | no |
| ADVAPI32.dll | 5 | no |
| api-ms-win-core-path-l1-1-0.dll | 3 | no |
| USER32.dll | 1 | no |
| api-ms-win-crt-private-l1-1-0.dll | 31 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 2 | no |

## Exports

- MrmAllocateBuffer @1 rva 0x6fe0
- MrmCreateResourceContext @2 rva 0x62b0
- MrmCreateResourceManager @3 rva 0x5fe0
- MrmDestroyResourceContext @4 rva 0x67b0
- MrmDestroyResourceManager @5 rva 0x6290
- MrmFreeQualifierNamesOrValues @6 rva 0x6390
- MrmFreeResource @7 rva 0x4c80
- MrmGetAllQualifierNames @8 rva 0x6630
- MrmGetChildResourceMap @9 rva 0x67e0
- MrmGetFilePathFromName @10 rva 0x7010
- MrmGetQualifier @11 rva 0x6680
- MrmGetResourceCount @12 rva 0x69d0
- MrmLoadEmbeddedResource @13 rva 0x6b40
- MrmLoadEmbeddedResourceFromResourceUri @14 rva 0x6ba0
- MrmLoadStringOrEmbeddedFromResourceUri @15 rva 0x6e20
- MrmLoadStringOrEmbeddedResource @16 rva 0x6c00
- MrmLoadStringOrEmbeddedResourceByIndex @17 rva 0x6eb0
- MrmLoadStringOrEmbeddedResourceByIndexWithQualifierValues @18 rva 0x6f40
- MrmLoadStringOrEmbeddedResourceWithQualifierValues @19 rva 0x6cf0
- MrmLoadStringResource @20 rva 0x6a80
- MrmLoadStringResourceFromResourceUri @21 rva 0x6ae0
- MrmSetQualifier @22 rva 0x6760

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
