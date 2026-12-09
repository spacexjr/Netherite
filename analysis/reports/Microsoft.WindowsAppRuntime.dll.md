# Microsoft.WindowsAppRuntime.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.WindowsAppRuntime.dll`
- size: 2336288 bytes
- sha256: `8d593c4374b193b18ba37b8be8cce093ae4f247423c127ee9c09a63ded3dbb64`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x116ef0
- alignment: section 0x1000, file 0x200
- timestamp: 3091611029
- TLS: true
- x64 exception-directory functions: 5491
- relocation blocks (approx): 1389

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x151bfd | 0x400 | 0x151c00 | XR |
| .rdata | 0x153000 | 0xcdb02 | 0x152000 | 0xcdc00 | R |
| .data | 0x221000 | 0x42d0 | 0x21fc00 | 0x1c00 | RW |
| .pdata | 0x226000 | 0x10164 | 0x221800 | 0x10200 | R |
| .didat | 0x237000 | 0x1a8 | 0x231a00 | 0x200 | RW |
| .detourc | 0x238000 | 0x21f0 | 0x231c00 | 0x2200 | R |
| .detourd | 0x23b000 | 0x18 | 0x233e00 | 0x200 | RW |
| .rsrc | 0x23c000 | 0x4c0 | 0x234000 | 0x600 | R |
| .reloc | 0x23d000 | 0x3648 | 0x234600 | 0x3800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| ADVAPI32.dll | 36 | no |
| KERNEL32.dll | 146 | no |
| USERENV.dll | 1 | no |
| USER32.dll | 6 | no |
| ole32.dll | 22 | no |
| SHLWAPI.dll | 5 | no |
| api-ms-win-core-path-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 4 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 2 | no |
| XmlLite.dll | 2 | no |
| OLEAUT32.dll | 35 | no |
| api-ms-win-ro-typeresolution-l1-1-0.dll | 2 | no |
| api-ms-win-power-setting-l1-1-1.dll | 2 | no |
| api-ms-win-power-base-l1-1-0.dll | 2 | no |
| api-ms-win-core-synch-l1-2-0.dll | 4 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 3 | no |
| api-ms-win-appmodel-runtime-l1-1-1.dll | 2 | no |
| RoMetadata.dll | 1 | no |
| api-ms-win-crt-string-l1-1-0.dll | 3 | no |
| api-ms-win-crt-locale-l1-1-0.dll | 2 | no |
| api-ms-win-crt-private-l1-1-0.dll | 50 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 5 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-sysinfo-l1-2-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 2 | no |
| api-ms-win-core-localization-l1-2-0.dll | 3 | no |
| api-ms-win-core-file-l1-1-0.dll | 2 | no |
| api-ms-win-core-synch-l1-1-0.dll | 4 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 2 | no |
| api-ms-win-core-util-l1-1-0.dll | 2 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 2 | no |
| api-ms-win-core-processthreads-l1-1-1.dll | 1 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-memory-l1-1-0.dll | 2 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 1 | no |
| api-ms-win-crt-runtime-l1-1-0.dll | 2 | no |
| Microsoft.Internal.FrameworkUdk.dll | 43 | yes |
| SHELL32.dll | 8 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- <ordinal-only> @1 rva 0x114a00
- DllCanUnloadNow @2 rva 0x10fc50
- DllGetActivationFactory @3 rva 0x10fd20
- DllGetClassObject @4 rva 0x10d270
- GetSecurityDescriptorForAppContainerNames @5 rva 0x6600
- MddAddPackageDependency @6 rva 0x715a0
- MddDeletePackageDependency @7 rva 0x71520
- MddGetGenerationId @8 rva 0x72020
- MddGetIdForPackageDependencyContext @9 rva 0x71c60
- MddGetPackageGraphRevisionId @10 rva 0x71f50
- MddGetResolvedPackageFullNameForPackageDependency @11 rva 0x718c0
- MddGetResolvedPackageFullNameForPackageDependency2 @12 rva 0x71a90
- MddLifetimeManagementGC @13 rva 0x6e670
- MddLifetimeManagementTestInitialize @14 rva 0x6de70
- MddRemovePackageDependency @15 rva 0x71860
- MddTryCreatePackageDependency @16 rva 0x71400
- MsixInstallLicenses @17 rva 0x99150
- WindowsAppRuntime_EnsureIsLoaded @18 rva 0x9290
- WindowsAppRuntime_IsSelfContained @19 rva 0x7fd00
- WindowsAppRuntime_VersionInfo_MSIX_Framework_PackageFamilyName_Get @20 rva 0x801f0
- WindowsAppRuntime_VersionInfo_MSIX_Main_PackageFamilyName_Get @21 rva 0x80300
- WindowsAppRuntime_VersionInfo_TestInitialize @22 rva 0x80410

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
