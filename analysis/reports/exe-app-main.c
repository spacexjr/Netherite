// target: Minecraft.Windows.exe
// sha256: 882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8

// =========================================================
// request: 0x14007a7e0
// function: FUN_14007a7e0 @ 14007a7e0 (body 14007a7e0..14007d04c)
// =========================================================

/* WARNING: Removing unreachable block (ram,0x00014007c18d) */
/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8
FUN_14007a7e0(longlong param_1,longlong *param_2,undefined8 *param_3,undefined8 param_4,
             undefined8 param_5,undefined4 param_6)

{
  undefined8 *puVar1;
  int *piVar2;
  code *pcVar3;
  code *pcVar4;
  short sVar5;
  int iVar6;
  undefined4 uVar7;
  undefined8 uVar8;
  longlong lVar9;
  longlong lVar10;
  ulonglong uVar11;
  ulonglong uVar12;
  char *****pppppcVar13;
  char *pcVar14;
  undefined8 *puVar15;
  char *******pppppppcVar16;
  ulonglong uVar17;
  longlong lVar18;
  ulonglong uVar19;
  char *pcVar20;
  char *******pppppppcVar21;
  int *piVar22;
  longlong *plVar23;
  char ******ppppppcVar24;
  uint uVar25;
  longlong lVar26;
  undefined8 *puVar27;
  char *******pppppppcVar28;
  bool bVar29;
  undefined1 auStack_5d0 [216];
  undefined1 auStack_4f8 [4];
  undefined4 uStack_4f4;
  code *pcStack_4f0;
  undefined8 uStack_4c8;
  wchar_t *pwStack_4b8;
  undefined8 uStack_4a8;
  undefined8 uStack_4a0;
  longlong lStack_498;
  ulonglong uStack_490;
  undefined8 uStack_488;
  longlong lStack_480;
  longlong lStack_478;
  longlong lStack_470;
  ulonglong uStack_468;
  char ******ppppppcStack_398;
  char *pcStack_390;
  undefined8 uStack_388;
  undefined4 uStack_380;
  char *******pppppppcStack_378;
  undefined8 uStack_370;
  undefined8 *puStack_330;
  undefined8 *puStack_328;
  code *pcStack_320;
  code *pcStack_318;
  undefined8 uStack_310;
  int *piStack_308;
  undefined8 *puStack_300;
  int *piStack_2f8;
  undefined8 *puStack_2f0;
  undefined8 *puStack_2e8;
  undefined8 *puStack_2e0;
  undefined8 *puStack_2d8;
  int iStack_2d0;
  int iStack_2cc;
  int iStack_2c8;
  int iStack_2c4;
  char *******pppppppcStack_2c0;
  char *pcStack_2b8;
  undefined8 uStack_2b0;
  undefined4 uStack_2a8;
  undefined8 *puStack_2a0;
  undefined8 *puStack_298;
  undefined8 *puStack_290;
  undefined8 *puStack_288;
  ulonglong uStack_278;
  longlong lStack_270;
  longlong lStack_268;
  char *******pppppppcStack_260;
  undefined8 uStack_258;
  longlong lStack_250;
  char cStack_248;
  char ******ppppppcStack_240;
  char *******pppppppcStack_238;
  undefined *puStack_230;
  code *pcStack_228;
  char *pcStack_220;
  undefined8 uStack_218;
  undefined8 uStack_208;
  undefined8 uStack_200;
  longlong lStack_1f8;
  longlong lStack_1f0;
  undefined8 uStack_1e8;
  longlong lStack_1e0;
  longlong lStack_1d8;
  longlong lStack_1d0;
  code *pcStack_1c0;
  char *pcStack_1b8;
  char ******ppppppcStack_1b0;
  undefined8 *puStack_1a8;
  char *******pppppppcStack_1a0;
  char *******pppppppcStack_198;
  code *pcStack_190;
  char *******pppppppcStack_188;
  undefined4 uStack_180;
  undefined4 uStack_17c;
  longlong lStack_170;
  longlong alStack_168 [2];
  char cStack_158;
  longlong *plStack_148;
  longlong lStack_140;
  char *******pppppppcStack_138;
  char *******pppppppcStack_130;
  char *******pppppppcStack_128;
  undefined8 *puStack_120;
  char *****pppppcStack_118;
  ulonglong uStack_110;
  char *******pppppppcStack_100;
  undefined8 uStack_f8;
  undefined8 uStack_f0;
  char ******ppppppcStack_e8;
  undefined8 *puStack_e0;
  char *******pppppppcStack_d8;
  longlong lStack_d0;
  longlong lStack_c8;
  ulonglong uStack_c0;
  byte bStack_b8;
  undefined1 uStack_b7;
  undefined1 uStack_b6;
  undefined1 uStack_b5;
  undefined4 uStack_b4;
  undefined4 uStack_b0;
  char cStack_a8;
  longlong lStack_98;
  undefined8 *puStack_90;
  uint uStack_84;
  char *******pppppppcStack_80;
  undefined8 *puStack_78;
  undefined8 uStack_70;
  
  uStack_70 = 0xfffffffffffffffe;
  _DAT_1528cc480 = 0x424544524f434b21;
  lStack_98 = param_1;
  puStack_78 = param_3;
  iVar6 = func_0x00014e93662c();
  if (iVar6 < 0) goto LAB_14007c8fa;
  plStack_148 = param_2;
  if (DAT_1528c1098 == '\0') {
    _DAT_1528c1080 = 0;
    uRam00000001528c1088 = 0;
    _DAT_1528c1070 = 0;
    uRam00000001528c1078 = 0;
    _DAT_1528c1060 = 0;
    uRam00000001528c1068 = 0;
    _DAT_1528c1090 = 0;
    DAT_1528c1098 = '\x01';
    iVar6 = FUN_14e936794(1,&DAT_1528c1060);
    if (-1 < iVar6) goto LAB_14007a88f;
    uStack_f8 = (char *******)CONCAT44(uStack_f8._4_4_,iVar6);
    uStack_f0 = (undefined8 *)&UNK_14efcc3e0;
    ppppppcStack_e8 = (char ******)CONCAT71(ppppppcStack_e8._1_7_,1);
    FUN_1400797d0(auStack_5d0,&uStack_f8);
    FUN_140079950(&uStack_4a8,auStack_5d0);
  }
  else {
LAB_14007a88f:
    lStack_478 = 0;
    lStack_470 = 0;
    uStack_488 = 0;
    lStack_480 = 0;
    lStack_498 = 0;
    uStack_490 = 0;
    uStack_4a8 = (char *****)0x0;
    uStack_4a0 = 0;
    uStack_468 = 1;
  }
  ppppppcStack_398 = (char ******)0xbea68a4498d601b;
  pcStack_390 = "-";
  uStack_388 = 1;
  uStack_380 = 0x55;
  pcStack_320 = FUN_1400aa6d0;
  pcStack_318 = FUN_1403afb90;
  pppppppcVar28 = &ppppppcStack_398;
  FUN_1403afac0(&uStack_4a8,2,0x2d,&pcStack_320,pppppppcVar28);
  lVar9 = lStack_478;
  if ((uStack_468 & 1) == 0) {
    if (lStack_480 != 0) {
      for (lVar26 = lStack_480; lVar26 != lVar9; lVar26 = lVar26 + 0x40) {
        FUN_14009c590(&lStack_480,lVar26);
      }
      uVar19 = lStack_470 - lStack_480;
      lVar9 = lStack_480;
      if (0xfff < uVar19) {
        lVar9 = *(longlong *)(lStack_480 + -8);
        if (0x1f < (ulonglong)((lStack_480 + -8) - lVar9)) goto LAB_14007ca77;
        uVar19 = uVar19 | 0x27;
      }
      thunk_FUN_140392840(lVar9,uVar19);
      lStack_480 = 0;
      lStack_478 = 0;
      lStack_470 = 0;
    }
    FUN_14009c650(&lStack_498);
  }
  FUN_1403c01f0(&UNK_14efc6e60);
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_98,&uStack_310);
  uStack_258 = uStack_310;
  lStack_250 = 0;
  cStack_248 = '\0';
  FUN_140342d60(&uStack_258);
  uStack_84 = 0;
  uVar8 = GetCommandLineW();
  lVar9 = CommandLineToArgvW(uVar8,&uStack_84);
  uVar25 = uStack_84;
  uVar19 = (ulonglong)(int)uStack_84;
  puStack_298 = (undefined8 *)0x0;
  puStack_290 = (undefined8 *)0x0;
  puStack_288 = (undefined8 *)0x0;
  if (uVar19 != 0) {
    if (-1 < (int)uStack_84) {
      if (uStack_84 < 0x80) {
        puVar27 = (undefined8 *)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar19 * 0x20);
        if (puVar27 == (undefined8 *)0x0) {
          FUN_1409bc760();
          puVar27 = (undefined8 *)0x0;
        }
      }
      else {
        lVar26 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                           (PTR_DAT_15233e1a8,uVar19 * 0x20 + 0x27);
        if (lVar26 == 0) {
          FUN_1409bc760();
        }
        puVar27 = (undefined8 *)(lVar26 + 0x27U & 0xffffffffffffffe0);
        puVar27[-1] = lVar26;
      }
      puStack_288 = puVar27 + uVar19 * 4;
      puStack_290 = puVar27;
      if ((uVar19 & 7) != 0) {
        uVar17 = 0;
        do {
          *puStack_290 = 0;
          puStack_290[1] = 0;
          puStack_290[2] = 0;
          puStack_290[3] = 0xf;
          puStack_290 = puStack_290 + 4;
          uVar17 = uVar17 + 1;
        } while ((uVar25 & 7) != uVar17);
        uVar19 = uVar19 - uVar17;
      }
      if (7 < uVar25) {
        do {
          *puStack_290 = 0;
          puStack_290[1] = 0;
          puStack_290[2] = 0;
          puStack_290[3] = 0xf;
          puStack_290[4] = 0;
          puStack_290[5] = 0;
          puStack_290[6] = 0;
          puStack_290[7] = 0xf;
          puStack_290[8] = 0;
          puStack_290[9] = 0;
          puStack_290[10] = 0;
          puStack_290[0xb] = 0xf;
          puStack_290[0xc] = 0;
          puStack_290[0xd] = 0;
          puStack_290[0xe] = 0;
          puStack_290[0xf] = 0xf;
          puStack_290[0x10] = 0;
          puStack_290[0x11] = 0;
          puStack_290[0x12] = 0;
          puStack_290[0x13] = 0xf;
          puStack_290[0x14] = 0;
          puStack_290[0x15] = 0;
          puStack_290[0x16] = 0;
          puStack_290[0x17] = 0xf;
          puStack_290[0x18] = 0;
          puStack_290[0x19] = 0;
          puStack_290[0x1a] = 0;
          puStack_290[0x1b] = 0xf;
          puStack_290[0x1c] = 0;
          puStack_290[0x1d] = 0;
          puStack_290[0x1e] = 0;
          puStack_290[0x1f] = 0xf;
          puStack_290 = puStack_290 + 0x20;
          uVar19 = uVar19 - 8;
        } while (uVar19 != 0);
      }
      lVar26 = (longlong)(int)uStack_84;
      uStack_278 = 0;
      lStack_270 = 0;
      lStack_268 = 0;
      puStack_298 = puVar27;
      if (lVar26 == 0) {
        uVar19 = 0;
      }
      else {
        if ((int)uStack_84 < 0) goto LAB_14007cb4e;
        lVar18 = lVar26 * 8;
        if (uStack_84 < 0x200) {
          uVar19 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,lVar18);
          if (uVar19 == 0) {
            FUN_1409bc760(lVar18);
            uVar19 = 0;
          }
        }
        else {
          lVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,lVar18 + 0x27);
          if (lVar10 == 0) {
            FUN_1409bc760(lVar18 + 0x27);
          }
          uVar19 = lVar10 + 0x27U & 0xffffffffffffffe0;
          *(longlong *)(uVar19 - 8) = lVar10;
        }
        lVar26 = uVar19 + lVar26 * 8;
        uStack_278 = uVar19;
        lStack_268 = lVar26;
        memset(uVar19,0,lVar18);
        lStack_270 = lVar26;
      }
      goto LAB_14007ad24;
    }
    FUN_140075b60();
