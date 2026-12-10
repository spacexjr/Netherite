// target: Minecraft.Windows.exe
// sha256: 882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8

// =========================================================
// request: 0x14e938e54
// function: FUN_14e938e54 @ 14e938e54 (body 14e938e54..14e93915f)
// =========================================================

/* WARNING: Function: _guard_dispatch_icall replaced with injection: guard_dispatch_icall */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

int FUN_14e938e54(ulonglong param_1,longlong param_2)

{
  byte bVar1;
  ulonglong uVar2;
  ulonglong uVar3;
  int iVar4;
  char *pcVar5;
  
  iVar4 = 0;
  AcquireSRWLockExclusive(0x152876700);
  bVar1 = (byte)param_1;
  uVar2 = param_1 & 1;
  uVar3 = param_1 & 1;
  if ((_DAT_152876720 != 0) || (iVar4 = FUN_14e938dc0(), -1 < iVar4)) {
    if (_DAT_152876728 == 2) {
      param_1 = param_1 | 8;
    }
    if (_DAT_152876730 == 0) {
      _DAT_152876730 = GetProcAddress(_DAT_152876720,"QueryApiImpl");
    }
    if (_DAT_152876738 == (code *)0x0) {
      _DAT_152876738 = (code *)GetProcAddress(_DAT_152876720,"InitializeApiImpl");
    }
    if (_DAT_152876740 == (code *)0x0) {
      _DAT_152876740 = (code *)GetProcAddress(_DAT_152876720,"InitializeApiImplEx");
    }
    if (_DAT_152876748 == (code *)0x0) {
      _DAT_152876748 = (code *)GetProcAddress(_DAT_152876720,"InitializeApiImplEx2");
    }
    if (_DAT_152876750 == (code *)0x0) {
      _DAT_152876750 = (code *)GetProcAddress(_DAT_152876720,"XErrorReport");
    }
    if (_DAT_152876758 == (code *)0x0) {
      _DAT_152876758 = (code *)GetProcAddress(_DAT_152876720,"UninitializeApiImpl");
    }
    if ((_DAT_152876730 == 0) ||
       ((((_DAT_152876738 == (code *)0x0 && (_DAT_152876740 == (code *)0x0)) &&
         (_DAT_152876748 == (code *)0x0)) ||
        ((_DAT_152876750 == (code *)0x0 || (_DAT_152876758 == (code *)0x0)))))) {
      iVar4 = -0x76dbfeff;
    }
    else {
      if ((_DAT_152876740 == (code *)0x0) && (uVar2 != 0)) {
        pcVar5 = "XGameRuntimeInitialize must be called before making this call.";
        iVar4 = -0x76dbff00;
      }
      else if ((DAT_152876708 == '\0') || ((DAT_152876709 != 0 && (uVar3 == 0)))) {
        if (_DAT_152876748 == (code *)0x0) {
          if (_DAT_152876740 == (code *)0x0) {
            iVar4 = (*_DAT_152876738)(0x6336,0x2712);
          }
          else {
            iVar4 = (*_DAT_152876740)(0x633600002712,0x65f400001ea9,param_1 | 2);
          }
        }
        else {
          iVar4 = (*_DAT_152876748)(0x633600002712,0x65f400001ea9,param_1 | 2,param_2);
        }
        if (iVar4 < 0) goto LAB_14e93913c;
        if ((_DAT_152876748 != (code *)0x0) || (param_2 == 0)) {
          DAT_152876708 = '\x01';
          DAT_152876709 = bVar1 & 1;
          goto LAB_14e93913c;
        }
        if (_DAT_152876758 != (code *)0x0) {
          (*_DAT_152876758)();
        }
        pcVar5 = "XGameRuntime is outdated and does not support these initialization options.";
        iVar4 = -0x76dbff00;
      }
      else {
        if (param_2 == 0) goto LAB_14e93913c;
        if (_DAT_152876748 != (code *)0x0) {
          iVar4 = (*_DAT_152876748)(0x633600002712,0x65f400001ea9,param_1 | 6,param_2);
          goto LAB_14e93913c;
        }
        pcVar5 = "XGameRuntime is outdated and does not support these initialization options.";
        iVar4 = -0x76dbfef6;
      }
      (*_DAT_152876750)(iVar4,pcVar5);
    }
  }
LAB_14e93913c:
  ReleaseSRWLockExclusive(0x152876700);
  return iVar4;
}



// =========================================================
// request: 0x14e938cf4
// function: FUN_14e938cf4 @ 14e938cf4 (body 14e938cf4..14e938dbe)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14e938cf4(undefined1 *param_1)

