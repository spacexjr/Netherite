# Microsoft.DirectManipulation.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.DirectManipulation.dll`
- size: 661536 bytes
- sha256: `145e851e593fc898156958a4a4637847065200f24143b8fd9bc918703f2e2431`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x17b0
- alignment: section 0x1000, file 0x1000
- timestamp: 1147614929
- TLS: true
- x64 exception-directory functions: 1532
- relocation blocks (approx): 498

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x6ebcc | 0x1000 | 0x6f000 | XR |
| fothk | 0x70000 | 0x1000 | 0x70000 | 0x1000 | XR |
| .rdata | 0x71000 | 0x1cde0 | 0x71000 | 0x1d000 | R |
| .data | 0x8e000 | 0x27a0 | 0x8e000 | 0x1000 | RW |
| .pdata | 0x91000 | 0x47d0 | 0x8f000 | 0x5000 | R |
| .didat | 0x96000 | 0x118 | 0x94000 | 0x1000 | RW |
| .rsrc | 0x97000 | 0x7510 | 0x95000 | 0x8000 | R |
| .reloc | 0x9f000 | 0x13d0 | 0x9d000 | 0x2000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 18 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 6 | no |
| api-ms-win-core-synch-l1-1-0.dll | 20 | no |
| api-ms-win-core-heap-l1-1-0.dll | 6 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 9 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 1 | no |
| api-ms-win-core-profile-l1-1-0.dll | 2 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 2 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 2 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 4 | no |
| api-ms-win-crt-string-l1-1-0.dll | 1 | no |
| api-ms-win-crt-filesystem-l1-1-0.dll | 1 | no |
| api-ms-win-crt-math-l1-1-0.dll | 13 | no |
| ntdll.dll | 4 | no |
| api-ms-win-core-winrt-error-l1-1-0.dll | 2 | no |
| api-ms-win-eventing-provider-l1-1-0.dll | 4 | no |
| api-ms-win-core-synch-l1-2-0.dll | 3 | no |
| api-ms-win-core-winrt-string-l1-1-0.dll | 3 | no |
| api-ms-win-eventing-classicprovider-l1-1-0.dll | 6 | no |
| api-ms-win-rtcore-ntuser-window-l1-1-0.dll | 24 | no |
| api-ms-win-core-com-l1-1-0.dll | 5 | no |
| api-ms-win-rtcore-ntuser-synch-l1-1-0.dll | 1 | no |
| api-ms-win-core-processthreads-l1-1-3.dll | 1 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 4 | no |
| api-ms-win-ntuser-sysparams-l1-1-0.dll | 3 | no |
| api-ms-win-core-registry-l1-1-0.dll | 3 | no |
| api-ms-win-ntuser-rectangle-l1-1-0.dll | 2 | no |
| api-ms-win-core-errorhandling-l1-1-2.dll | 1 | no |
| dcompi.dll | 1 | no |
| api-ms-win-crt-utility-l1-1-0.dll | 1 | no |
| api-ms-win-rtcore-ntuser-wmpointer-l1-1-0.dll | 3 | no |
| api-ms-win-core-largeinteger-l1-1-0.dll | 1 | no |
| api-ms-win-core-delayload-l1-1-1.dll | 1 | no |
| api-ms-win-core-delayload-l1-1-0.dll | 1 | no |
| Microsoft.InputStateManager.dll | 7 | no |
| api-ms-win-core-featurestaging-l1-1-0.dll | 4 | yes |
| api-ms-win-shcore-scaling-l1-1-1.dll | 1 | yes |
| ext-ms-win-ntuser-windowstation-l1-1-0.dll | 2 | yes |
| ext-ms-win-ntuser-keyboard-l1-1-0.dll | 1 | yes |
| ext-ms-win-rtcore-gdi-devcaps-l1-1-0.dll | 1 | yes |
| ext-ms-win-dwmapi-ext-l1-1-0.dll | 2 | yes |
| ext-ms-win-rtcore-ntuser-sysparams-l1-1-0.dll | 1 | yes |
| ext-ms-win-rtcore-ntuser-dc-access-l1-1-0.dll | 2 | yes |
| NInput.dll | 12 | yes |

Notable imported symbols:

- `CoCreateInstance`

## Exports

- ?InitializeDManipHook@@YAHKPEAX@Z @1 rva 0x97e0
- DllCanUnloadNow @2 rva 0xa620
- DllGetActivationFactory @3 rva 0xa6a0
- DllGetClassObject @4 rva 0xa8b0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