LAB_14007cb4e:
    FUN_140075b60();
LAB_14007cb54:
    iVar6 = FUN_140075720();
LAB_14007cb5a:
    iVar6 = FUN_140075f10(iVar6,&pcStack_1c0);
LAB_14007cb69:
    iVar6 = FUN_140075f10(iVar6,&pcStack_228);
LAB_14007cb78:
    iVar6 = FUN_140075f10(iVar6,&pcStack_228);
LAB_14007cb87:
    iVar6 = FUN_140075f10(iVar6,&pcStack_1c0);
LAB_14007cb96:
    FUN_140075f10(iVar6,&pcStack_228);
LAB_14007cba5:
    uStack_f8 = (char *******)0x0;
    uStack_f0 = (undefined8 *)((ulonglong)uStack_f0 & 0xffffffffffffff00);
    FUN_1403b1f00(&DAT_1528c1488);
LAB_14007cbc3:
    if ((char)uStack_f0 == '\x01') {
      FUN_1403b1f00(uStack_f8);
    }
    ppppppcVar24 = (char ******)PeekMessageW_exref;
    pppppppcStack_d8 = (char *******)0x0;
    lStack_d0 = 0;
    ppppppcStack_e8 = (char ******)0x0;
    puStack_e0 = (undefined8 *)0x0;
    uStack_f8 = (char *******)0x0;
    uStack_f0 = (undefined8 *)0x0;
    do {
      pppppppcVar28 = (char *******)CONCAT44((int)((ulonglong)pppppppcVar28 >> 0x20),1);
      iVar6 = PeekMessageW(&uStack_f8,0,0,0,pppppppcVar28);
      if (iVar6 != 0) {
        bVar29 = false;
        do {
          while( true ) {
            uVar7 = (undefined4)((ulonglong)pppppppcVar28 >> 0x20);
            if ((int)uStack_f0 != 0x12) break;
            pppppppcVar28 = (char *******)CONCAT44(uVar7,1);
            iVar6 = PeekMessageW(&uStack_f8,0,0,0,pppppppcVar28);
            bVar29 = true;
            if (iVar6 == 0) goto LAB_14007cca7;
          }
          TranslateMessage(&uStack_f8);
          DispatchMessageW(&uStack_f8);
          pppppppcVar28 = (char *******)CONCAT44(uVar7,1);
          iVar6 = PeekMessageW(&uStack_f8,0,0,0,pppppppcVar28);
        } while (iVar6 != 0);
        if (bVar29) goto LAB_14007cca7;
      }
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    } while( true );
  }
  uStack_278 = 0;
  lStack_270 = 0;
  lStack_268 = 0;
  uVar19 = 0;