{
  int iVar1;
  longlong lVar2;
  undefined1 auStack_248 [32];
  undefined1 auStack_228 [528];
  ulonglong uStack_18;
  
  uStack_18 = _DAT_15230a0c0 ^ (ulonglong)auStack_248;
  *param_1 = 0;
  iVar1 = GetModuleFileNameW(0,auStack_228,0x104);
  if (iVar1 == 0) {
    GetLastError();
  }
  else {
    lVar2 = func_0x00014eec72a0(auStack_228,0x5c);
    if (lVar2 != 0) {
      *(undefined2 *)(lVar2 + 2) = 0;
      iVar1 = func_0x00014eec7690(auStack_228,0x104,PTR_u_xgameruntime_dll_15230a008);
      if (iVar1 == 0) {
        iVar1 = GetFileAttributesW(auStack_228);
        *param_1 = iVar1 != -1;
      }
    }
  }
  FUN_14e951a00(uStack_18 ^ (ulonglong)auStack_248);
  return;
}



// =========================================================
// request: 0x14e938dc0
// function: FUN_14e938dc0 @ 14e938dc0 (body 14e938dc0..14e938e53)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

uint FUN_14e938dc0(void)

{
  char cVar1;
  int iVar2;
  undefined8 uVar3;
  char acStackX_8 [32];
  
  if (_DAT_152876720 != 0) {
    return 0;
  }
  if (_DAT_152876728 == 0) {
    acStackX_8[0] = '\0';
    iVar2 = FUN_14e938cf4(acStackX_8);
    if (((iVar2 < 0) || (acStackX_8[0] == '\0')) || (cVar1 = FUN_14e938cbc(), cVar1 == '\0')) {
      _DAT_152876728 = 1;
      goto LAB_14e938e19;
    }
    _DAT_152876728 = 2;
  }
  else {
LAB_14e938e19:
    if (_DAT_152876728 != 2) {
      uVar3 = 0x800;
      goto LAB_14e938e2d;
    }
  }
  uVar3 = 0xa00;
LAB_14e938e2d:
  _DAT_152876720 = LoadLibraryExW(PTR_u_xgameruntime_dll_15230a008,0,uVar3);
  return ~-(uint)(_DAT_152876720 != 0) & 0x89240101;
}



// =========================================================
// request: 0x14e9365ac
// function: FUN_14e9365ac @ 14e9365ac (body 14e9365ac..14e936629)
// =========================================================

/* WARNING: Function: _guard_dispatch_icall replaced with injection: guard_dispatch_icall */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

ulonglong FUN_14e9365ac(undefined8 param_1,undefined8 param_2,undefined8 param_3)

{
  uint uVar1;
  ulonglong uVar2;
  
  if ((DAT_152876708 == '\0') && (uVar2 = FUN_14e938e54(1), (int)uVar2 < 0)) {
    return uVar2;
  }
  uVar1 = (*_DAT_152876730)(param_1,param_2,param_3);
  uVar2 = (ulonglong)uVar1;
  if ((uVar1 == 0x80040154) && (uVar2 = 0x89240107, _DAT_152876750 != (code *)0x0)) {
    (*_DAT_152876750)(0x89240107,
                      "XGameRuntime is missing required dependencies, run GamingRepair.exe to resolve."
                     );
  }
  return uVar2;
}



// =========================================================
// request: 0x14e9360c8
// function: FUN_14e9360c8 @ 14e9360c8 (body 14e9360c8..14e936163)
// =========================================================

/* WARNING: Function: _guard_dispatch_icall replaced with injection: guard_dispatch_icall */

int FUN_14e9360c8(undefined8 param_1,undefined4 param_2,undefined8 param_3,undefined8 param_4)

{
  int iVar1;
  longlong *plStack_18;
  undefined8 uStack_10;
  
  uStack_10 = 0xfffffffffffffffe;
  plStack_18 = (longlong *)0x0;
  iVar1 = FUN_14e9365ac(&UNK_14eec80d0,&UNK_14eec80d0,&plStack_18);
  if (-1 < iVar1) {
    iVar1 = (**(code **)(*plStack_18 + 0x90))(plStack_18,param_1,param_2,param_3,param_4);
    (**(code **)(*plStack_18 + 0x10))();
  }
  return iVar1;
}



// =========================================================
// request: 0x140074fd0
// function: FUN_140074fd0 @ 140074fd0 (body 140074fd0..1400751e3)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8
FUN_140074fd0(undefined8 param_1,undefined8 param_2,undefined8 param_3,undefined4 param_4)

