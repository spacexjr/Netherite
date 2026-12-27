# Boot Graphics Status

## Date
2026-12-27

## What works
- Vulkan renderer: `--graphics-test` renders 60 frames OK.
- PE maps and executes entry point.
- Window creation path reached: `RegisterClassExW` and `CreateWindowExW` are called.
- WinRT `RoGetActivationFactory` and `ActivateInstance` return S_OK.
- GDK `QueryApiImpl` returns S_OK for most IIDs.
- Mutex/condvar runtime works (recursive lock enabled for deadlock avoidance).
- Null/heap call targets redirected to ret page via segv handler.
- TLS helper hook installed and functional.

## What does not work
- Real game window never appears. The PE uses WinUI/XAML (`Microsoft.UI.Xaml`) to create the window, not `CreateWindowExW` in the `--enter` path. `ShowWindow` is never called.
- WinRT `RoGetActivationFactory` decodes class names as garbage (HSTRING layout mismatch).
- GDK `QueryApiImpl` returns `REGDB_E_CLASSNOTREG` for GUID `0x14eec80c0` (f767a48c-...).
- Generic interface slot 3 (offset 0x18) of GDK objects is not implemented.
- `cohtml`/web UI layer not mapped.

## Next step
Patch the PE to use `CreateWindowExW` + `ShowWindow` instead of the WinUI/XAML window creation path. The runtime already implements both functions. If the window appears and the game renders, keep the patch. If the game depends on other WinUI features, implement them incrementally.

## Update: window now shown
- `create_window_ex_w` now calls `XMapWindow` before returning. The X11 window is created and mapped (visible) even when `ShowWindow` is not called by the PE.
- Build and tests pass (267 tests).