LAB_14007ad24:
  for (uVar25 = 0; (int)uVar25 < (int)uStack_84; uVar25 = uVar25 + 1) {
    uVar17 = (ulonglong)uVar25;
    lVar26 = *(longlong *)(lVar9 + uVar17 * 8);
    if (lVar26 == 0) {
      uStack_4a8 = (char *****)0x0;
      uStack_4a0 = 0;
      lStack_498 = 0;
      uStack_490 = 0xf;
    }
    else {
      uVar7 = wcslen(lVar26);
      FUN_14076a080(&uStack_4a8,lVar26,uVar7);
    }
    plVar23 = puStack_298 + uVar17 * 4;
    if (plVar23 == &uStack_4a8) {
      if (0xf < uStack_490) {
        uVar12 = uStack_490 + 1;
        pppppcVar13 = uStack_4a8;
        if (0xfff < uVar12) {
          pppppcVar13 = (char *****)uStack_4a8[-1];
          if (0x1f < (ulonglong)((longlong)uStack_4a8 + (-8 - (longlong)pppppcVar13)))
          goto LAB_14007ca77;
          uVar12 = uStack_490 + 0x28;
        }
        thunk_FUN_140392840(pppppcVar13,uVar12);
      }
    }
    else {
      uVar12 = plVar23[3];
      if (0xf < uVar12) {
        lVar26 = *plVar23;
        uVar11 = uVar12 + 1;
        lVar18 = lVar26;
        if (0xfff < uVar11) {
          lVar18 = *(longlong *)(lVar26 + -8);
          if (0x1f < (ulonglong)((lVar26 + -8) - lVar18)) goto LAB_14007ca77;
          uVar11 = uVar12 + 0x28;
        }
        thunk_FUN_140392840(lVar18,uVar11);
      }
      plVar23[2] = 0;
      plVar23[3] = 0xf;
      *(undefined1 *)plVar23 = 0;
      *(undefined4 *)plVar23 = (undefined4)uStack_4a8;
      *(undefined4 *)((longlong)plVar23 + 4) = uStack_4a8._4_4_;
      *(undefined4 *)(plVar23 + 1) = (undefined4)uStack_4a0;
      *(undefined4 *)((longlong)plVar23 + 0xc) = uStack_4a0._4_4_;
      plVar23[2] = lStack_498;
      plVar23[3] = uStack_490;
    }
    if ((ulonglong)puStack_298[uVar17 * 4 + 3] < 0x10) {
      puVar27 = puStack_298 + uVar17 * 4;
    }
    else {
      puVar27 = (undefined8 *)puStack_298[uVar17 * 4];
    }
    *(undefined8 **)(uVar19 + uVar17 * 8) = puVar27;
  }
  LocalFree(lVar9);
  FUN_1403c1ed0(auStack_5d0,uStack_84,uVar19);
  FUN_1403c60c0(auStack_5d0);
  ppppppcVar24 = (char ******)&uStack_4a8;
  GetModuleFileNameA(0,ppppppcVar24,0x104);
  pppppcStack_118 = (char *****)0x0;
  uStack_110 = 0;
  pppppppcStack_128 = (char *******)0x0;
  puStack_120 = (undefined8 *)0x0;
  pppppcVar13 = (char *****)strlen(ppppppcVar24);
  if ((longlong)pppppcVar13 < 0) {
    FUN_140075720();
    goto LAB_14007ca97;
  }
  if (pppppcVar13 < (char *****)0x10) {
    pppppppcVar16 = (char *******)&pppppppcStack_128;
    uVar19 = 0xf;
  }
  else {
    uVar17 = (ulonglong)pppppcVar13 | 0xf;
    uVar19 = 0x16;
    if (0x16 < uVar17) {
      uVar19 = uVar17;
    }
    if (uVar17 < 0xfff) {
      pppppppcVar16 =
           (char *******)
           (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar19 + 1);
      if (pppppppcVar16 == (char *******)0x0) {
        FUN_1409bc760(uVar19 + 1);
        pppppppcVar16 = (char *******)0x0;
      }
    }
    else {
      ppppppcVar24 = (char ******)
                     (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar19 + 0x28)
      ;
      if (ppppppcVar24 == (char ******)0x0) {
        FUN_1409bc760(uVar19 + 0x28);
      }
      pppppppcVar16 = (char *******)((longlong)ppppppcVar24 + 0x27U & 0xffffffffffffffe0);
      pppppppcVar16[-1] = ppppppcVar24;
    }
    pppppppcStack_128 = pppppppcVar16;
  }
  pppppcStack_118 = pppppcVar13;
  uStack_110 = uVar19;
  memcpy(pppppppcVar16,&uStack_4a8,pppppcVar13);
  uVar7 = (undefined4)((ulonglong)pppppppcVar28 >> 0x20);
  *(char *)((longlong)pppppppcVar16 + (longlong)pppppcVar13) = '\0';
  if (pppppcStack_118 == (char *****)0x0) {
LAB_14007b03d:
    uStack_f8 = (char *******)0x0;
    uStack_f0 = (undefined8 *)0x0;
    pppppppcVar28 = (char *******)&uStack_f8;
    uVar17 = 0xf;
    pppppcVar13 = (char *****)0x0;
    pppppppcVar21 = pppppppcStack_128;
    uVar19 = uStack_110;
  }
  else {
    if (uStack_110 < 0x10) {
      pppppppcVar16 = (char *******)&pppppppcStack_128;
    }
    else {
      pppppppcVar16 = pppppppcStack_128;
    }
    pcVar20 = (char *)((longlong)pppppppcVar16 + (longlong)pppppcStack_118);
    pcVar14 = (char *)thunk_FUN_14e93bc50(pppppppcVar16,pcVar20,0x5c);
    uVar19 = uStack_110;
    pppppppcVar21 = pppppppcStack_128;
    uVar7 = (undefined4)((ulonglong)pppppppcVar28 >> 0x20);
    pppppcVar13 = (char *****)(pcVar14 + (1 - (longlong)pppppppcVar16));
    if (pppppcStack_118 < pcVar14 + (1 - (longlong)pppppppcVar16)) {
      pppppcVar13 = pppppcStack_118;
    }
    if (pcVar14 == pcVar20) goto LAB_14007b03d;
    uStack_f8 = (char *******)0x0;
    uStack_f0 = (undefined8 *)0x0;
    if ((longlong)pppppcVar13 < 0) goto LAB_14007cb54;
    if (pppppcVar13 < (char *****)0x10) {
      pppppppcVar28 = (char *******)&uStack_f8;
      uVar17 = 0xf;
    }
    else {
      uVar12 = (ulonglong)pppppcVar13 | 0xf;
      uVar17 = 0x16;
      if (0x16 < uVar12) {
        uVar17 = uVar12;
      }
      if (uVar12 < 0xfff) {
        pppppppcVar28 =
             (char *******)
             (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar17 + 1);
        if (pppppppcVar28 == (char *******)0x0) {
          FUN_1409bc760(uVar17 + 1);
          pppppppcVar28 = (char *******)0x0;
        }
      }
      else {
        ppppppcVar24 = (char ******)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                 (PTR_DAT_15233e1a8,uVar17 + 0x28);
        if (ppppppcVar24 == (char ******)0x0) {
          FUN_1409bc760(uVar17 + 0x28);
        }
        pppppppcVar28 = (char *******)((longlong)ppppppcVar24 + 0x27U & 0xffffffffffffffe0);
        pppppppcVar28[-1] = ppppppcVar24;
      }
      uStack_f8 = pppppppcVar28;
    }
  }
  if (uVar19 < 0x10) {
    pppppppcVar21 = (char *******)&pppppppcStack_128;
  }
  ppppppcStack_e8 = (char ******)pppppcVar13;
  puStack_e0 = (undefined8 *)uVar17;
  memcpy(pppppppcVar28,pppppppcVar21,pppppcVar13);
  *(char *)((longlong)pppppppcVar28 + (longlong)pppppcVar13) = '\0';
  if (0xf < uStack_110) {
    uVar19 = uStack_110 + 1;
    pppppppcVar28 = pppppppcStack_128;
    if (0xfff < uVar19) {
      pppppppcVar28 = (char *******)pppppppcStack_128[-1];
      if ((char *)0x1f < (char *)((longlong)pppppppcStack_128 + (-8 - (longlong)pppppppcVar28)))
      goto LAB_14007ca77;
      uVar19 = uStack_110 + 0x28;
    }
    thunk_FUN_140392840(pppppppcVar28,uVar19);
  }
  pppppcStack_118 = (char *****)ppppppcStack_e8;
  uStack_110 = (ulonglong)puStack_e0;
  pppppppcStack_128 = uStack_f8;
  puStack_120 = uStack_f0;
  pppppppcVar28 = (char *******)&pppppppcStack_128;
  if (0xf < puStack_e0) {
    pppppppcVar28 = uStack_f8;
  }
  SetCurrentDirectoryA(pppppppcVar28);
  lVar26 = lStack_98;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_98,auStack_5d0);
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar26,&iStack_2d0,&param_6);
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar26,&uStack_f8);
  pppppppcVar28 = uStack_f8;
  uStack_f8 = (char *******)0x0;
  lVar9 = *(longlong *)(lVar26 + 0x18);
  *(char ********)(lVar26 + 0x18) = pppppppcVar28;
  if ((lVar9 != 0) &&
     ((*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9,1), uStack_f8 != (char *******)0x0)) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_f8,1);
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_98,auStack_4f8,puStack_78);
  uStack_4f4 = 3;
  pcStack_4f0 = FUN_14007dbb0;
  pwStack_4b8 = L"Bedrock";
  uStack_4c8 = 6;
  sVar5 = RegisterClassExW(auStack_4f8);
  if (sVar5 != 0) {
    pppppppcVar28 = (char *******)CONCAT44(uVar7,iStack_2d0);
    lStack_140 = CreateWindowExW(0,L"Bedrock",L"Minecraft",0xcf0000,pppppppcVar28,iStack_2cc,
                                 iStack_2c8 - iStack_2d0,iStack_2c4 - iStack_2cc,0,0,puStack_78,
                                 lStack_98);
    if (lStack_140 != 0) {
      puVar27 = (undefined8 *)
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x138);
      if (puVar27 == (undefined8 *)0x0) {
        FUN_1409bc760(0x138);
      }
      plVar23 = plStack_148;
      puVar27[1] = 0x100000001;
      *puVar27 = &UNK_14efc99a0;
      pppppppcStack_378 = (char *******)0x0;
      uStack_370 = 0;
      puStack_78 = puVar27;
      if (*plStack_148 == 0) {
        pppppppcStack_378 = (char *******)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(plStack_148,&pppppppcStack_378);
        pppppppcStack_378 = (char *******)*plVar23;
      }
      *plVar23 = 0;
      puVar27 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x60)
      ;
      if (puVar27 == (undefined8 *)0x0) {
        FUN_1409bc760(0x60);
      }
      piVar2 = (int *)(puVar27 + 1);
      puVar27[1] = 0x100000001;
      *puVar27 = &UNK_14efc99e0;
      puVar1 = puVar27 + 2;
      uStack_f8 = (char *******)0x0;
      uStack_f0 = (undefined8 *)0x0;
      if (pppppppcStack_378 == (char *******)0x0) {
        puVar27[2] = &UNK_14efc9a00;
        puVar27[3] = 0;
        puVar27[4] = 0;
        pppppppcVar16 = (char *******)0x0;
        puVar15 = puStack_78;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pppppppcStack_378,&uStack_f8);
        puVar15 = puStack_78;
        uStack_f8 = pppppppcStack_378;
        pppppppcStack_378 = (char *******)0x0;
        puVar27[2] = &UNK_14efc9a00;
        puVar27[3] = 0;
        puVar27[4] = 0;
        if (uStack_f8 == (char *******)0x0) {
          pppppppcVar16 = (char *******)0x0;
        }
        else {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_f8,puVar27 + 3);
          pppppppcVar16 = uStack_f8;
        }
      }
      puVar27[3] = pppppppcVar16;
      puVar27[0xb] = 0;
      LOCK();
      *(int *)(puVar27 + 1) = *(int *)(puVar27 + 1) + 1;
      UNLOCK();
      piVar22 = (int *)((longlong)puVar27 + 0xc);
      puVar15[2] = &UNK_14effbf20;
      puVar15[6] = 0;
      puVar15[7] = 0;
      puVar15[3] = 0;
      puVar15[4] = 0;
      *(undefined1 *)(puVar15 + 5) = 0;
      LOCK();
      *(int *)(puVar27 + 1) = *(int *)(puVar27 + 1) + 1;
      UNLOCK();
      puVar15[6] = puVar1;
      puVar15[7] = puVar27;
      LOCK();
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      puStack_330 = puVar1;
      puStack_328 = puVar27;
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
        LOCK();
        *piVar22 = *piVar22 + -1;
        UNLOCK();
        if (*piVar22 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
        }
      }
      ppppppcStack_240 = (char ******)(puVar15 + 2);
      *(undefined1 *)(puVar15 + 9) = 0;
      puVar15[2] = &UNK_14efc6e70;
      puVar15[8] = &UNK_14efc6eb0;
      puStack_2f0 = puVar15 + 10;
      puVar15[10] = 0;
      puVar15[0xb] = 0;
      *(undefined1 *)(puVar15 + 0xc) = 0;
      puVar15[0xd] = 0;
      puVar15[0xe] = 0;
      puVar15[0xf] = 0;
      puVar15[0x10] = 0;
      puVar15[0x11] = 0;
      puVar15[0x12] = lStack_140;
      *(undefined1 *)(puVar15 + 0x13) = 0;
      puStack_2e8 = puVar15 + 0x14;
      puVar15[0x14] = 0;
      puVar15[0x15] = 0;
      puVar15[0x16] = 0;
      puVar15[0x17] = 0xf;
      puStack_2e0 = puVar15 + 0x18;
      puVar15[0x18] = 0;
      puVar15[0x19] = 0;
      puVar15[0x1a] = 0;
      puVar15[0x1b] = 0xf;
      puVar15[0x1e] = 0;
      puVar15[0x1f] = 0;
      puVar15[0x1c] = 0;
      puVar15[0x1d] = 0;
      puVar15[0x20] = 0;
      piStack_308 = piVar2;
      piStack_2f8 = piVar22;
      puVar15 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x10)
      ;
      if (puVar15 == (undefined8 *)0x0) {
        FUN_1409bc760(0x10);
      }
      puStack_2a0 = puStack_78 + 0x1c;
      puVar15[1] = 0;
      puStack_78[0x1c] = puVar15;
      *puVar15 = puStack_2a0;
      puStack_2d8 = puStack_78 + 0x25;
      *(undefined2 *)((longlong)puStack_78 + 0x10c) = 0;
      *(undefined4 *)(puStack_78 + 0x21) = 0;
      puStack_78[0x22] = 0;
      puStack_78[0x23] = 0;
      puStack_78[0x24] = 0;
      LOCK();
      *(int *)(puVar27 + 1) = *(int *)(puVar27 + 1) + 1;
      UNLOCK();
      puStack_78[0x25] = puVar1;
      puStack_78[0x26] = puVar27;
      puStack_300 = puVar27;
      puVar27 = (undefined8 *)
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x2e0);
      if (puVar27 == (undefined8 *)0x0) {
        FUN_1409bc760(0x2e0);
      }
      puVar27[0x3a] = 0;
      puVar27[0x3b] = 0;
      puVar27[0x38] = 0;
      puVar27[0x39] = 0;
      puVar27[0x36] = 0;
      puVar27[0x37] = 0;
      puVar27[0x34] = 0;
      puVar27[0x35] = 0;
      puVar27[0x32] = 0;
      puVar27[0x33] = 0;
      puVar27[0x30] = 0;
      puVar27[0x31] = 0;
      puVar27[0x2e] = 0;
      puVar27[0x2f] = 0;
      puVar27[0x2c] = 0;
      puVar27[0x2d] = 0;
      *puVar27 = &UNK_14efca458;
      puVar27[1] = 0;
      puVar27[2] = 0;
      puVar27[3] = 0;
      puVar27[4] = 0xf;
      puVar27[5] = 0;
      puVar27[6] = 0;
      puVar27[7] = 0;
      puVar27[8] = 0xf;
      puVar27[9] = 0;
      puVar27[10] = 0;
      puVar27[0xb] = 0;
      puVar27[0xc] = 0xf;
      puVar27[0xd] = 0;
      puVar27[0xe] = 0;
      puVar27[0xf] = 0;
      puVar27[0x10] = 0xf;
      puVar27[0x11] = 0;
      puVar27[0x12] = 0;
      puVar27[0x13] = 0;
      puVar27[0x14] = 0xf;
      puVar27[0x15] = 0;
      puVar27[0x16] = 0;
      puVar27[0x17] = 0;
      puVar27[0x18] = 0xf;
      puVar27[0x19] = 0;
      puVar27[0x1a] = 0;
      puVar27[0x1b] = 0;
      puVar27[0x1c] = 0xf;
      puVar27[0x1d] = 0;
      puVar27[0x1e] = 0;
      puVar27[0x1f] = 0;
      puVar27[0x20] = 0xf;
      puVar27[0x21] = 0;
      puVar27[0x22] = 0;
      puVar27[0x23] = 0;
      puVar27[0x24] = 0xf;
      puVar27[0x25] = 0;
      puVar27[0x26] = 0;
      puVar27[0x27] = 0;
      puVar27[0x28] = 0xf;
      puVar27[0x29] = 0;
      puVar27[0x2a] = 0;
      puVar27[0x2b] = 0;
      puVar27[0x2c] = 0xf;
      puVar27[0x32] = 0;
      puVar27[0x33] = 0;
      puVar27[0x30] = 0;
      puVar27[0x31] = 0;
      puVar27[0x2e] = 0;
      puVar27[0x2f] = 0;
      puVar27[0x34] = 0;
      *(undefined4 *)(puVar27 + 0x35) = 0x400000;
      puVar27[0x3c] = 0;
      puVar27[0x3d] = 0;
      puVar27[0x3e] = 0;
      *(undefined8 *)((longlong)puVar27 + 0x1cc) = 0;
      *(undefined8 *)((longlong)puVar27 + 0x1d4) = 0;
      *(undefined8 *)((longlong)puVar27 + 0x1bc) = 0;
      *(undefined8 *)((longlong)puVar27 + 0x1c4) = 0;
      *(undefined8 *)((longlong)puVar27 + 0x1ac) = 0;
      *(undefined8 *)((longlong)puVar27 + 0x1b4) = 0;
      *(undefined1 *)((longlong)puVar27 + 0x1dc) = 0;
      puVar27[0x3f] = 0xf;
      puVar27[0x40] = 0;
      puVar27[0x41] = 0;
      puVar27[0x42] = 0;
      puVar27[0x43] = 0xf;
      puVar27[0x44] = 0;
      puVar27[0x45] = 0;
      puVar27[0x46] = 0;
      puVar27[0x47] = 0xf;
      puVar27[0x48] = 0;
      puVar27[0x49] = 0;
      puVar27[0x4a] = 0;
      puVar27[0x4b] = 0xf;
      puVar27[0x4c] = 0;
      puVar27[0x4d] = 0;
      puVar27[0x4e] = 0;
      puVar27[0x4f] = 0xf;
      puVar27[0x50] = 0;
      puVar27[0x51] = 0;
      puVar27[0x52] = 0;
      puVar27[0x53] = 0xf;
      puVar27[0x54] = 0;
      puVar27[0x55] = 0;
      puVar27[0x56] = 0;
      puVar27[0x57] = 0xf;
      puVar27[0x58] = 0;
      puVar27[0x59] = 0;
      puVar27[0x5a] = 0;
      puVar27[0x5b] = 0xf;
      lVar9 = puStack_78[3];
      puStack_78[3] = puVar27;
      if (lVar9 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9,1);
      }
      puVar27 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,200);
      if (puVar27 == (undefined8 *)0x0) {
        FUN_1409bc760(200);
      }
      puVar27[2] = 0;
      puVar27[3] = 0;
      puVar27[6] = 0;
      puVar27[7] = 0;
      puVar27[10] = 0;
      puVar27[0xb] = 0;
      puVar27[0xe] = 0;
      puVar27[0xf] = 0;
      puVar27[0x16] = 0;
      puVar27[0x17] = 0;
      puVar27[0x14] = 0;
      puVar27[0x15] = 0;
      puVar27[0x12] = 0;
      puVar27[0x13] = 0;
      puVar27[0x10] = 0;
      puVar27[0x11] = 0;
      puVar27[0xc] = 0;
      puVar27[0xd] = 0;
      puVar27[8] = 0;
      puVar27[9] = 0;
      *puVar27 = 0;
      puVar27[1] = 0;
      puVar27[4] = 0;
      puVar27[5] = 0;
      puVar27[0x18] = 0;
      puVar27[3] = 0xf;
      puVar27[6] = 0;
      puVar27[7] = 0xf;
      puVar27[10] = 0;
      puVar27[0xb] = 0xf;
      puVar27[0xe] = 0;
      puVar27[0xf] = 0xf;
      puVar27[0x10] = 0;
      puVar27[0x11] = 0;
      puVar27[0x12] = 0;
      puVar27[0x13] = 0xf;
      puVar27[0x14] = 0;
      puVar27[0x15] = 0;
      puVar27[0x16] = 0;
      puVar27[0x17] = 0xf;
      lVar9 = puStack_78[4];
      puStack_78[4] = puVar27;
      if (lVar9 != 0) {
        FUN_1400ab960(lVar9);
        thunk_FUN_140392840(lVar9,200);
      }
      func_0x00014e943628(&DAT_1528c1488);
      LOCK();
      _DAT_1528c14e8 = _DAT_1528c14e8 + 1;
      UNLOCK();
      func_0x00014e94364c(&DAT_1528c1488);
      if ((_DAT_1528c14f0 == (char ******)0x0) || (*(char *)_DAT_1528c14f0 != '\x01')) {
        pcStack_1c0 = (code *)0x0;
        pcStack_1b8 = (char *)((ulonglong)pcStack_1b8._1_7_ << 8);
        ppppppcStack_1b0 = (char ******)0x0;
        puStack_1a8 = (undefined8 *)0x0;
        pppppppcStack_1a0 = (char *******)0x0;
        FUN_1403b1f00(&DAT_1528c1488);
      }
      else {
        if (_DAT_1528c14f8 == (undefined8 *)0x0) {
          puStack_1a8 = (undefined8 *)0x0;
        }
        else {
          LOCK();
          *(int *)(_DAT_1528c14f8 + 1) = *(int *)(_DAT_1528c14f8 + 1) + 1;
          UNLOCK();
          puStack_1a8 = _DAT_1528c14f8;
        }
        pcStack_1c0 = (code *)&DAT_1528c1488;
        pcStack_1b8 = (char *)CONCAT71(pcStack_1b8._1_7_,1);
        pppppppcStack_1a0 = _DAT_1528c1500;
        ppppppcStack_1b0 = _DAT_1528c14f0;
      }
      lVar9 = _DAT_1528c10a8;
      LOCK();
      _DAT_1528c10a8 = _DAT_1528c10a8 + 1;
      UNLOCK();
      if (_DAT_1528c10a0 != 0) {
        pppppppcStack_238 = (char *******)0x0;
        pcStack_228 = (code *)CONCAT44(pcStack_228._4_4_,0x1cb);
        pcStack_220 = 
        "D:\\a\\_work\\1\\s\\build\\gamecore_x64_desktop\\vcpkg_installed\\x64-windows\\include\\winrt/Windows.UI.Text.Core.h"
        ;
        iVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(_DAT_1528c10a0,&pppppppcStack_238);
        if (-1 < iVar6) {
          pppppppcStack_100 = pppppppcStack_238;
          LOCK();
          _DAT_1528c10a8 = _DAT_1528c10a8 + -1;
          UNLOCK();
          goto LAB_14007bbc8;
        }
        goto LAB_14007cb69;
      }
      LOCK();
      UNLOCK();
      pcStack_228 = FUN_14009c360;
      _DAT_1528c10a8 = lVar9;
      FUN_14009b6e0(&pppppppcStack_100,&pcStack_228);