{
  code *pcVar1;
  int iVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  undefined1 auVar5 [16];
  undefined1 auStack_e8 [64];
  undefined1 uStack_a8;
  uint7 uStack_a7;
  undefined8 uStack_a0;
  undefined *puStack_98;
  undefined8 **ppuStack_90;
  undefined4 auStack_58 [2];
  char *pcStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  undefined8 uStack_38;
  undefined4 uStack_2c;
  undefined8 *puStack_28;
  undefined8 uStack_20;
  
  uStack_20 = 0xfffffffffffffffe;
  uStack_48 = param_2;
  uStack_40 = param_1;
  uStack_38 = param_3;
  uStack_2c = param_4;
  if (_DAT_1528c0c18 == 0) {
    _DAT_1528c0c18 = GetCurrentProcess();
    GetProcessTimes(_DAT_1528c0c18,&DAT_1528c0c20,&uStack_a8,auStack_58,&puStack_28);
    _DAT_1528c0c28 = _DAT_1528c0c20;
  }
  GetSystemTimeAsFileTime(&uStack_a8);
  auVar5._0_8_ = ((double)(uStack_a7 >> 0x18 | _DAT_14efc6b00) - _DAT_14efc6b10) +
                 (double)(_DAT_14efc6ae0 & CONCAT71(uStack_a7,uStack_a8) | _DAT_14efc6af0);
  auVar5._8_8_ = ((double)(_DAT_1528c0c28 >> 0x20 | _UNK_14efc6b08) - _UNK_14efc6b18) +
                 (double)(_UNK_14efc6ae8 & _DAT_1528c0c28 | _UNK_14efc6af8);
  auVar5 = divpd(auVar5,_DAT_14efc6b20);
  _DAT_1528c15a8 = auVar5._0_8_ - auVar5._8_8_;
  iVar2 = func_0x00014eec7180(0,2);
  if (iVar2 < 0) {
    auStack_58[0] = 0x196d;
    pcStack_50 = 
    "D:\\a\\_work\\1\\s\\build\\gamecore_x64_desktop\\vcpkg_installed\\x64-windows\\include\\winrt/base.h"
    ;
    FUN_140075f10(iVar2,auStack_58);
    pcVar1 = (code *)swi(3);
    uVar4 = (*pcVar1)();
    return uVar4;
  }
  func_0x00014eec5cd0(0x10008,L"",0x1f40030203b30000,0x10);
  puVar3 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x28);
  if (puVar3 == (undefined8 *)0x0) {
    FUN_1409bc760(0x28);
  }
  *puVar3 = 0;
  puVar3[1] = 0;
  puVar3[2] = 0;
  puVar3[3] = 0;
  *puVar3 = &UNK_14efc6c30;
  puVar3[4] = 0;
  uStack_a8 = 0;
  uStack_a0 = 0;
  puStack_98 = &UNK_14efc6b30;
  ppuStack_90 = &puStack_28;
  puStack_28 = puVar3;
  FUN_140079680(auStack_e8,&uStack_a8);
  FUN_14007a7e0(puVar3,auStack_e8,uStack_40,uStack_48,uStack_38,uStack_2c);
  if (puStack_98 != (undefined *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&puStack_98);
  }
  if (puStack_28 != (undefined8 *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_28,1);
  }
  func_0x00014eec5ce0();
  return 0;
}



// =========================================================
// request: 0x14eea61cc
// function: FUN_14eea61cc @ 14eea61cc (body 14eea61cc..14eea633b)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

ulonglong FUN_14eea61cc(void)

{
  bool bVar1;
  char cVar2;
  undefined1 uVar3;
  undefined2 uVar4;
  int iVar5;
  uint uVar6;
  longlong *plVar7;
  undefined8 uVar8;
  ulonglong unaff_RBX;
  
  cVar2 = FUN_14e935d44(1);
  if (cVar2 == '\0') {
    FUN_14e951d8c(7);
  }
  else {
    bVar1 = false;
    uVar3 = FUN_14e935ce4();
    unaff_RBX = CONCAT71((int7)(unaff_RBX >> 8),uVar3);
    if (_DAT_1528766b8 != 1) {
      if (_DAT_1528766b8 == 0) {
        _DAT_1528766b8 = 1;
        iVar5 = func_0x00014eec77a0(&UNK_14f9a43d0,&UNK_14f9a43f0);
        if (iVar5 != 0) {
          return 0xff;
        }
        func_0x00014eec7790(&UNK_14f99ffa0,&UNK_14f9a4348);
        _DAT_1528766b8 = 2;
      }
      else {
        bVar1 = true;
      }
      FUN_14e935d20(uVar3);
      plVar7 = (longlong *)func_0x00014eea6434();
      if ((*plVar7 != 0) && (cVar2 = FUN_14e935c4c(plVar7), cVar2 != '\0')) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(0,2);
      }
      plVar7 = (longlong *)func_0x00014eea643c();
      if ((*plVar7 != 0) && (cVar2 = FUN_14e935c4c(plVar7), cVar2 != '\0')) {
        func_0x00014eec77c0(*plVar7);
      }
      uVar4 = FUN_14e951ce0();
      uVar8 = func_0x00014eec7760();
      uVar6 = FUN_140074fd0(&IMAGE_DOS_HEADER_140000000,0,uVar8,uVar4);
      unaff_RBX = (ulonglong)uVar6;
      cVar2 = FUN_14e951d1c();
      if (cVar2 != '\0') {
        if (!bVar1) {
          func_0x00014eec7700();
        }
        FUN_14e935d80(1,0);
        return unaff_RBX;
      }
      goto LAB_14eea632d;
    }
  }
  FUN_14e951d8c(7);
