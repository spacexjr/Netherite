# Microsoft.Graphics.Display.dll

## Identity

- path: `./Minecraft26.63GDK/Microsoft.Graphics.Display.dll`
- size: 227400 bytes
- sha256: `beea28a58956970b59a4308ad5a5d409677e4123c426576e6a97d8839221b5c9`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_GUI
- image base: 0x180000000
- entry point RVA: 0x17c0
- alignment: section 0x1000, file 0x1000
- timestamp: 234089277
- TLS: false
- x64 exception-directory functions: 743
- relocation blocks (approx): 70

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x1f954 | 0x1000 | 0x20000 | XR |
| fothk | 0x21000 | 0x1000 | 0x21000 | 0x1000 | XR |
| .rdata | 0x22000 | 0xb84c | 0x22000 | 0xc000 | R |
| .data | 0x2e000 | 0x14a0 | 0x2e000 | 0x1000 | RW |
| .pdata | 0x30000 | 0x22d4 | 0x2f000 | 0x3000 | R |
| .didat | 0x33000 | 0x168 | 0x32000 | 0x1000 | RW |
| .rsrc | 0x34000 | 0x570 | 0x33000 | 0x1000 | R |
| .reloc | 0x35000 | 0x31c | 0x34000 | 0x1000 | R |

## Imports

| library | functions | delay |
|---|---|---|
| api-ms-win-crt-runtime-l1-1-0.dll | 15 | no |
| api-ms-win-crt-string-l1-1-0.dll | 2 | no |
| api-ms-win-crt-stdio-l1-1-0.dll | 1 | no |
| api-ms-win-core-libraryloader-l1-2-0.dll | 10 | no |
| api-ms-win-core-synch-l1-1-0.dll | 15 | no |
| api-ms-win-core-heap-l1-1-0.dll | 3 | no |
| api-ms-win-core-errorhandling-l1-1-0.dll | 3 | no |
| api-ms-win-core-processthreads-l1-1-0.dll | 2 | no |
| api-ms-win-core-localization-l1-2-0.dll | 1 | no |
| api-ms-win-core-debug-l1-1-0.dll | 3 | no |
| api-ms-win-core-handle-l1-1-0.dll | 1 | no |
| api-ms-win-core-string-l1-1-0.dll | 2 | no |
| api-ms-win-core-profile-l1-1-0.dll | 1 | no |
| api-ms-win-core-sysinfo-l1-1-0.dll | 2 | no |
| api-ms-win-core-interlocked-l1-1-0.dll | 3 | no |
| api-ms-win-core-rtlsupport-l1-1-0.dll | 3 | no |
| api-ms-win-core-fibers-l1-1-0.dll | 4 | no |
| api-ms-win-core-util-l1-1-0.dll | 1 | no |
| Microsoft.Internal.FrameworkUdk.dll | 5 | no |
| api-ms-win-crt-heap-l1-1-0.dll | 5 | no |
| api-ms-win-core-libraryloader-l1-2-1.dll | 1 | no |
| api-ms-win-core-threadpool-l1-2-0.dll | 5 | no |
| api-ms-win-core-file-l1-1-0.dll | 3 | no |
| api-ms-win-core-windowserrorreporting-l1-1-0.dll | 1 | no |
| api-ms-win-core-synch-l1-2-0.dll | 2 | no |
| api-ms-win-core-memory-l1-1-0.dll | 2 | no |
| api-ms-win-core-winrt-l1-1-0.dll | 1 | yes |
| Microsoft.UI.Windowing.Core.dll | 6 | yes |
| api-ms-win-shcore-scaling-l1-1-1.dll | 1 | yes |
| api-ms-win-core-winrt-error-l1-1-0.dll | 5 | yes |
| OLEAUT32.dll | 4 | yes |
| api-ms-win-shcore-stream-winrt-l1-1-0.dll | 1 | yes |
| ext-ms-win-rtcore-ntuser-sysparams-l1-1-0.dll | 7 | yes |
| ext-ms-win-rtcore-ntuser-window-ext-l1-1-0.dll | 3 | yes |
| dxgi.dll | 1 | yes |
| api-ms-win-core-winrt-error-l1-1-1.dll | 1 | yes |
| api-ms-win-core-com-l1-1-0.dll | 2 | yes |
| api-ms-win-core-com-l1-1-1.dll | 1 | yes |

Notable imported symbols:

- `CreateDXGIFactory`

## Exports

- DllCanUnloadNow @1 rva 0x9d00
- DllGetActivationFactory @2 rva 0x9db0

## Portability

- category: **C** (NativeCpp)
- rationale: COM/C++ ABI, WinRT or Chromium/UI stack; needs C/C++ compatibility work
- priority: 100

## Status

- analysis: parsed
- implementation: not started
- validation: none