LAB_14007bbc8:
      if (pppppppcStack_100 == (char *******)0x0) {
        pppppppcStack_80 = (char *******)0x0;
LAB_14007bc7a:
        pppppppcStack_238 = (char *******)CONCAT44(pppppppcStack_238._4_4_,0x7a);
        puStack_230 = &UNK_14efcc500;
        pppppppcStack_d8 =
             (char *******)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
        if (pppppppcStack_d8 == (char *******)0x0) {
          FUN_1409bc760(0x20);
        }
        uVar8 = s_Failed_to_create_edit_context__14f7eb5b4._22_8_;
        *(ulonglong *)((longlong)pppppppcStack_d8 + 0xe) =
             CONCAT62(s_Failed_to_create_edit_context__14f7eb5b4._16_6_,
                      s_Failed_to_create_edit_context__14f7eb5b4._14_2_);
        *(undefined8 *)((longlong)pppppppcStack_d8 + 0x16) = uVar8;
        ppppppcVar24 = (char ******)
                       CONCAT26(s_Failed_to_create_edit_context__14f7eb5b4._14_2_,
                                s_Failed_to_create_edit_context__14f7eb5b4._8_6_);
        *pppppppcStack_d8 = (char ******)s_Failed_to_create_edit_context__14f7eb5b4._0_8_;
        pppppppcStack_d8[1] = ppppppcVar24;
        *(char *)((longlong)pppppppcStack_d8 + 0x1e) = '\0';
        ppppppcStack_e8 = (char ******)_DAT_14efc8800;
        puStack_e0 = (undefined8 *)_UNK_14efc8808;
        uStack_f8 = (char *******)CONCAT44(_UNK_14efc87f4,_DAT_14efc87f0);
        uStack_f0 = (undefined8 *)CONCAT44(_UNK_14efc87fc,_UNK_14efc87f8);
        lStack_d0 = 0;
        lStack_c8 = 0x1e;
        uStack_c0 = 0x1f;
        uStack_b6 = 0;
        uStack_b4 = 0;
        uStack_b0 = 0;
        cStack_a8 = '\x01';
        FUN_1403ad450(&pppppppcStack_2c0,&uStack_f8);
        pcStack_228 = (code *)0x0;
        pcStack_220 = (char *)0x0;
        uStack_218 = 0;
        FUN_1403ad610(&uStack_208,&pppppppcStack_238,&pppppppcStack_2c0,&pcStack_228);
        if ((cStack_a8 == '\x01') && (0xf < uStack_c0)) {
          uVar19 = uStack_c0 + 1;
          pppppppcVar16 = pppppppcStack_d8;
          if (0xfff < uVar19) {
            pppppppcVar16 = (char *******)pppppppcStack_d8[-1];
            if ((char *)0x1f < (char *)((longlong)pppppppcStack_d8 + (-8 - (longlong)pppppppcVar16))
               ) goto LAB_14007ca77;
            uVar19 = uStack_c0 + 0x28;
          }
          thunk_FUN_140392840(pppppppcVar16,uVar19);
        }
        FUN_140079950(&pppppppcStack_198,&uStack_208);
        if (pppppppcStack_80 != (char *******)0x0) {
          func_0x000140076700(&pppppppcStack_80);
        }
LAB_14007bded:
        if (pppppppcStack_100 != (char *******)0x0) {
          func_0x000140076700(&pppppppcStack_100);
        }
        pppppppcStack_2c0 = (char *******)0x6fdc517d02df6c76;
        pcStack_2b8 = "-";
        uStack_2b0 = 1;
        uStack_2a8 = 0xde;
        if (cStack_158 == '\0') {
          uStack_f8 = (char *******)0x0;
          uStack_f0 = (undefined8 *)0x0;
          ppppppcStack_e8 = (char ******)0x0;
          puStack_e0 = (undefined8 *)0xf;
          pppppppcVar28 = (char *******)&pppppppcStack_2c0;
          FUN_1403b1130(2,0x2d,&pppppppcStack_198,&uStack_f8,pppppppcVar28);
          if (0xf < puStack_e0) {
            uVar19 = (longlong)puStack_e0 + 1;
            pppppppcVar16 = uStack_f8;
            if (0xfff < uVar19) {
              pppppppcVar16 = (char *******)uStack_f8[-1];
              if ((char *)0x1f < (char *)((longlong)uStack_f8 + (-8 - (longlong)pppppppcVar16)))
              goto LAB_14007ca77;
              uVar19 = (longlong)puStack_e0 + 0x28;
            }
            thunk_FUN_140392840(pppppppcVar16,uVar19);
          }
          if (cStack_158 == '\x01') goto LAB_14007bee5;
          uStack_208 = (code *)pppppppcStack_198;
          uStack_200 = pcStack_190;
          lStack_1f8 = 0;
          lStack_1f0 = 0;
          uStack_1e8 = 0;
          FUN_14009cb60(&lStack_1f8,
                        (CONCAT44(uStack_17c,uStack_180) - (longlong)pppppppcStack_188 >> 3) *
                        0x2e8ba2e8ba2e8ba3,&pppppppcStack_188,&uStack_180);
          lStack_1e0 = 0;
          lStack_1d8 = 0;
          lStack_1d0 = 0;
          FUN_14009cf20(&lStack_1e0,alStack_168[0] - lStack_170 >> 6,&lStack_170,alStack_168);
          uStack_f0 = (undefined8 *)0x0;
          uStack_f8 = (char *******)&UNK_14efc8830;
          puStack_90 = (undefined8 *)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
          if (puStack_90 == (undefined8 *)0x0) {
            FUN_1409bc760(0x40);
          }
          *(undefined4 *)puStack_90 = (undefined4)uStack_208;
          *(undefined4 *)((longlong)puStack_90 + 4) = uStack_208._4_4_;
          *(undefined4 *)(puStack_90 + 1) = (undefined4)uStack_200;
          *(undefined4 *)((longlong)puStack_90 + 0xc) = uStack_200._4_4_;
          pppppppcStack_138 = (char *******)(puStack_90 + 2);
          puStack_90[2] = 0;
          puStack_90[3] = 0;
          puStack_90[4] = 0;
          FUN_14009cb60(pppppppcStack_138,(lStack_1f0 - lStack_1f8 >> 3) * 0x2e8ba2e8ba2e8ba3,
                        &lStack_1f8,&lStack_1f0);
          puStack_90[5] = 0;
          puStack_90[6] = 0;
          puStack_90[7] = 0;
          FUN_14009cf20(puStack_90 + 5,lStack_1d8 - lStack_1e0 >> 6,&lStack_1e0,&lStack_1d8);
          uStack_f0 = puStack_90;
          uVar19 = puStack_78[0x1e];
          lVar9 = puStack_78[0x20];
          if (uVar19 <= lVar9 + 1U) {
            FUN_1400aaf90(puStack_2a0);
            uVar19 = puStack_78[0x1e];
            lVar9 = puStack_78[0x20];
          }
          uVar17 = puStack_78[0x1f] & uVar19 - 1;
          puStack_78[0x1f] = uVar17;
          uVar17 = uVar17 + lVar9;
          uVar19 = uVar19 - 1 & uVar17;
          puVar27 = *(undefined8 **)(puStack_78[0x1d] + uVar19 * 8);
          if (puVar27 == (undefined8 *)0x0) {
            lVar9 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
            if (lVar9 == 0) {
              FUN_1409bc760(0x40);
            }
            *(longlong *)(puStack_78[0x1d] + uVar19 * 8) = lVar9;
            puVar27 = *(undefined8 **)(puStack_78[0x1d] + (puStack_78[0x1e] - 1 & uVar17) * 8);
          }
          puVar1 = puStack_78;
          *puVar27 = 0;
          puVar27[1] = 0;
          if (uStack_f8 == (char *******)0x0) {
            uStack_f8 = (char *******)0x0;
          }
          else {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_f8,puVar27);
          }
          lVar26 = lStack_1d8;
          *puVar27 = uStack_f8;
          puVar1[0x20] = puVar1[0x20] + 1;
          uStack_f8 = (char *******)0x0;
          lVar9 = lStack_1e0;
          if (lStack_1e0 != 0) {
            for (; lVar9 != lVar26; lVar9 = lVar9 + 0x40) {
              FUN_14009c590(&lStack_1e0,lVar9);
            }
            uVar19 = lStack_1d0 - lStack_1e0;
            lVar9 = lStack_1e0;
            if (0xfff < uVar19) {
              lVar9 = *(longlong *)(lStack_1e0 + -8);
              if (0x1f < (ulonglong)((lStack_1e0 + -8) - lVar9)) goto LAB_14007ca77;
              uVar19 = uVar19 | 0x27;
            }
            thunk_FUN_140392840(lVar9,uVar19);
            lStack_1e0 = 0;
            lStack_1d8 = 0;
            lStack_1d0 = 0;
          }
          FUN_14009c650(&lStack_1f8);
          pppppppcVar16 = (char *******)0x0;
        }
        else {
LAB_14007bee5:
          pppppppcVar16 = pppppppcStack_198;
          pppppppcStack_198 = (char *******)0x0;
        }
        pppppppcStack_130 = pppppppcVar16;
        FUN_14009b320(&pppppppcStack_198);
        pppppppcStack_260 = pppppppcVar16;
        puVar27 = (undefined8 *)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x120);
        if (puVar27 == (undefined8 *)0x0) {
          pppppppcStack_260 = pppppppcVar16;
          FUN_1409bc760(0x120);
        }
        pppppppcStack_130 = (char *******)0x0;
        pppppppcStack_138 = pppppppcVar16;
        uStack_f8 = pppppppcVar16;
        puStack_90 = puVar27;
        FUN_140416fc0(puVar27,0);
        puVar27 = puStack_90;
        puStack_90[0x19] = lStack_140;
        *puStack_90 = &UNK_14f090f40;
        *(undefined1 *)(puStack_90 + 0x1a) = 0;
        puStack_90[0x1b] = 0;
        puStack_90[0x1c] = 0;
        puStack_90[0x1d] = 0;
        puStack_90[0x1e] = 0;
        puStack_90[0x1f] = 0;
        puStack_90[0x20] = 0;
        puStack_90[0x21] = 0;
        puStack_90[0x22] = pppppppcStack_138;
        if (pppppppcStack_138 == (char *******)0x0) {
          puStack_90[0x23] = 0;
        }
        else {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          puVar27[0x23] = 0;
          if (uStack_f8 != (char *******)0x0) {
            func_0x000140076700(&uStack_f8);
          }
        }
        if (pppppppcStack_130 != (char *******)0x0) {
          func_0x000140076700(&pppppppcStack_130);
        }
        puVar27 = puStack_1a8;
        ppppppcStack_1b0 = (char ******)0x0;
        puStack_1a8 = (undefined8 *)0x0;
        if (puVar27 != (undefined8 *)0x0) {
          LOCK();
          piVar2 = (int *)(puVar27 + 1);
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (*piVar2 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
            LOCK();
            piVar2 = (int *)((longlong)puVar27 + 0xc);
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (*piVar2 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
            }
          }
          puVar27 = puStack_1a8;
          pppppppcStack_1a0 = (char *******)0x0;
          if (puStack_1a8 != (undefined8 *)0x0) {
            LOCK();
            piVar2 = (int *)(puStack_1a8 + 1);
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (*piVar2 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_1a8);
              LOCK();
              piVar2 = (int *)((longlong)puVar27 + 0xc);
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (*piVar2 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
              }
            }
          }
        }
        if ((char)pcStack_1b8 == '\x01') {
          FUN_1403b1f00(pcStack_1c0);
        }
        puVar27 = (undefined8 *)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x18);
        if (puVar27 == (undefined8 *)0x0) {
          FUN_1409bc760(0x18);
        }
        puVar27[1] = 0x100000001;
        *puVar27 = &UNK_14efc99c0;
        puVar27[2] = puStack_90;
        puStack_78[10] = puStack_90;
        lVar9 = puStack_78[0xb];
        puStack_78[0xb] = puVar27;
        if (lVar9 != 0) {
          LOCK();
          piVar2 = (int *)(lVar9 + 8);
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (*piVar2 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9);
            LOCK();
            piVar2 = (int *)(lVar9 + 0xc);
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (*piVar2 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9);
            }
          }
        }
        lVar9 = _DAT_1528c13d8;
        LOCK();
        _DAT_1528c13d8 = _DAT_1528c13d8 + 1;
        UNLOCK();
        if (_DAT_1528c13d0 == 0) {
          LOCK();
          UNLOCK();
          pcStack_1c0 = FUN_1400a0bd0;
          _DAT_1528c13d8 = lVar9;
          FUN_1400a0a30(&DAT_1528c13d0,&pppppppcStack_80,&pcStack_1c0);
LAB_14007c50e:
          pppppppcVar16 =
               (char *******)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x18);
          if (pppppppcVar16 == (char *******)0x0) {
            FUN_1409bc760(0x18);
          }
          *(undefined4 *)(pppppppcVar16 + 1) = 1;
          pppppppcVar16[2] = ppppppcStack_240;
          LOCK();
          _DAT_1528c1400 = _DAT_1528c1400 + 1;
          UNLOCK();
          *pppppppcVar16 = (char ******)&UNK_14efc9aa0;
          pppppppcStack_2c0 = (char *******)0x0;
          pcStack_1c0 = (code *)CONCAT44(pcStack_1c0._4_4_,0x59);
          pcStack_1b8 = 
          "D:\\a\\_work\\1\\s\\build\\gamecore_x64_desktop\\vcpkg_installed\\x64-windows\\include\\winrt/Windows.UI.ViewManagement.Core.h"
          ;
          uStack_f8 = pppppppcVar16;
          iVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                            (pppppppcStack_80,pppppppcVar16,&pppppppcStack_2c0);
          if (iVar6 < 0) goto LAB_14007cb5a;
          func_0x000140076700(&uStack_f8);
          if (pppppppcStack_80 != (char *******)0x0) {
            func_0x000140076700(&pppppppcStack_80);
          }
          uStack_f8 = (char *******)0x0;
          uStack_f0 = (undefined8 *)0x0;
          ppppppcStack_e8 = (char ******)0x0;
          puStack_e0 = (undefined8 *)0x0;
          pppppppcStack_d8 = (char *******)0x0;
          lStack_d0 = 0;
          lStack_c8 = 0;
          uStack_c0 = 0;
          uStack_b7 = 0;
          uStack_b6 = 0;
          uStack_b5 = 0;
          uStack_b4 = 0;
          bStack_b8 = 1;
          pppppppcStack_198 = (char *******)0x6fdc517d02df6c76;
          pcStack_190 = (code *)0x14f81edc6;
          pppppppcStack_188 = (char *******)0x1;
          uStack_180 = 0x126;
          uStack_208 = FUN_1400aa6d0;
          uStack_200 = FUN_1403afb90;
          pppppppcVar28 = (char *******)&pppppppcStack_198;
          FUN_1403afac0(&uStack_f8,2,0x2d,&uStack_208,pppppppcVar28);
          puVar1 = puStack_78;
          lVar9 = lStack_c8;
          puVar27 = puStack_300;
          if ((bStack_b8 & 1) == 0) {
            if (lStack_d0 != 0) {
              for (lVar26 = lStack_d0; lVar26 != lVar9; lVar26 = lVar26 + 0x40) {
                FUN_14009c590(&lStack_d0,lVar26);
              }
              uVar19 = uStack_c0 - lStack_d0;
              lVar9 = lStack_d0;
              if (0xfff < uVar19) {
                lVar9 = *(longlong *)(lStack_d0 + -8);
                if (0x1f < (ulonglong)((lStack_d0 + -8) - lVar9)) goto LAB_14007ca77;
                uVar19 = uVar19 | 0x27;
              }
              thunk_FUN_140392840(lVar9,uVar19);
              lStack_d0 = 0;
              lStack_c8 = 0;
              uStack_c0 = 0;
            }
            FUN_14009c650(&ppppppcStack_e8);
          }
          LOCK();
          *piStack_308 = *piStack_308 + -1;
          UNLOCK();
          if (*piStack_308 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
            LOCK();
            *piStack_2f8 = *piStack_2f8 + -1;
            UNLOCK();
            if (*piStack_2f8 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
            }
          }
          ppppppcVar24 = ppppppcStack_240;
          if (pppppppcStack_378 != (char *******)0x0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pppppppcStack_378);
          }
          *(char *******)(lStack_98 + 8) = ppppppcVar24;
          lVar9 = *(longlong *)(lStack_98 + 0x10);
          *(undefined8 **)(lStack_98 + 0x10) = puVar1;
          if (lVar9 != 0) {
            LOCK();
            piVar2 = (int *)(lVar9 + 8);
            *piVar2 = *piVar2 + -1;
            UNLOCK();
            if (*piVar2 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9);
              LOCK();
              piVar2 = (int *)(lVar9 + 0xc);
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (*piVar2 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9);
              }
            }
            ppppppcVar24 = *(char *******)(lStack_98 + 8);
            if (ppppppcVar24 == (char ******)0x0) goto LAB_14007c7d2;
          }