LAB_14eea632d:
  func_0x00014eec74a0(unaff_RBX & 0xffffffff);
                    /* WARNING: Subroutine does not return */
  _exit(unaff_RBX & 0xffffffff);
}



// =========================================================
// request: 0x14e935d44
// function: FUN_14e935d44 @ 14e935d44 (body 14e935d44..14e935d7d)
// =========================================================

undefined1 FUN_14e935d44(int param_1)

{
  char cVar1;
  
  if (param_1 == 0) {
    DAT_1528766c8 = 1;
  }
  FUN_14e951a20();
  cVar1 = FUN_14ea8b9d0();
  if (cVar1 != '\0') {
    cVar1 = FUN_14ea8b9d0();
    if (cVar1 != '\0') {
      return 1;
    }
    FUN_14ea8b9d0(0);
  }
  return 0;
}



// =========================================================
// request: 0x14e951d8c
// function: FUN_14e951d8c @ 14e951d8c (body 14e951d8c..14e951ed6)
// =========================================================

void FUN_14e951d8c(undefined4 param_1)

{
  code *pcVar1;
  int iVar2;
  int iVar3;
  longlong lVar4;
  undefined1 *puVar5;
  undefined8 unaff_retaddr;
  undefined8 uStackX_10;
  undefined1 auStackX_18 [8];
  undefined1 auStackX_20 [8];
  undefined1 auStack_5c8 [8];
  undefined1 auStack_5c0 [232];
  undefined1 auStack_4d8 [152];
  undefined1 *puStack_440;
  undefined8 uStack_3e0;
  
  iVar2 = IsProcessorFeaturePresent(0x17);
  puVar5 = auStack_5c8;
  if (iVar2 != 0) {
    pcVar1 = (code *)swi(0x29);
    (*pcVar1)(param_1);
    puVar5 = auStack_5c0;
  }
  *(undefined8 *)(puVar5 + -8) = 0x14e951dc0;
  func_0x00014e951cd4(3);
  *(undefined8 *)(puVar5 + -8) = 0x14e951dd1;
  memset(auStack_4d8,0,0x4d0);
  *(undefined8 *)(puVar5 + -8) = 0x14e951ddb;
  RtlCaptureContext(auStack_4d8);
  *(undefined8 *)(puVar5 + -8) = 0x14e951df5;
  lVar4 = RtlLookupFunctionEntry(uStack_3e0,&uStackX_10,0);
  if (lVar4 != 0) {
    *(undefined8 *)(puVar5 + 0x38) = 0;
    *(undefined1 **)(puVar5 + 0x30) = auStackX_18;
    *(undefined1 **)(puVar5 + 0x28) = auStackX_20;
    *(undefined1 **)(puVar5 + 0x20) = auStack_4d8;
    *(undefined8 *)(puVar5 + -8) = 0x14e951e39;
    RtlVirtualUnwind(0,uStackX_10,uStack_3e0,lVar4);
  }
  puStack_440 = auStackX_18 + -0x10;
  *(undefined8 *)(puVar5 + -8) = 0x14e951e6b;
  memset(puVar5 + 0x50,0,0x98);
  *(undefined8 *)(puVar5 + 0x60) = unaff_retaddr;
  *(undefined4 *)(puVar5 + 0x50) = 0x40000015;
  *(undefined4 *)(puVar5 + 0x54) = 1;
  *(undefined8 *)(puVar5 + -8) = 0x14e951e8d;
  iVar2 = IsDebuggerPresent();
  *(undefined1 **)(puVar5 + 0x40) = puVar5 + 0x50;
  *(undefined1 **)(puVar5 + 0x48) = auStack_4d8;
  *(undefined8 *)(puVar5 + -8) = 0x14e951eaa;
  SetUnhandledExceptionFilter(0);
  *(undefined8 *)(puVar5 + -8) = 0x14e951eb5;
  iVar3 = UnhandledExceptionFilter(puVar5 + 0x40);
  if ((iVar3 == 0) && (iVar2 != 1)) {
    *(undefined8 *)(puVar5 + -8) = 0x14e951ec6;
    func_0x00014e951cd4(3);
  }
  return;
}



