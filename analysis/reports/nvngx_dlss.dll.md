# nvngx_dlss.dll

## Identity

- path: `./Minecraft26.63GDK/nvngx_dlss.dll`
- size: 54779504 bytes
- sha256: `8707e53b26c68c606b98bf31c223485ff30d310a261b1a36d48b2eaabc1507ec`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0xef3f0
- alignment: section 0x1000, file 0x200
- timestamp: 1769028738
- TLS: true
- x64 exception-directory functions: 2814
- relocation blocks (approx): 598

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x12444c | 0x400 | 0x124600 | XR |
| .rdata | 0x126000 | 0x87fd38 | 0x124a00 | 0x87fe00 | R |
| .data | 0x9a6000 | 0x2aada4c | 0x9a4800 | 0x2a8ca00 | RW |
| .pdata | 0x3454000 | 0x83e8 | 0x3431200 | 0x8400 | R |
| _RDATA | 0x345d000 | 0xf4 | 0x3439600 | 0x200 | R |
| .rsrc | 0x345e000 | 0x528 | 0x3439800 | 0x600 | R |
| .reloc | 0x345f000 | 0x175c | 0x3439e00 | 0x1800 | R |

## Imports

| library | functions | delay |
|---|---|---|
| VERSION.dll | 3 | no |
| ADVAPI32.dll | 3 | no |
| USER32.dll | 1 | no |
| KERNEL32.dll | 114 | no |

## Exports

- NGX_SNIPPETS_GetRequiredDriverSupport @1 rva 0x83c00
- NVSDK_NGX_CUDA_CreateFeature @2 rva 0xc8ee0
- NVSDK_NGX_CUDA_CreateFeature1 @3 rva 0xc8f00
- NVSDK_NGX_CUDA_EvaluateFeature @4 rva 0xc9030
- NVSDK_NGX_CUDA_GetFeatureRequirements @5 rva 0xc9180
- NVSDK_NGX_CUDA_Init @6 rva 0xc91c0
- NVSDK_NGX_CUDA_Init_Ext @7 rva 0xc92e0
- NVSDK_NGX_CUDA_Init_Ext1 @8 rva 0xc9400
- NVSDK_NGX_CUDA_PopulateParameters_Impl @9 rva 0xc9530
- NVSDK_NGX_CUDA_ReleaseFeature @10 rva 0xc9580
- NVSDK_NGX_CUDA_Shutdown @11 rva 0xc9590
- NVSDK_NGX_CUDA_Shutdown1 @12 rva 0xc95a0
- NVSDK_NGX_D3D11_CreateFeature @13 rva 0x45160
- NVSDK_NGX_D3D11_EvaluateFeature @14 rva 0x452c0
- NVSDK_NGX_D3D11_GetFeatureRequirements @15 rva 0x45420
- NVSDK_NGX_D3D11_GetScratchBufferSize @16 rva 0x45460
- NVSDK_NGX_D3D11_Init @17 rva 0x45480
- NVSDK_NGX_D3D11_Init_Ext @18 rva 0x455a0
- NVSDK_NGX_D3D11_PopulateParameters_Impl @19 rva 0x456d0
- NVSDK_NGX_D3D11_ReleaseFeature @20 rva 0x45720
- NVSDK_NGX_D3D11_Shutdown @21 rva 0x45730
- NVSDK_NGX_D3D11_Shutdown1 @22 rva 0x45740
- NVSDK_NGX_D3D12_CreateFeature @23 rva 0x46a00
- NVSDK_NGX_D3D12_EvaluateFeature @24 rva 0x46b70
- NVSDK_NGX_D3D12_GetFeatureRequirements @25 rva 0x45420
- NVSDK_NGX_D3D12_GetScratchBufferSize @26 rva 0x45460
- NVSDK_NGX_D3D12_Init @27 rva 0x46cd0
- NVSDK_NGX_D3D12_Init_Ext @28 rva 0x46df0
- NVSDK_NGX_D3D12_PopulateParameters_Impl @29 rva 0x46f20
- NVSDK_NGX_D3D12_ReleaseFeature @30 rva 0x46f70
- NVSDK_NGX_D3D12_Shutdown @31 rva 0x46f80
- NVSDK_NGX_D3D12_Shutdown1 @32 rva 0x46f90
- NVSDK_NGX_DirectSR_Create @33 rva 0x483d0
- NVSDK_NGX_DirectSR_Destroy @34 rva 0x488b0
- NVSDK_NGX_DirectSR_Execute @35 rva 0x48960
- NVSDK_NGX_DirectSR_Init @36 rva 0x48c70
- NVSDK_NGX_DirectSR_Query @37 rva 0x48cd0
- NVSDK_NGX_GetAPIVersion @38 rva 0x83cf0
- NVSDK_NGX_GetApplicationId @39 rva 0x83d00
- NVSDK_NGX_GetDriverVersion @40 rva 0x83d10
- NVSDK_NGX_GetDriverVersionEx @41 rva 0x83d20
- NVSDK_NGX_GetGPUArchitecture @42 rva 0x83d80
- NVSDK_NGX_GetSnippetVersion @43 rva 0x83d90
- NVSDK_NGX_SetInfoCallback @44 rva 0x83da0
- NVSDK_NGX_SetOverrideStatusCallback @45 rva 0x83db0
- NVSDK_NGX_SetTelemetryEvaluateCallback @46 rva 0x374e0
- NVSDK_NGX_VULKAN_CreateFeature @47 rva 0xc79c0
- NVSDK_NGX_VULKAN_CreateFeature1 @48 rva 0xc79e0
- NVSDK_NGX_VULKAN_EvaluateFeature @49 rva 0xc79f0
- NVSDK_NGX_VULKAN_GetFeatureDeviceExtensionRequirements @50 rva 0xc7b50
- NVSDK_NGX_VULKAN_GetFeatureInstanceExtensionRequirements @51 rva 0xc7b80
- NVSDK_NGX_VULKAN_GetFeatureRequirements @52 rva 0xc7ba0
- NVSDK_NGX_VULKAN_GetScratchBufferSize @53 rva 0x45460
- NVSDK_NGX_VULKAN_Init @54 rva 0xc7be0
- NVSDK_NGX_VULKAN_Init_Ext @55 rva 0xc7d30
- NVSDK_NGX_VULKAN_Init_Ext2 @56 rva 0xc7e80
- NVSDK_NGX_VULKAN_PopulateParameters_Impl @57 rva 0xc7fd0
- NVSDK_NGX_VULKAN_ReleaseFeature @58 rva 0xc8020
- NVSDK_NGX_VULKAN_Shutdown @59 rva 0xc8030
- NVSDK_NGX_VULKAN_Shutdown1 @60 rva 0xc8040

## Portability

- category: **F** (Unportable)
- rationale: vendor GPU upscaler; optional, needs investigation for Linux
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