LAB_14007ca97:
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppppcVar24,auStack_5d0);
          lVar9 = lStack_98;
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_98,lStack_140);
          ShowWindow(lStack_140,param_6);
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9,auStack_5d0);
          FUN_140333860(*(undefined8 *)(lVar9 + 8),auStack_5d0);
          ppppppcVar24 = (char ******)&DAT_1528c1488;
          func_0x00014e943628(&DAT_1528c1488);
          LOCK();
          _DAT_1528c14e8 = _DAT_1528c14e8 + 1;
          UNLOCK();
          func_0x00014e94364c(&DAT_1528c1488);
          if ((_DAT_1528c14f0 != (char ******)0x0) && (*(char *)_DAT_1528c14f0 == '\x01')) {
            puVar27 = _DAT_1528c14f8;
            if (_DAT_1528c14f8 != (undefined8 *)0x0) goto LAB_14007cda7;
            puStack_e0 = (undefined8 *)0x0;
            goto LAB_14007cdb9;
          }
          goto LAB_14007cba5;
        }
        pppppppcStack_2c0 = (char *******)0x0;
        pcStack_1c0 = (code *)CONCAT44(pcStack_1c0._4_4_,0x129);
        pcStack_1b8 = 
        "D:\\a\\_work\\1\\s\\build\\gamecore_x64_desktop\\vcpkg_installed\\x64-windows\\include\\winrt/Windows.UI.ViewManagement.Core.h"
        ;
        iVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(_DAT_1528c13d0,&pppppppcStack_2c0);
        if (-1 < iVar6) {
          pppppppcStack_80 = pppppppcStack_2c0;
          LOCK();
          _DAT_1528c13d8 = _DAT_1528c13d8 + -1;
          UNLOCK();
          goto LAB_14007c50e;
        }
        goto LAB_14007cb87;
      }
      pppppppcStack_238 = (char *******)0x0;
      pcStack_228 = (code *)CONCAT44(pcStack_228._4_4_,0x1c5);
      pcStack_220 = 
      "D:\\a\\_work\\1\\s\\build\\gamecore_x64_desktop\\vcpkg_installed\\x64-windows\\include\\winrt/Windows.UI.Text.Core.h"
      ;
      iVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppppppcStack_100,&pppppppcStack_238);
      if (iVar6 < 0) goto LAB_14007cb78;
      pppppppcStack_80 = pppppppcStack_238;
      if (pppppppcStack_238 == (char *******)0x0) goto LAB_14007bc7a;
      pcStack_228 = (code *)CONCAT44(pcStack_228._4_4_,0x62);
      pcStack_220 = 
      "D:\\a\\_work\\1\\s\\build\\gamecore_x64_desktop\\vcpkg_installed\\x64-windows\\include\\winrt/Windows.UI.Text.Core.h"
      ;
      iVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppppppcStack_238,1);
      if (-1 < iVar6) {
        cStack_158 = '\x01';
        pppppppcStack_198 = pppppppcStack_80;
        goto LAB_14007bded;
      }
      goto LAB_14007cb96;
    }
  }
