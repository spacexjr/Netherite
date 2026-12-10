// target: Minecraft.Windows.exe
// call tree roots: 0x14eea6340

// =========================================================
// depth 0 | entry @ 14eea6340 | size 18
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

ulonglong entry(void)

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
  
  FUN_14eea6354();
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
// depth 1 | FUN_14eea6354 @ 14eea6354 | size 175
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14eea6354(void)

{
  uint uVar1;
  ulonglong uStackX_8;
  uint uStackX_10;
  undefined4 uStackX_14;
  ulonglong auStack_18 [2];
  
  if (_DAT_15230a0c0 == 0x2b992ddfa232) {
    uStackX_8 = 0;
    GetSystemTimeAsFileTime(&uStackX_8);
    auStack_18[0] = uStackX_8;
    uVar1 = GetCurrentThreadId();
    auStack_18[0] = auStack_18[0] ^ uVar1;
    uVar1 = GetCurrentProcessId();
    auStack_18[0] = auStack_18[0] ^ uVar1;
    QueryPerformanceCounter(&uStackX_10);
    _DAT_15230a0c0 =
         ((ulonglong)uStackX_10 << 0x20 ^ CONCAT44(uStackX_14,uStackX_10) ^ auStack_18[0] ^
         (ulonglong)auStack_18) & 0xffffffffffff;
    if (_DAT_15230a0c0 == 0x2b992ddfa232) {
      _DAT_15230a0c0 = 0x2b992ddfa233;
    }
  }
  _DAT_15230a100 = ~_DAT_15230a0c0;
  return;
}



