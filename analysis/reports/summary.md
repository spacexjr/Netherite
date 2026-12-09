# Netherite — analysis summary

- target: `./Minecraft26.63GDK`
- executables: 1
- DLLs: 88
- parsed modules: 89
- parse failures: 0
- imported functions: 14697
- x64 exception-directory functions: 1286793
- dependency edges: 1301
- unresolved imports: 180

## Classification

| category | modules |
|---|---|
| A — compatible | 40 |
| B — reimplementable | 4 |
| C — native C/C++ | 38 |
| D — GDK dependent | 4 |
| E — external service | 2 |
| F — unportable/blocked | 1 |

## Next analysis targets (by priority)

- `Minecraft.Windows.exe` — priority 0, category B
- `libHttpClient.GDK.dll` — priority 10, category D
- `Xcurl.dll` — priority 10, category D
- `XCurl.dll` — priority 10, category D
- `xcurl_real.dll` — priority 10, category B
- `cohtml.WindowsDesktop.dll` — priority 20, category C
- `cohtml_icuuc.dll` — priority 20, category C
- `fmod.dll` — priority 20, category C
- `v8.dll` — priority 20, category C
- `v8_libbase.dll` — priority 20, category C
- `v8_libplatform.dll` — priority 20, category C
- `v8_zlib.dll` — priority 20, category A
- `Microsoft.UI.Composition.OSSupport.dll` — priority 30, category C
- `Microsoft.UI.Designer.dll` — priority 30, category C
- `Microsoft.UI.dll` — priority 30, category C