LAB_14007c7d2:
  if (0xf < uStack_110) {
    uVar19 = uStack_110 + 1;
    pppppppcVar28 = pppppppcStack_128;
    if (0xfff < uVar19) {
      pppppppcVar28 = (char *******)pppppppcStack_128[-1];
      if ((char *)0x1f < (char *)((longlong)pppppppcStack_128 + (-8 - (longlong)pppppppcVar28)))
      goto LAB_14007ca77;
      uVar19 = uStack_110 + 0x28;
    }
    thunk_FUN_140392840(pppppppcVar28,uVar19);
  }
  FUN_14007e240(auStack_5d0);
  param_2 = plStack_148;
  if (uStack_278 != 0) {
    uVar17 = lStack_268 - uStack_278;
    uVar19 = uStack_278;
    if (0xfff < uVar17) {
      uVar19 = *(ulonglong *)(uStack_278 - 8);
      if (0x1f < (uStack_278 - 8) - uVar19) {
LAB_14007ca77:
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar17 = uVar17 + 0x27;
    }
    thunk_FUN_140392840(uVar19,uVar17);
  }
  FUN_140075c10(&puStack_298);
  lVar9 = lStack_250;
  if (cStack_248 == '\0') {
    lStack_250 = 0;
    if (lVar9 != 0) {
      FUN_140366c60(lVar9);
      thunk_FUN_140392840(lVar9,0x30);
    }
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    cStack_248 = '\x01';
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  }
  lVar9 = lStack_250;
  if (lStack_250 != 0) {
    FUN_140366c60(lStack_250);
    thunk_FUN_140392840(lVar9,0x30);
  }
LAB_14007c8fa:
  _DAT_1528cc480 = 0xbdbabbadb0bcb4de;
  if (*param_2 != 0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_2);
  }
  return 1;
LAB_14007cca7:
  if (DAT_1528c1098 == '\x02') {
    if (_DAT_1528c1060 == 0) goto LAB_14007cd14;
  }
  else {
    if ((DAT_1528c1098 != '\x01') || (iVar6 = FUN_14e9362e0(&DAT_1528c1060,1), iVar6 < 0))
    goto LAB_14007cd14;
    pppppppcStack_198 = (char *******)0x0;
    iVar6 = FUN_14e93680c(&DAT_1528c1060,&pppppppcStack_198);
    if (pppppppcStack_198 == (char *******)0x0 || iVar6 < 0) goto LAB_14007cd14;
  }
  FUN_14e9366c0();
LAB_14007cd14:
  DAT_1528c1098 = '\0';
  lVar9 = *(longlong *)(lStack_98 + 8);
  if (*(longlong *)(lVar9 + 0x60) != 0) {
    FUN_14e93791c(*(longlong *)(lVar9 + 0x60),1);
    *(undefined8 *)(lVar9 + 0x60) = 0;
  }
  if (*(longlong *)(lVar9 + 0x40) != 0) {
    FUN_140417800();
  }
  if (*(longlong *)(lVar9 + 0x78) != 0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  }
  pppppppcStack_198 = *(char ********)(*(longlong *)(lVar9 + 0x118) + 0x48);
  *(undefined8 *)(*(longlong *)(lVar9 + 0x118) + 0x48) = 0;
  uStack_208 = *(code **)(lVar9 + 0x78);
  *(undefined8 *)(lVar9 + 0x78) = 0;
  puVar27 = &uStack_208;
  FUN_140a12df0();
LAB_14007cda7:
  LOCK();
  *(int *)(puVar27 + 1) = *(int *)(puVar27 + 1) + 1;
  UNLOCK();
  puStack_e0 = _DAT_1528c14f8;
LAB_14007cdb9:
  pppppppcVar16 = _DAT_1528c1500;
  ppppppcStack_e8 = _DAT_1528c14f0;
  uStack_f0 = (undefined8 *)CONCAT71(uStack_f0._1_7_,1);
  pppppppcStack_d8 = _DAT_1528c1500;
  puVar27 = puStack_e0;
  uStack_f8 = (char *******)ppppppcVar24;
  if ((_DAT_1528c14f0 != (char ******)0x0) && (*(char *)_DAT_1528c14f0 == '\x01')) {
    lVar9 = *(longlong *)(lStack_98 + 8);
    if (puStack_e0 == (undefined8 *)0x0) {
      pcStack_190 = (code *)0x0;
    }
    else {
      LOCK();
      *(int *)(puStack_e0 + 1) = *(int *)(puStack_e0 + 1) + 1;
      UNLOCK();
      pcStack_190 = (code *)puStack_e0;
      if ((ppppppcStack_e8 != (char ******)0x0) && (*(char *)ppppppcStack_e8 == '\0')) {
        _DAT_00000000 = 0xdeadc0de;
      }
    }
    pcVar4 = pcStack_190;
    pppppppcStack_188 = pppppppcVar16;
    pppppppcStack_198 = (char *******)ppppppcStack_e8;
    if (pppppppcVar16 == (char *******)0x0) {
      FUN_140078ed0();
      pcVar4 = (code *)swi(3);
      uVar8 = (*pcVar4)();
      return uVar8;
    }
    if (*(longlong *)(lVar9 + 0xf0) != 0) {
      uVar19 = *(ulonglong *)(lVar9 + 0xe8);
      do {
        uStack_208 = (code *)pppppppcVar16;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                  (*(undefined8 *)
                    (*(longlong *)(lVar9 + 0xd8) + (*(longlong *)(lVar9 + 0xe0) - 1U & uVar19) * 8),
                   &uStack_208);
        uVar19 = *(ulonglong *)(lVar9 + 0xe8);
        if (**(longlong **)
              (*(longlong *)(lVar9 + 0xd8) + (*(longlong *)(lVar9 + 0xe0) - 1U & uVar19) * 8) != 0)
        {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          uVar19 = *(ulonglong *)(lVar9 + 0xe8);
        }
        uVar19 = uVar19 + 1;
        plVar23 = (longlong *)(lVar9 + 0xf0);
        *plVar23 = *plVar23 + -1;
        uVar17 = uVar19;
        if (*plVar23 == 0) {
          uVar17 = 0;
        }
        *(ulonglong *)(lVar9 + 0xe8) = uVar17;
      } while (*plVar23 != 0);
    }
    pppppppcStack_198 = (char *******)0x0;
    pcStack_190 = (code *)0x0;
    if (pcVar4 == (code *)0x0) {
      pppppppcStack_188 = (char *******)0x0;
    }
    else {
      LOCK();
      piVar2 = (int *)((longlong)pcVar4 + 8);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar4);
        LOCK();
        piVar2 = (int *)((longlong)pcVar4 + 0xc);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar4);
        }
      }
      pcVar4 = pcStack_190;
      pppppppcStack_188 = (char *******)0x0;
      if (pcStack_190 != (code *)0x0) {
        LOCK();
        pcVar3 = pcStack_190 + 8;
        *(int *)pcVar3 = *(int *)pcVar3 + -1;
        UNLOCK();
        if (*(int *)pcVar3 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_190);
          LOCK();
          pcVar3 = pcVar4 + 0xc;
          *(int *)pcVar3 = *(int *)pcVar3 + -1;
          UNLOCK();
          if (*(int *)pcVar3 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar4);
          }
        }
      }
    }
    puVar27 = puStack_e0;
  }
  ppppppcStack_e8 = (char ******)0x0;
  puStack_e0 = (undefined8 *)0x0;
  if (puVar27 != (undefined8 *)0x0) {
    LOCK();
    piVar2 = (int *)(puVar27 + 1);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
      LOCK();
      piVar2 = (int *)((longlong)puVar27 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
      }
    }
    puVar27 = puStack_e0;
    pppppppcStack_d8 = (char *******)0x0;
    if (puStack_e0 != (undefined8 *)0x0) {
      LOCK();
      piVar2 = (int *)((longlong)puStack_e0 + 8);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_e0);
        LOCK();
        piVar2 = (int *)((longlong)puVar27 + 0xc);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar27);
        }
      }
    }
  }
  goto LAB_14007cbc3;
}



// =========================================================
// request: 0x140079680
// function: FUN_140079680 @ 140079680 (body 140079680..140079766)
// =========================================================

undefined8 * FUN_140079680(undefined8 *param_1,undefined8 *param_2)

{
  undefined8 uVar1;
  undefined8 uVar2;
  undefined8 *puVar3;
  longlong *plVar4;
  longlong alStack_68 [9];
  undefined8 uStack_20;
  
  uStack_20 = 0xfffffffffffffffe;
  uVar1 = *param_2;
  uVar2 = param_2[1];
  alStack_68[0] = 0;
  alStack_68[1] = 0;
  plVar4 = param_2 + 2;
  if (param_2[2] == 0) {
    alStack_68[0] = 0;
  }
  else {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(plVar4,alStack_68);
    alStack_68[0] = *plVar4;
  }
  *plVar4 = 0;
  param_1[1] = 0;
  *param_1 = &UNK_14efc98c0;
  puVar3 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x50);
  if (puVar3 == (undefined8 *)0x0) {
    FUN_1409bc760(0x50);
  }
  *puVar3 = uVar1;
  puVar3[1] = uVar2;
  puVar3[2] = 0;
  puVar3[3] = 0;
  if (alStack_68[0] == 0) {
    alStack_68[0] = 0;
  }
  else {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(alStack_68,puVar3 + 2);
  }
  puVar3[2] = alStack_68[0];
  param_1[1] = puVar3;
  return param_1;
}



// =========================================================
// request: 0x14e938cbc
// function: FUN_14e938cbc @ 14e938cbc (body 14e938cbc..14e938cf2)
// =========================================================

bool FUN_14e938cbc(void)

{
  int iVar1;
  char acStackX_8 [32];
  
  acStackX_8[0] = FUN_14e938c50();
  if ((acStackX_8[0] == '\0') &&
     (iVar1 = FUN_14e938be4(L"Microsoft.WindowsStore_8wekyb3d8bbwe",acStackX_8), -1 < iVar1)) {
    return acStackX_8[0] == '\0';
  }
  return true;
}



// =========================================================
// request: 0x14e936a2f
// function: FUN_14e9369f4 @ 14e9369f4 (body 14e9369f4..14e936a75)
// =========================================================

/* WARNING: Function: _guard_dispatch_icall replaced with injection: guard_dispatch_icall */

int FUN_14e9369f4(undefined8 param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  int iVar1;
  longlong *aplStackX_18 [2];
  undefined8 uVar2;
  
  uVar2 = 0xfffffffffffffffe;
  aplStackX_18[0] = (longlong *)0x0;
  FUN_14e936554();
  iVar1 = FUN_14e9365ac(&UNK_14eec8150,&UNK_14eec8160,aplStackX_18,param_4,uVar2);
  if (-1 < iVar1) {
    iVar1 = (**(code **)(*aplStackX_18[0] + 0x18))(aplStackX_18[0],param_1,param_2);
    (**(code **)(*aplStackX_18[0] + 0x10))();
  }
  return iVar1;
}



// =========================================================
// request: 0x14e935e40
// function: FUN_14e935e38 @ 14e935e38 (body 14e935e38..14e935ec1)
// =========================================================

/* WARNING: Function: _guard_dispatch_icall replaced with injection: guard_dispatch_icall */

int FUN_14e935e38(undefined4 param_1,undefined4 param_2,undefined8 param_3)

{
  int iVar1;
  longlong *plStackX_20;
  
  plStackX_20 = (longlong *)0x0;
  FUN_14e936554();
  iVar1 = FUN_14e9365ac(&UNK_14eec80d0,&UNK_14eec80d0,&plStackX_20);
  if (-1 < iVar1) {
    iVar1 = (**(code **)(*plStackX_20 + 0x60))(plStackX_20,param_1,param_2,param_3);
    (**(code **)(*plStackX_20 + 0x10))();
  }
  return iVar1;
}



