// target: Minecraft.Windows.exe
// sha256: 882890ed77159c62af37c7d2df3570289bf0bc1d3f40b4fc2591b0687d7175f8

// =========================================================
// request: 140079f20
// function: FUN_140079f20 @ 140079f20 (body 140079f20..14007a099)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_140079f20(undefined8 param_1,undefined4 *param_2)

{
  undefined8 uVar1;
  ulonglong uVar2;
  char *pcVar3;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  undefined4 uStack_b0;
  undefined4 uStack_ac;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  char *pcStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  ulonglong uStack_80;
  undefined1 uStack_76;
  undefined8 uStack_74;
  char cStack_68;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined1 auStack_28 [24];
  
  uStack_38 = *param_2;
  uStack_34 = param_2[1];
  uStack_30 = param_2[2];
  uStack_2c = param_2[3];
  pcStack_98 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
  if (pcStack_98 == (char *)0x0) {
    FUN_1409bc760(0x40);
  }
  uVar1 = s_Failed_to_retrieve_XUserHandle_f_14f83e3d1._40_8_;
  *(undefined8 *)(pcStack_98 + 0x20) = s_Failed_to_retrieve_XUserHandle_f_14f83e3d1._32_8_;
  *(undefined8 *)(pcStack_98 + 0x28) = uVar1;
  uVar1 = s_Failed_to_retrieve_XUserHandle_f_14f83e3d1._24_8_;
  *(undefined8 *)(pcStack_98 + 0x10) = s_Failed_to_retrieve_XUserHandle_f_14f83e3d1._16_8_;
  *(undefined8 *)(pcStack_98 + 0x18) = uVar1;
  uVar1 = s_Failed_to_retrieve_XUserHandle_f_14f83e3d1._8_8_;
  *(undefined8 *)pcStack_98 = s_Failed_to_retrieve_XUserHandle_f_14f83e3d1._0_8_;
  *(undefined8 *)(pcStack_98 + 8) = uVar1;
  pcStack_98[0x30] = 'o';
  pcStack_98[0x31] = 'c';
  pcStack_98[0x32] = 'k';
  pcStack_98[0x33] = '!';
  pcStack_98[0x34] = '\0';
  uStack_a8 = _DAT_14efc9948;
  uStack_a0 = _UNK_14efc9950;
  uStack_b8 = _DAT_14efc9938;
  uStack_b4 = _UNK_14efc993c;
  uStack_b0 = _UNK_14efc9940;
  uStack_ac = _UNK_14efc9944;
  uStack_90 = 0;
  uStack_88 = 0x34;
  uStack_80 = 0x3f;
  uStack_76 = 0;
  uStack_74 = 0;
  cStack_68 = '\x01';
  FUN_1403ad450(auStack_28,&uStack_b8);
  uStack_58 = 0;
  uStack_50 = 0;
  uStack_48 = 0;
  FUN_1403ad610(param_1,&uStack_38,auStack_28,&uStack_58);
  if ((cStack_68 == '\x01') && (0xf < uStack_80)) {
    uVar2 = uStack_80 + 1;
    pcVar3 = pcStack_98;
    if (0xfff < uVar2) {
      pcVar3 = *(char **)(pcStack_98 + -8);
      if ((char *)0x1f < pcStack_98 + (-8 - (longlong)pcVar3)) {
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar2 = uStack_80 + 0x28;
    }
    thunk_FUN_140392840(pcVar3,uVar2);
  }
  return;
}



// =========================================================
// request: 14007a0a0
// function: FUN_14007a0a0 @ 14007a0a0 (body 14007a0a0..14007a212)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14007a0a0(undefined8 param_1,undefined4 *param_2)

{
  undefined8 uVar1;
  ulonglong uVar2;
  char *pcVar3;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  undefined4 uStack_b0;
  undefined4 uStack_ac;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  char *pcStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  ulonglong uStack_80;
  undefined1 uStack_76;
  undefined8 uStack_74;
  char cStack_68;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined1 auStack_28 [24];
  
  uStack_38 = *param_2;
  uStack_34 = param_2[1];
  uStack_30 = param_2[2];
  uStack_2c = param_2[3];
  pcStack_98 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
  if (pcStack_98 == (char *)0x0) {
    FUN_1409bc760(0x30);
  }
  uVar1 = s_Call_for_XUserAddAsync_either_mi_14f83f258._39_8_;
  *(ulonglong *)(pcStack_98 + 0x1f) =
       CONCAT71(s_Call_for_XUserAddAsync_either_mi_14f83f258._32_7_,
                s_Call_for_XUserAddAsync_either_mi_14f83f258[0x1f]);
  *(undefined8 *)(pcStack_98 + 0x27) = uVar1;
  uVar1 = CONCAT17(s_Call_for_XUserAddAsync_either_mi_14f83f258[0x1f],
                   s_Call_for_XUserAddAsync_either_mi_14f83f258._24_7_);
  *(undefined8 *)(pcStack_98 + 0x10) = s_Call_for_XUserAddAsync_either_mi_14f83f258._16_8_;
  *(undefined8 *)(pcStack_98 + 0x18) = uVar1;
  uVar1 = s_Call_for_XUserAddAsync_either_mi_14f83f258._8_8_;
  *(undefined8 *)pcStack_98 = s_Call_for_XUserAddAsync_either_mi_14f83f258._0_8_;
  *(undefined8 *)(pcStack_98 + 8) = uVar1;
  pcStack_98[0x2f] = '\0';
  uStack_a8 = _DAT_14efc9968;
  uStack_a0 = _UNK_14efc9970;
  uStack_b8 = _DAT_14efc9958;
  uStack_b4 = _UNK_14efc995c;
  uStack_b0 = _UNK_14efc9960;
  uStack_ac = _UNK_14efc9964;
  uStack_90 = 0;
  uStack_88 = 0x2f;
  uStack_80 = 0x2f;
  uStack_76 = 0;
  uStack_74 = 0;
  cStack_68 = '\x01';
  FUN_1403ad450(auStack_28,&uStack_b8);
  uStack_58 = 0;
  uStack_50 = 0;
  uStack_48 = 0;
  FUN_1403ad610(param_1,&uStack_38,auStack_28,&uStack_58);
  if ((cStack_68 == '\x01') && (0xf < uStack_80)) {
    uVar2 = uStack_80 + 1;
    pcVar3 = pcStack_98;
    if (0xfff < uVar2) {
      pcVar3 = *(char **)(pcStack_98 + -8);
      if ((char *)0x1f < pcStack_98 + (-8 - (longlong)pcVar3)) {
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar2 = uStack_80 + 0x28;
    }
    thunk_FUN_140392840(pcVar3,uVar2);
  }
  return;
}



// =========================================================
// request: 14007a220
// function: FUN_14007a220 @ 14007a220 (body 14007a220..14007a387)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_14007a220(undefined8 param_1,undefined4 *param_2)

{
  undefined8 uVar1;
  ulonglong uVar2;
  char *pcVar3;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  undefined4 uStack_b0;
  undefined4 uStack_ac;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  char *pcStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  ulonglong uStack_80;
  undefined1 uStack_76;
  undefined8 uStack_74;
  char cStack_68;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined1 auStack_28 [24];
  
  uStack_38 = *param_2;
  uStack_34 = param_2[1];
  uStack_30 = param_2[2];
  uStack_2c = param_2[3];
  pcStack_98 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
  if (pcStack_98 == (char *)0x0) {
    FUN_1409bc760(0x30);
  }
  uVar1 = s_Failed_to_duplicate_XUserHandle__14f83ed0a._24_8_;
  *(undefined8 *)(pcStack_98 + 0x10) = s_Failed_to_duplicate_XUserHandle__14f83ed0a._16_8_;
  *(undefined8 *)(pcStack_98 + 0x18) = uVar1;
  uVar1 = s_Failed_to_duplicate_XUserHandle__14f83ed0a._8_8_;
  *(undefined8 *)pcStack_98 = s_Failed_to_duplicate_XUserHandle__14f83ed0a._0_8_;
  *(undefined8 *)(pcStack_98 + 8) = uVar1;
  pcStack_98[0x20] = '\0';
  uStack_a8 = _DAT_14efc9988;
  uStack_a0 = _UNK_14efc9990;
  uStack_b8 = _DAT_14efc9978;
  uStack_b4 = _UNK_14efc997c;
  uStack_b0 = _UNK_14efc9980;
  uStack_ac = _UNK_14efc9984;
  uStack_90 = 0;
  uStack_88 = 0x20;
  uStack_80 = 0x2f;
  uStack_76 = 0;
  uStack_74 = 0;
  cStack_68 = '\x01';
  FUN_1403ad450(auStack_28,&uStack_b8);
  uStack_58 = 0;
  uStack_50 = 0;
  uStack_48 = 0;
  FUN_1403ad610(param_1,&uStack_38,auStack_28,&uStack_58);
  if ((cStack_68 == '\x01') && (0xf < uStack_80)) {
    uVar2 = uStack_80 + 1;
    pcVar3 = pcStack_98;
    if (0xfff < uVar2) {
      pcVar3 = *(char **)(pcStack_98 + -8);
      if ((char *)0x1f < pcStack_98 + (-8 - (longlong)pcVar3)) {
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar2 = uStack_80 + 0x28;
    }
    thunk_FUN_140392840(pcVar3,uVar2);
  }
  return;
}



// =========================================================
// request: 14007f2c0
// function: FUN_14007f2c0 @ 14007f2c0 (body 14007f2c0..14008128a)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_14007f2c0(longlong param_1)

{
  int *piVar1;
  undefined4 uVar2;
  undefined8 uVar3;
  longlong *plVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  code *pcVar10;
  undefined2 uVar11;
  undefined2 uVar12;
  undefined4 uVar13;
  int iVar14;
  char *pcVar15;
  undefined8 *puVar16;
  longlong lVar17;
  undefined8 uVar18;
  longlong lVar19;
  longlong lVar20;
  code *pcVar21;
  ulonglong uVar22;
  code *pcVar23;
  byte bVar24;
  undefined *puVar25;
  longlong lVar26;
  code *pcVar27;
  uint uVar28;
  undefined8 in_stack_fffffffffffffc38;
  undefined *puStack_3a8;
  code *pcStack_3a0;
  undefined **ppuStack_370;
  undefined *puStack_368;
  code *pcStack_360;
  undefined **ppuStack_330;
  undefined8 uStack_328;
  char *pcStack_320;
  undefined8 uStack_318;
  undefined4 uStack_310;
  code *pcStack_308;
  code *pcStack_300;
  undefined8 uStack_2f8;
  char *pcStack_2f0;
  undefined8 uStack_2e8;
  undefined4 uStack_2e0;
  longlong *plStack_2d8;
  char *pcStack_2d0;
  undefined8 uStack_2c8;
  undefined8 uStack_2c0;
  undefined8 uStack_2b8;
  undefined8 uStack_2b0;
  undefined8 uStack_2a8;
  undefined8 uStack_2a0;
  undefined8 uStack_298;
  undefined8 uStack_290;
  undefined8 uStack_288;
  undefined8 uStack_280;
  undefined8 uStack_278;
  undefined8 uStack_270;
  undefined8 uStack_268;
  undefined8 uStack_260;
  undefined8 uStack_258;
  undefined4 uStack_250;
  undefined1 uStack_24c;
  undefined1 uStack_24b;
  undefined2 uStack_24a;
  undefined4 uStack_248;
  undefined1 uStack_244;
  undefined1 uStack_243;
  undefined2 uStack_242;
  undefined8 uStack_240;
  undefined8 uStack_238;
  undefined4 *puStack_210;
  undefined1 auStack_208 [56];
  undefined1 *puStack_1d0;
  undefined8 *puStack_1c8;
  undefined8 *puStack_1c0;
  code *pcStack_1b8;
  code *pcStack_1b0;
  undefined8 uStack_1a8;
  code *pcStack_198;
  code *pcStack_190;
  undefined8 uStack_188;
  undefined8 uStack_180;
  undefined8 uStack_178;
  longlong lStack_170;
  longlong lStack_168;
  longlong lStack_160;
  ulonglong uStack_158;
  int aiStack_148 [2];
  undefined *puStack_140;
  undefined8 *puStack_138;
  longlong *plStack_130;
  undefined8 uStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  char *pcStack_108;
  longlong lStack_100;
  longlong lStack_f8;
  undefined8 *puStack_f0;
  byte bStack_e8;
  undefined1 uStack_e7;
  undefined1 uStack_e6;
  undefined1 uStack_e5;
  undefined4 uStack_e4;
  undefined4 auStack_e0 [2];
  char cStack_d8;
  undefined4 *puStack_a8;
  undefined4 uStack_80;
  undefined8 *puStack_78;
  longlong *plStack_70;
  undefined8 *puStack_68;
  undefined8 uStack_60;
  
  uStack_60 = 0xfffffffffffffffe;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  _setmaxstdio(0x2000);
  uVar18 = *(undefined8 *)(*(longlong *)(param_1 + 8) + 0x1b4);
  uStack_240 = 5;
  uStack_238 = 0xf;
  uStack_24b = 0;
  uStack_24a = 0;
  uStack_248 = 0;
  uStack_244 = 0;
  uStack_243 = 0;
  uStack_242 = 0;
  uStack_250 = 0x61746164;
  uStack_24c = 0x2f;
  uVar3 = *(undefined8 *)(param_1 + 0x80);
  puStack_68 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x4c0)
  ;
  if (puStack_68 == (undefined8 *)0x0) {
    FUN_1409bc760(0x4c0);
  }
  plStack_70 = (longlong *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
  if (plStack_70 == (longlong *)0x0) {
    FUN_1409bc760(0x70);
  }
  uStack_128 = (char *)0x0;
  plStack_2d8 = (longlong *)0x0;
  FUN_140a92d20(plStack_70,&plStack_2d8,&uStack_128);
  plStack_2d8 = plStack_70;
  FUN_1405e0fc0(puStack_68,&plStack_2d8);
  *puStack_68 = &UNK_14efc6ee0;
  puStack_68[3] = &UNK_14efc7a40;
  plStack_130 = puStack_68 + 0x67;
  puStack_68[0x69] = 5;
  puStack_68[0x6a] = 0xf;
  puStack_68[0x67] = CONCAT26(uStack_24a,CONCAT15(uStack_24b,CONCAT14(uStack_24c,uStack_250)));
  puStack_68[0x68] = CONCAT26(uStack_242,CONCAT15(uStack_243,CONCAT14(uStack_244,uStack_248)));
  puStack_138 = puStack_68 + 0x6b;
  puStack_68[0x6b] = 0;
  puStack_68[0x6c] = 0;
  puStack_68[0x6d] = 0;
  puStack_68[0x6e] = 0xf;
  puStack_78 = puStack_68 + 0x6f;
  puStack_68[0x6f] = 0;
  puStack_68[0x70] = 0;
  puStack_68[0x71] = 0;
  puStack_68[0x72] = 0xf;
  *(undefined1 *)(puStack_68 + 0x73) = 0;
  puStack_68[0x74] = uVar3;
  puStack_68[0x78] = 0;
  puStack_68[0x79] = 0;
  puStack_68[0x7a] = 0;
  puStack_68[0x7b] = 0;
  pcVar15 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar15 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  puVar16 = puStack_68;
  puStack_1c8 = puStack_68 + 0x78;
  puStack_68[0x78] = pcVar15;
  puStack_68[0x7a] = 0x11;
  puStack_68[0x7b] = 0x1f;
  uVar3 = s_Minecraft_Bedrock_14f5a86b4._8_8_;
  *(undefined8 *)pcVar15 = s_Minecraft_Bedrock_14f5a86b4._0_8_;
  *(undefined8 *)(pcVar15 + 8) = uVar3;
  pcVar15[0x10] = 'k';
  pcVar15[0x11] = '\0';
  plStack_70 = puStack_68 + 0x7c;
  puStack_68[0x7c] = 0;
  puStack_68[0x7d] = param_1;
  puStack_1c0 = puStack_68 + 0x7e;
  puStack_68[0x7f] = puStack_68 + 0x7f;
  puStack_68[0x80] = puStack_68 + 0x7f;
  *(undefined4 *)(puStack_68 + 0x81) = 0;
  puStack_68[0x7e] = &UNK_14f0005f0;
  *(undefined4 *)(puStack_68 + 0x82) = 0;
  puStack_68[0x83] = 0;
  puStack_68[0x84] = 0;
  puStack_68[0x85] = 0;
  puStack_68[0x86] = 0;
  puStack_68[0x87] = 0;
  puStack_68[0x88] = 0;
  puStack_68[0x89] = 0;
  puStack_68[0x8a] = 0;
  puStack_68[0x8b] = 0;
  _Mtx_init_in_situ(puStack_68 + 0x82,2);
  puVar16[0x8c] = 0;
  puVar16[0x7e] = &UNK_14efc8b00;
  puVar16[0x8d] = &UNK_14efc8b10;
  puVar16[0x75] = 0;
  puVar16[0x76] = uVar18;
  uVar13 = GetWindowLongPtrW(puVar16[0x74],0xfffffff0);
  *(undefined4 *)(puVar16 + 0x77) = uVar13;
  if ((*(int *)(*(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)__tls_index * 8) + 4)
       < _DAT_1528d1c58) && (FUN_14e939160(&DAT_1528d1c58), _DAT_1528d1c58 == -1)) {
    FUN_1405f7430(&DAT_1528d1a20);
    FUN_14e935bf0(FUN_1405f8c50);
    FUN_14e939220(&DAT_1528d1c58);
  }
  if (_DAT_1528d1a78 < 0x10) {
    puVar25 = &DAT_1528d1a60;
  }
  else {
    puVar25 = _DAT_1528d1a60;
  }
  iVar14 = _Mtx_lock(&DAT_1528cbd78);
  if (iVar14 == 0) {
    if (_DAT_1528cbdc4 != 0x7fffffff) {
      if (_DAT_1528cbd70 != 0) {
        strncpy(_DAT_1528cbd70 + 0x678,puVar25,0x20);
      }
      _Mtx_unlock(&DAT_1528cbd78);
      FUN_14e937304(FUN_140083a30,0);
      puVar16 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30)
      ;
      if (puVar16 == (undefined8 *)0x0) {
        FUN_1409bc760(0x30);
      }
      *(undefined1 *)(puVar16 + 5) = 0;
      *puVar16 = 0;
      puVar16[1] = 0;
      puVar16[2] = 0;
      iVar14 = FUN_14e935e38(3,3,puVar16);
      if (-1 < iVar14) {
        uStack_128 = (char *)0x0;
        uStack_120 = (undefined8 *)0x0;
        iVar14 = FUN_14e937aa4(&uStack_128);
        if (-1 < iVar14) {
          func_0x00014e943620(puVar16 + 2);
          *(undefined4 *)(puVar16 + 3) = (undefined4)uStack_128;
          *(undefined4 *)((longlong)puVar16 + 0x1c) = uStack_128._4_4_;
          *(undefined4 *)(puVar16 + 4) = (undefined4)uStack_120;
          *(undefined4 *)((longlong)puVar16 + 0x24) = uStack_120._4_4_;
          if (*(char *)(puVar16 + 5) == '\0') {
            *(undefined1 *)(puVar16 + 5) = 1;
          }
          func_0x00014e943644(puVar16 + 2);
        }
        FUN_14e937b14(*puVar16,puVar16,FUN_14008e540,puVar16 + 1);
      }
      plVar4 = (longlong *)*plStack_70;
      *plStack_70 = (longlong)puVar16;
      if (plVar4 != (longlong *)0x0) {
        FUN_14e937bb8(plVar4[1],1);
        if (*plVar4 != 0) {
          FUN_14e936024(*plVar4,0,0,0);
        }
        thunk_FUN_140392840(plVar4,0x30);
      }
      *puStack_68 = &UNK_14efc7b10;
      puStack_68[3] = &UNK_14efc8670;
      puStack_78 = puStack_68 + 0x8e;
      puStack_68[0x8e] = 0;
      puStack_68[0x8f] = 0;
      puStack_68[0x90] = 0;
      puStack_68[0x91] = 0xf;
      puStack_1c8 = puStack_68 + 0x92;
      plStack_70 = puStack_68 + 0x93;
      plStack_130 = puStack_68 + 0x94;
      puStack_68[0x96] = 0;
      puStack_68[0x97] = 0;
      puStack_68[0x92] = 0;
      puStack_68[0x93] = 0;
      *(undefined8 *)((longlong)puStack_68 + 0x49c) = 0;
      *(undefined8 *)((longlong)puStack_68 + 0x4a4) = 0;
      lVar19 = _DAT_1528c10e8;
      LOCK();
      _DAT_1528c10e8 = _DAT_1528c10e8 + 1;
      UNLOCK();
      puStack_1c0 = puStack_68 + 0x96;
      if (_DAT_1528c10e0 == (longlong *)0x0) {
        LOCK();
        UNLOCK();
        _DAT_1528c10e8 = lVar19;
        FUN_1400a68b0(&uStack_128);
      }
      else {
        uStack_128 = (char *)_DAT_1528c10e0;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        LOCK();
        _DAT_1528c10e8 = _DAT_1528c10e8 + -1;
        UNLOCK();
      }
      plVar4 = plStack_70;
      if (*plStack_70 != 0) {
        FUN_1400b2ca0(plStack_70);
      }
      puVar16 = puStack_68;
      plVar9 = (longlong *)uStack_128;
      plVar8 = plStack_130;
      *plVar4 = (longlong)uStack_128;
      uStack_128 = (char *)CONCAT44(_UNK_14efc868c,_DAT_14efc8688);
      uStack_120 = (undefined8 *)CONCAT44(_UNK_14efc8694,_UNK_14efc8690);
      if (*plStack_130 != 0) {
        func_0x000140076700(plStack_130);
      }
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(plVar9,puVar16[0x74],&uStack_128,plVar8);
      puVar16 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20)
      ;
      if (puVar16 == (undefined8 *)0x0) {
        FUN_1409bc760(0x20);
      }
      *puVar16 = &UNK_14efc6ec0;
      puVar16[1] = 0;
      puVar16[2] = 0xbf80000000000000;
      *(undefined4 *)(puVar16 + 3) = 0;
      FUN_1400837b0(puVar16);
      puStack_138 = puVar16;
      lVar17 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      lVar19 = *(longlong *)(lVar17 + 0x28);
      *(undefined8 **)(lVar17 + 0x28) = puStack_138;
      if (lVar19 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19,1);
      }
      uVar18 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      uStack_128 = &UNK_14efc9d30;
      uStack_120 = puStack_68;
      puStack_f0 = &uStack_128;
      lVar19 = FUN_1400abd50(uVar18);
      if (lVar19 != 0) {
        FUN_1400ac130(lVar19,&uStack_128);
      }
      if (puStack_f0 != (undefined8 *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_f0,puStack_f0 != &uStack_128);
      }
      lVar19 = *(longlong *)(param_1 + 0x78);
      *(undefined8 **)(param_1 + 0x78) = puStack_68;
      puVar16 = puStack_68;
      if (lVar19 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19,1);
        puVar16 = *(undefined8 **)(param_1 + 0x78);
      }
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
      FUN_14e937878(*(undefined8 *)(param_1 + 0x58),param_1,FUN_140081a60,param_1 + 0x60);
      uVar11 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      uVar12 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      puVar16 = (undefined8 *)
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x2f8);
      if (puVar16 == (undefined8 *)0x0) {
        FUN_1409bc760(0x2f8);
      }
      puVar16[1] = 0x100000001;
      *puVar16 = &UNK_14efc9a10;
      if (*(longlong *)(param_1 + 0x48) == 0) {
        pcVar23 = (code *)0x0;
      }
      else {
        LOCK();
        piVar1 = (int *)(*(longlong *)(param_1 + 0x48) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
        pcVar23 = *(code **)(param_1 + 0x48);
      }
      pcVar27 = *(code **)(param_1 + 0x40);
      pcStack_198 = pcVar27;
      pcStack_190 = pcVar23;
      puStack_68 = puVar16;
      FUN_140086bd0(puVar16 + 2);
      puVar5 = puStack_68;
      puStack_68[2] = &UNK_14efc7a60;
      puStack_68[0x21] = 0;
      puStack_68[0x22] = 0;
      puStack_68[0x23] = 0;
      puStack_68[0x24] = 0;
      puStack_68[0x25] = 0;
      if (pcVar23 == (code *)0x0) {
        pcVar21 = (code *)0x0;
      }
      else {
        LOCK();
        *(int *)(pcVar23 + 8) = *(int *)(pcVar23 + 8) + 1;
        UNLOCK();
        pcVar21 = pcStack_190;
        pcVar27 = pcStack_198;
      }
      plStack_130 = puStack_68 + 0x24;
      puStack_68[0x24] = pcVar27;
      puStack_68[0x25] = pcVar21;
      *(undefined2 *)(puStack_68 + 0x26) = uVar12;
      *(undefined2 *)((longlong)puStack_68 + 0x132) = uVar11;
      puStack_68[0x27] = 0;
      *(undefined4 *)(puStack_68 + 0x28) = 0;
      puStack_68[0x29] = 0;
      puStack_68[0x2a] = 0;
      puStack_68[0x2b] = 0;
      puStack_68[0x2c] = 0;
      puStack_68[0x2d] = 0;
      puStack_68[0x2e] = 0;
      puStack_68[0x2f] = 0;
      puStack_68[0x30] = 0;
      puStack_68[0x31] = 0;
      plStack_70 = puVar16 + 2;
      _Mtx_init_in_situ(puStack_68 + 0x28,2);
      puVar5[0x32] = 0;
      puVar5[0x33] = 0;
      lVar19 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0xd8);
      if (lVar19 == 0) {
        FUN_1409bc760(0xd8);
      }
      puStack_138 = puStack_68 + 0x32;
      *(longlong *)lVar19 = lVar19;
      *(longlong *)(lVar19 + 8) = lVar19;
      *(longlong *)(lVar19 + 0x10) = lVar19;
      *(undefined2 *)(lVar19 + 0x18) = 0x101;
      puStack_68[0x32] = lVar19;
      uStack_242 = 0;
      uStack_240 = 0xe;
      uStack_238 = 0xf;
      uStack_250 = 0x656d6147;
      uStack_24c = 0x43;
      uStack_24b = 0x6f;
      uStack_24a = 0x6572;
      uStack_248 = 0x706e4920;
      uStack_244 = 0x75;
      uStack_243 = 0x74;
      puVar16 = puStack_68;
      if (_DAT_1528d3d68 == 0) {
        lVar19 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
        if (lVar19 == 0) {
          FUN_1409bc760(0x70);
        }
        uStack_128 = "Main Thread";
        uStack_120 = (undefined8 *)0xb;
        puStack_78 = (undefined8 *)lVar19;
        FUN_1407708a0(lVar19,&uStack_128,0x3c);
        puVar16 = puStack_68;
        lVar19 = _DAT_1528d3d68;
        _DAT_1528d3d68 = (longlong)puStack_78;
        if (lVar19 != 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19,1);
        }
      }
      if (_DAT_1528d41f0 == (char *)0x0) {
        _DAT_00000000 = 0xdeadc0de;
      }
      puStack_78 = puVar16 + 0x34;
      if (*_DAT_1528d41f0 == '\0') {
        _DAT_00000000 = 0xdeadc0de;
      }
      FUN_140772400(puStack_78,_DAT_1528d4200,_DAT_1528d3d68,&uStack_250);
      puStack_68[0x5e] = 0;
      plStack_2d8 = (longlong *)((ulonglong)plStack_2d8 & 0xffffffff00000000);
      FUN_1400a1c40(&uStack_128,&plStack_2d8,&puStack_368);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7a98);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7aa0);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7aa8);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ab0);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ab8);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ac0);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ac8);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ad0);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ad8);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ae0);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7ae8);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7af0);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7af8);
      FUN_1400b1ef0(&uStack_128,&plStack_2d8,&UNK_14efc7b00);
      puVar16 = puStack_68;
      plVar4 = plStack_70;
      if (&uStack_128 == puStack_68 + 3) {
        lVar19 = uStack_110;
      }
      else {
        uVar13 = (undefined4)uStack_128;
        uStack_128 = (char *)CONCAT44(uStack_128._4_4_,*(undefined4 *)(puStack_68 + 3));
        *(undefined4 *)(puStack_68 + 3) = uVar13;
        puVar5 = (undefined8 *)puStack_68[4];
        puStack_68[4] = uStack_120;
        lVar17 = puStack_68[5];
        puStack_68[5] = uStack_118;
        lVar26 = puStack_68[6];
        pcVar15 = (char *)puStack_68[7];
        lVar19 = puStack_68[6];
        puStack_68[6] = uStack_110;
        puStack_68[7] = pcStack_108;
        lVar20 = puStack_68[8];
        puStack_68[8] = lStack_100;
        lVar7 = puStack_68[9];
        puVar6 = (undefined8 *)puStack_68[10];
        puStack_68[9] = lStack_f8;
        puStack_68[10] = puStack_f0;
        uStack_120 = puVar5;
        uStack_118 = lVar17;
        uStack_110 = lVar26;
        pcStack_108 = pcVar15;
        lStack_100 = lVar20;
        lStack_f8 = lVar7;
        puStack_f0 = puVar6;
      }
      if (lVar19 != 0) {
        uVar22 = lStack_100 - lVar19;
        lVar17 = lVar19;
        if (0xfff < uVar22) {
          lVar17 = *(longlong *)(lVar19 + -8);
          if (0x1f < (ulonglong)((lVar19 + -8) - lVar17)) goto LAB_140081260;
          uVar22 = uVar22 + 0x27;
        }
        thunk_FUN_140392840(lVar17,uVar22);
        uStack_110 = 0;
        pcStack_108 = (char *)0x0;
        lStack_100 = 0;
      }
      *(undefined8 *)uStack_120[1] = 0;
      puVar5 = (undefined8 *)*uStack_120;
      while (puVar5 != (undefined8 *)0x0) {
        puVar6 = (undefined8 *)*puVar5;
        thunk_FUN_140392840(puVar5,0x18);
        puVar5 = puVar6;
      }
      thunk_FUN_140392840(uStack_120,0x18);
      if (pcVar23 != (code *)0x0) {
        LOCK();
        pcVar27 = pcVar23 + 8;
        *(int *)pcVar27 = *(int *)pcVar27 + -1;
        UNLOCK();
        if (*(int *)pcVar27 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar23);
          LOCK();
          pcVar27 = pcVar23 + 0xc;
          *(int *)pcVar27 = *(int *)pcVar27 + -1;
          UNLOCK();
          if (*(int *)pcVar27 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar23);
          }
        }
      }
      *(longlong **)(param_1 + 0x68) = plVar4;
      lVar19 = *(longlong *)(param_1 + 0x70);
      *(undefined8 **)(param_1 + 0x70) = puVar16;
      if (lVar19 != 0) {
        LOCK();
        piVar1 = (int *)(lVar19 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19);
          LOCK();
          piVar1 = (int *)(lVar19 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19);
          }
        }
      }
      lVar19 = *(longlong *)(param_1 + 0x68);
      uStack_120 = (undefined8 *)0x0;
      uStack_250 = 0;
      uStack_24c = 0;
      uStack_24b = 0;
      uStack_24a = 0;
      uStack_128 = (char *)(lVar19 + 0x128);
      iVar14 = func_0x00014e943610(&uStack_250);
      if (iVar14 < 0) {
LAB_140080503:
        puStack_368 = (undefined *)CONCAT44(puStack_368._4_4_,iVar14);
        pcStack_360 = (code *)&UNK_14efcc3e0;
        pcVar15 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
        if (pcVar15 == (char *)0x0) {
          FUN_1409bc760(0x40);
        }
        uVar18 = s_Critical_Failure__GameInput_Runt_14f8111c7._40_8_;
        *(undefined8 *)(pcVar15 + 0x20) = s_Critical_Failure__GameInput_Runt_14f8111c7._32_8_;
        *(undefined8 *)(pcVar15 + 0x28) = uVar18;
        uVar18 = s_Critical_Failure__GameInput_Runt_14f8111c7._24_8_;
        *(undefined8 *)(pcVar15 + 0x10) = s_Critical_Failure__GameInput_Runt_14f8111c7._16_8_;
        *(undefined8 *)(pcVar15 + 0x18) = uVar18;
        uVar18 = s_Critical_Failure__GameInput_Runt_14f8111c7._8_8_;
        *(undefined8 *)pcVar15 = s_Critical_Failure__GameInput_Runt_14f8111c7._0_8_;
        *(undefined8 *)(pcVar15 + 8) = uVar18;
        pcVar15[0x30] = ' ';
        pcVar15[0x31] = 'l';
        pcVar15[0x32] = 'o';
        pcVar15[0x33] = 'a';
        pcVar15[0x34] = 'd';
        pcVar15[0x35] = 'e';
        pcVar15[0x36] = 'd';
        pcVar15[0x37] = '.';
        pcVar15[0x38] = '\0';
        uStack_118 = _DAT_14efc9cb8;
        uStack_110 = _UNK_14efc9cc0;
        uStack_128 = (char *)CONCAT44(_UNK_14efc9cac,_DAT_14efc9ca8);
        uStack_120 = (undefined8 *)CONCAT44(_UNK_14efc9cb4,_UNK_14efc9cb0);
        lStack_100 = 0;
        lStack_f8 = 0x38;
        puStack_f0 = (undefined8 *)0x3f;
        uStack_e6 = 0;
        uStack_e4 = 0;
        auStack_e0[0] = 0;
        cStack_d8 = '\x01';
        pcStack_108 = pcVar15;
        FUN_1403ad450(&plStack_2d8,&uStack_128);
        pcStack_198 = (code *)0x0;
        pcStack_190 = (code *)0x0;
        uStack_188 = 0;
        FUN_1403ad610(&uStack_250,&puStack_368,&plStack_2d8,&pcStack_198);
        if ((cStack_d8 == '\x01') && ((undefined8 *)0xf < puStack_f0)) {
          puVar16 = (undefined8 *)((longlong)puStack_f0 + 1);
          pcVar15 = pcStack_108;
          if ((undefined8 *)0xfff < puVar16) {
            pcVar15 = *(char **)(pcStack_108 + -8);
            if ((char *)0x1f < pcStack_108 + (-8 - (longlong)pcVar15)) goto LAB_140081260;
            puVar16 = puStack_f0 + 5;
          }
          thunk_FUN_140392840(pcVar15,puVar16);
        }
        FUN_140079950(&pcStack_198,&uStack_250);
      }
      else {
        iVar14 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                           (CONCAT26(uStack_24a,CONCAT15(uStack_24b,CONCAT14(uStack_24c,uStack_250))
                                    ),&UNK_14efc9698,&uStack_120);
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        if ((uStack_120 != (undefined8 *)0x0) &&
           (lVar17 = *(longlong *)uStack_128, *(undefined8 **)uStack_128 = uStack_120, lVar17 != 0))
        {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        }
        if (iVar14 < 0) goto LAB_140080503;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(*(longlong *)(lVar19 + 0x128),0x42);
        uStack_250 = 0;
        uStack_24c = 0;
        uStack_24b = 0;
        uStack_24a = 0;
        puStack_210 = (undefined4 *)0x0;
        puStack_1d0 = (undefined1 *)0x0;
        FUN_140079a70(&uStack_128);
        plStack_2d8 = (longlong *)0xc4a550f2f146e85d;
        pcStack_2d0 = "-";
        uStack_2c8 = 1;
        uStack_2c0 = CONCAT44(uStack_2c0._4_4_,0x88);
        pcStack_198 = FUN_1400aa6d0;
        pcStack_190 = FUN_1403afb90;
        lVar20 = FUN_1400a1f60(&uStack_128,&pcStack_198,&plStack_2d8);
        lVar17 = lStack_f8;
        uVar13 = (undefined4)((ulonglong)in_stack_fffffffffffffc38 >> 0x20);
        if (bStack_e8 == 0) {
          if (lStack_100 != 0) {
            for (lVar26 = lStack_100; lVar26 != lVar17; lVar26 = lVar26 + 0x40) {
              FUN_14009c590(&lStack_100,lVar26);
              uVar13 = (undefined4)((ulonglong)in_stack_fffffffffffffc38 >> 0x20);
            }
            uVar22 = (longlong)puStack_f0 - lStack_100;
            lVar17 = lStack_100;
            if (0xfff < uVar22) {
              lVar17 = *(longlong *)(lStack_100 + -8);
              if (0x1f < (ulonglong)((lStack_100 + -8) - lVar17)) goto LAB_140081260;
              uVar22 = uVar22 | 0x27;
            }
            thunk_FUN_140392840(lVar17,uVar22);
            lStack_100 = 0;
            lStack_f8 = 0;
            puStack_f0 = (undefined8 *)0x0;
          }
          FUN_14009c650(&uStack_118);
        }
        if (lVar20 != 0) {
          puStack_368 = &UNK_14efc9d00;
          pcStack_360 = FUN_14e936640;
          puStack_3a8 = &UNK_14efc9cd0;
          pcStack_3a0 = FUN_14e9366c0;
          ppuStack_370 = &puStack_3a8;
          ppuStack_330 = &puStack_368;
          FUN_140087510(&uStack_128,lVar20,ppuStack_370,&puStack_368);
          plVar4 = (longlong *)
                   CONCAT26(uStack_24a,CONCAT15(uStack_24b,CONCAT14(uStack_24c,uStack_250)));
          uStack_250 = SUB84(uStack_128,0);
          uStack_24c = (undefined1)((ulonglong)uStack_128 >> 0x20);
          uStack_24b = (undefined1)((ulonglong)uStack_128 >> 0x28);
          uStack_24a = (undefined2)((ulonglong)uStack_128 >> 0x30);
          uStack_128 = (char *)plVar4;
          FUN_1400b2450(&uStack_248,&uStack_120);
          FUN_1400b2450(auStack_208,auStack_e0);
          if ((longlong *)uStack_128 != (longlong *)0x0) {
            plStack_2d8 = (longlong *)uStack_128;
            lVar17 = CONCAT44(uStack_e4,
                              CONCAT13(uStack_e5,CONCAT12(uStack_e6,CONCAT11(uStack_e7,bStack_e8))))
            ;
            if (lVar17 == 0) goto LAB_140081286;
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar17,&plStack_2d8);
            uStack_128 = (char *)0x0;
          }
          if (puStack_a8 != (undefined4 *)0x0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_a8,puStack_a8 != auStack_e0);
            puStack_a8 = (undefined4 *)0x0;
          }
          puVar16 = (undefined8 *)
                    CONCAT44(uStack_e4,
                             CONCAT13(uStack_e5,CONCAT12(uStack_e6,CONCAT11(uStack_e7,bStack_e8))));
          if (puVar16 != (undefined8 *)0x0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16,puVar16 != &uStack_120);
          }
        }
        plVar4 = (longlong *)
                 CONCAT26(uStack_24a,CONCAT15(uStack_24b,CONCAT14(uStack_24c,uStack_250)));
        if (plVar4 != (longlong *)0x0) {
          pcStack_2d0 = (char *)0x0;
          uStack_2c8 = 0;
          uStack_2c0 = 0;
          uStack_2b8 = 0;
          uStack_2b0 = 0;
          uStack_2a8 = 0;
          uStack_2a0 = 0;
          uStack_298 = 0;
          uStack_290 = 0;
          uStack_288 = 0;
          uStack_280 = 0;
          uStack_278 = 0;
          uStack_270 = 0;
          uStack_268 = 0;
          uStack_260 = 0;
          uStack_258 = 0;
          uStack_250 = 0;
          uStack_24c = 0;
          uStack_24b = 0;
          uStack_24a = 0;
          plStack_2d8 = plVar4;
          FUN_1400b2450(&pcStack_2d0,&uStack_248);
          FUN_1400b2450(&uStack_290,auStack_208);
          uVar28 = 0;
          FUN_140087810(&uStack_128,0,&plStack_2d8);
          pcVar23 = *(code **)(lVar19 + 0x180);
          pcVar27 = *(code **)(pcVar23 + 8);
          pcVar21 = pcVar23;
          if (pcVar27[0x19] == (code)0x0) {
            pcVar10 = pcVar27;
            do {
              pcVar27 = pcVar10;
              uVar28 = *(uint *)(pcVar27 + 0x20);
              if (-1 < (int)uVar28) {
                pcVar21 = pcVar27;
              }
              pcVar10 = *(code **)(pcVar27 + (uVar28 >> 0x1b & 0xfffffff0));
            } while ((*(code **)(pcVar27 + (uVar28 >> 0x1b & 0xfffffff0)))[0x19] == (code)0x0);
            uVar28 = ~uVar28 >> 0x1f;
            if (pcVar21[0x19] == (code)0x0) goto LAB_1400806a0;
LAB_1400806ab:
            if (*(longlong *)(lVar19 + 0x188) == 0x12f684bda12f684) {
              FUN_1400a4ea0();
LAB_140081286:
                    /* WARNING: Subroutine does not return */
              __Xbad_function_call_std__YAXXZ();
            }
            pcVar21 = (code *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0xd8)
            ;
            if (pcVar21 == (code *)0x0) {
              FUN_1409bc760(0xd8);
            }
            *(undefined4 *)(pcVar21 + 0x20) = 0;
            *(longlong *)(pcVar21 + 0x28) = 0;
            *(longlong *)(pcVar21 + 0x30) = 0;
            *(longlong *)(pcVar21 + 0x38) = 0;
            *(longlong *)(pcVar21 + 0x40) = 0;
            *(longlong *)(pcVar21 + 0x48) = 0;
            *(longlong *)(pcVar21 + 0x50) = 0;
            *(longlong *)(pcVar21 + 0x58) = 0;
            *(longlong *)(pcVar21 + 0x60) = 0;
            *(longlong *)(pcVar21 + 0x68) = 0;
            *(longlong *)(pcVar21 + 0x70) = 0;
            *(longlong *)(pcVar21 + 0x78) = 0;
            *(longlong *)(pcVar21 + 0x80) = 0;
            *(longlong *)(pcVar21 + 0x88) = 0;
            *(longlong *)(pcVar21 + 0x90) = 0;
            *(longlong *)(pcVar21 + 0x98) = 0;
            *(longlong *)(pcVar21 + 0xa0) = 0;
            *(longlong *)(pcVar21 + 0xa8) = 0;
            *(longlong *)(pcVar21 + 0xb0) = 0;
            *(longlong *)(pcVar21 + 0xb8) = 0;
            *(longlong *)(pcVar21 + 0xc0) = 0;
            *(longlong *)(pcVar21 + 200) = 0;
            *(longlong *)(pcVar21 + 0xd0) = 0;
            *(code **)pcVar21 = pcVar23;
            *(code **)(pcVar21 + 8) = pcVar23;
            *(code **)(pcVar21 + 0x10) = pcVar23;
            *(undefined2 *)(pcVar21 + 0x18) = 0;
            pcStack_190 = (code *)CONCAT44(pcStack_190._4_4_,uVar28);
            pcStack_198 = pcVar27;
            FUN_1400a4c70(lVar19 + 0x180,&pcStack_198,pcVar21);
          }
          else {
            if (pcVar23[0x19] != (code)0x0) goto LAB_1400806ab;
LAB_1400806a0:
            if (0 < *(int *)(pcVar21 + 0x20)) goto LAB_1400806ab;
          }
          if (pcVar21 + 0x28 != (code *)&uStack_128) {
            plVar4 = *(longlong **)(pcVar21 + 0x28);
            puVar16 = *(undefined8 **)(pcVar21 + 0x30);
            *(char **)(pcVar21 + 0x28) = uStack_128;
            *(undefined8 **)(pcVar21 + 0x30) = uStack_120;
            lVar17 = *(longlong *)(pcVar21 + 0x38);
            lVar20 = *(longlong *)(pcVar21 + 0x40);
            *(undefined4 *)(pcVar21 + 0x38) = (undefined4)uStack_118;
            *(undefined4 *)(pcVar21 + 0x3c) = uStack_118._4_4_;
            *(undefined4 *)(pcVar21 + 0x40) = (undefined4)uStack_110;
            *(undefined4 *)(pcVar21 + 0x44) = uStack_110._4_4_;
            uStack_128 = (char *)plVar4;
            uStack_120 = puVar16;
            uStack_118 = lVar17;
            uStack_110 = lVar20;
            FUN_14008a2d0(pcVar21 + 0x48,&pcStack_108);
            uVar2 = *(undefined4 *)(pcVar21 + 0xd0);
            *(undefined4 *)(pcVar21 + 0xd0) = uStack_80;
            uStack_80 = uVar2;
          }
          FUN_1400879c0(&uStack_128);
        }
        iVar14 = FUN_14e935e38(0,0,lVar19 + 0x2e0);
        if (iVar14 < 0) {
          puStack_140 = &UNK_14efcc3e0;
          aiStack_148[0] = iVar14;
          pcVar15 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
          if (pcVar15 == (char *)0x0) {
            FUN_1409bc760(0x40);
          }
          uVar18 = s_Failed_to_Create_TaskQueue_for_G_14f55310d._40_8_;
          *(undefined8 *)(pcVar15 + 0x20) = s_Failed_to_Create_TaskQueue_for_G_14f55310d._32_8_;
          *(undefined8 *)(pcVar15 + 0x28) = uVar18;
          uVar18 = s_Failed_to_Create_TaskQueue_for_G_14f55310d._24_8_;
          *(undefined8 *)(pcVar15 + 0x10) = s_Failed_to_Create_TaskQueue_for_G_14f55310d._16_8_;
          *(undefined8 *)(pcVar15 + 0x18) = uVar18;
          uVar18 = s_Failed_to_Create_TaskQueue_for_G_14f55310d._8_8_;
          *(undefined8 *)pcVar15 = s_Failed_to_Create_TaskQueue_for_G_14f55310d._0_8_;
          *(undefined8 *)(pcVar15 + 8) = uVar18;
          pcVar15[0x30] = 'k';
          pcVar15[0x31] = 's';
          pcVar15[0x32] = '\0';
          uStack_118 = _DAT_14efc96b8;
          uStack_110 = _UNK_14efc96c0;
          uStack_128 = (char *)CONCAT44(_UNK_14efc96ac,_DAT_14efc96a8);
          uStack_120 = (undefined8 *)CONCAT44(_UNK_14efc96b4,_UNK_14efc96b0);
          lStack_100 = 0;
          lStack_f8 = 0x32;
          puStack_f0 = (undefined8 *)0x3f;
          uStack_e6 = 0;
          uStack_e4 = 0;
          auStack_e0[0] = 0;
          cStack_d8 = '\x01';
          pcStack_108 = pcVar15;
          FUN_1403ad450(&uStack_2f8,&uStack_128);
          pcStack_1b8 = (code *)0x0;
          pcStack_1b0 = (code *)0x0;
          uStack_1a8 = 0;
          FUN_1403ad610(&pcStack_198,aiStack_148,&uStack_2f8,&pcStack_1b8);
          if ((cStack_d8 == '\x01') && ((undefined8 *)0xf < puStack_f0)) {
            puVar16 = (undefined8 *)((longlong)puStack_f0 + 1);
            pcVar15 = pcStack_108;
            if ((undefined8 *)0xfff < puVar16) {
              pcVar15 = *(char **)(pcStack_108 + -8);
              if ((char *)0x1f < pcStack_108 + (-8 - (longlong)pcVar15)) goto LAB_140081260;
              puVar16 = puStack_f0 + 5;
            }
            thunk_FUN_140392840(pcVar15,puVar16);
          }
          FUN_140079950(&uStack_128,&pcStack_198);
        }
        else {
          iVar14 = FUN_14e936164(*(undefined8 *)(lVar19 + 0x2e0),lVar19,FUN_140087b90,lVar19 + 0x108
                                );
          if (iVar14 < 0) {
            puStack_140 = &UNK_14efcc3e0;
            aiStack_148[0] = iVar14;
            pcVar15 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40)
            ;
            if (pcVar15 == (char *)0x0) {
              FUN_1409bc760(0x40);
            }
            uVar18 = s_Failed_to_Register_TaskQueue_Mon_14f551b76._40_8_;
            *(undefined8 *)(pcVar15 + 0x20) = s_Failed_to_Register_TaskQueue_Mon_14f551b76._32_8_;
            *(undefined8 *)(pcVar15 + 0x28) = uVar18;
            uVar18 = s_Failed_to_Register_TaskQueue_Mon_14f551b76._24_8_;
            *(undefined8 *)(pcVar15 + 0x10) = s_Failed_to_Register_TaskQueue_Mon_14f551b76._16_8_;
            *(undefined8 *)(pcVar15 + 0x18) = uVar18;
            uVar18 = s_Failed_to_Register_TaskQueue_Mon_14f551b76._8_8_;
            *(undefined8 *)pcVar15 = s_Failed_to_Register_TaskQueue_Mon_14f551b76._0_8_;
            *(undefined8 *)(pcVar15 + 8) = uVar18;
            pcVar15[0x30] = 'u';
            pcVar15[0x31] = 't';
            pcVar15[0x32] = ' ';
            pcVar15[0x33] = 't';
            pcVar15[0x34] = 'a';
            pcVar15[0x35] = 's';
            pcVar15[0x36] = 'k';
            pcVar15[0x37] = 's';
            pcVar15[0x38] = '\0';
            uStack_118 = _DAT_14efc96d8;
            uStack_110 = _UNK_14efc96e0;
            uStack_128 = (char *)CONCAT44(_UNK_14efc96cc,_DAT_14efc96c8);
            uStack_120 = (undefined8 *)CONCAT44(_UNK_14efc96d4,_UNK_14efc96d0);
            lStack_100 = 0;
            lStack_f8 = 0x38;
            puStack_f0 = (undefined8 *)0x3f;
            uStack_e6 = 0;
            uStack_e4 = 0;
            auStack_e0[0] = 0;
            cStack_d8 = '\x01';
            pcStack_108 = pcVar15;
            FUN_1403ad450(&uStack_2f8,&uStack_128);
            pcStack_1b8 = (code *)0x0;
            pcStack_1b0 = (code *)0x0;
            uStack_1a8 = 0;
            FUN_1403ad610(&pcStack_198,aiStack_148,&uStack_2f8,&pcStack_1b8);
            if ((cStack_d8 == '\x01') && ((undefined8 *)0xf < puStack_f0)) {
              puVar16 = (undefined8 *)((longlong)puStack_f0 + 1);
              pcVar15 = pcStack_108;
              if ((undefined8 *)0xfff < puVar16) {
                pcVar15 = *(char **)(pcStack_108 + -8);
                if ((char *)0x1f < pcStack_108 + (-8 - (longlong)pcVar15)) goto LAB_140081260;
                puVar16 = puStack_f0 + 5;
              }
              thunk_FUN_140392840(pcVar15,puVar16);
            }
            FUN_140079950(&uStack_128,&pcStack_198);
          }
          else {
            iVar14 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                               (*(undefined8 *)(lVar19 + 0x128),0,0x40020,1,CONCAT44(uVar13,1),
                                lVar19,FUN_140087dc0,lVar19 + 0xf8);
            if (iVar14 < 0) {
              puStack_140 = &UNK_14efcc3e0;
              aiStack_148[0] = iVar14;
              pcVar15 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                          (PTR_DAT_15233e1a8,0x50);
              if (pcVar15 == (char *)0x0) {
                FUN_1409bc760(0x50);
              }
              uVar18 = s_GameInput_failed_to_Register_Inp_14f7f49a3._67_8_;
              *(ulonglong *)(pcVar15 + 0x3b) =
                   CONCAT35(s_GameInput_failed_to_Register_Inp_14f7f49a3._64_3_,
                            s_GameInput_failed_to_Register_Inp_14f7f49a3._59_5_);
              *(undefined8 *)(pcVar15 + 0x43) = uVar18;
              uVar18 = CONCAT53(s_GameInput_failed_to_Register_Inp_14f7f49a3._59_5_,
                                s_GameInput_failed_to_Register_Inp_14f7f49a3._56_3_);
              *(undefined8 *)(pcVar15 + 0x30) = s_GameInput_failed_to_Register_Inp_14f7f49a3._48_8_;
              *(undefined8 *)(pcVar15 + 0x38) = uVar18;
              uVar18 = s_GameInput_failed_to_Register_Inp_14f7f49a3._40_8_;
              *(undefined8 *)(pcVar15 + 0x20) = s_GameInput_failed_to_Register_Inp_14f7f49a3._32_8_;
              *(undefined8 *)(pcVar15 + 0x28) = uVar18;
              uVar18 = s_GameInput_failed_to_Register_Inp_14f7f49a3._24_8_;
              *(undefined8 *)(pcVar15 + 0x10) = s_GameInput_failed_to_Register_Inp_14f7f49a3._16_8_;
              *(undefined8 *)(pcVar15 + 0x18) = uVar18;
              uVar18 = s_GameInput_failed_to_Register_Inp_14f7f49a3._8_8_;
              *(undefined8 *)pcVar15 = s_GameInput_failed_to_Register_Inp_14f7f49a3._0_8_;
              *(undefined8 *)(pcVar15 + 8) = uVar18;
              pcVar15[0x4b] = '\0';
              uStack_118 = _DAT_14efc96f8;
              uStack_110 = _UNK_14efc9700;
              uStack_128 = (char *)CONCAT44(_UNK_14efc96ec,_DAT_14efc96e8);
              uStack_120 = (undefined8 *)CONCAT44(_UNK_14efc96f4,_UNK_14efc96f0);
              lStack_100 = 0;
              lStack_f8 = 0x4b;
              puStack_f0 = (undefined8 *)0x4f;
              uStack_e6 = 0;
              uStack_e4 = 0;
              auStack_e0[0] = 0;
              cStack_d8 = '\x01';
              pcStack_108 = pcVar15;
              FUN_1403ad450(&uStack_2f8,&uStack_128);
              pcStack_1b8 = (code *)0x0;
              pcStack_1b0 = (code *)0x0;
              uStack_1a8 = 0;
              FUN_1403ad610(&pcStack_198,aiStack_148,&uStack_2f8,&pcStack_1b8);
              if ((cStack_d8 == '\x01') && ((undefined8 *)0xf < puStack_f0)) {
                puVar16 = (undefined8 *)((longlong)puStack_f0 + 1);
                pcVar15 = pcStack_108;
                if ((undefined8 *)0xfff < puVar16) {
                  pcVar15 = *(char **)(pcStack_108 + -8);
                  if ((char *)0x1f < pcStack_108 + (-8 - (longlong)pcVar15)) goto LAB_140081260;
                  puVar16 = puStack_f0 + 5;
                }
                thunk_FUN_140392840(pcVar15,puVar16);
              }
              FUN_140079950(&uStack_128,&pcStack_198);
            }
            else {
              lStack_f8 = 0;
              puStack_f0 = (undefined8 *)0x0;
              pcStack_108 = (char *)0x0;
              lStack_100 = 0;
              uStack_118 = 0;
              uStack_110 = 0;
              uStack_128 = (char *)0x0;
              uStack_120 = (undefined8 *)0x0;
              uStack_e7 = 0;
              uStack_e6 = 0;
              uStack_e5 = 0;
              uStack_e4 = 0;
              bStack_e8 = 1;
            }
          }
        }
        uStack_2f8 = 0xc4a550f2f146e85d;
        pcStack_2f0 = "-";
        uStack_2e8 = 1;
        uStack_2e0 = 200;
        pcStack_1b8 = FUN_1400aa6d0;
        pcStack_1b0 = FUN_1403afb90;
        FUN_1403afac0(&uStack_128,0x108,0x2d,&pcStack_1b8,&uStack_2f8);
        lVar19 = lStack_f8;
        if ((bStack_e8 & 1) == 0) {
          if (lStack_100 != 0) {
            for (lVar17 = lStack_100; lVar17 != lVar19; lVar17 = lVar17 + 0x40) {
              FUN_14009c590(&lStack_100,lVar17);
            }
            uVar22 = (longlong)puStack_f0 - lStack_100;
            lVar19 = lStack_100;
            if (0xfff < uVar22) {
              lVar19 = *(longlong *)(lStack_100 + -8);
              if (0x1f < (ulonglong)((lStack_100 + -8) - lVar19)) goto LAB_140081260;
              uVar22 = uVar22 | 0x27;
            }
            thunk_FUN_140392840(lVar19,uVar22);
            lStack_100 = 0;
            lStack_f8 = 0;
            puStack_f0 = (undefined8 *)0x0;
          }
          FUN_14009c650(&uStack_118);
        }
        pcStack_198 = (code *)0x0;
        pcStack_190 = (code *)0x0;
        uStack_188 = 0;
        uStack_180 = 0;
        uStack_178 = 0;
        lStack_170 = 0;
        lStack_168 = 0;
        lStack_160 = 0;
        uStack_158 = 1;
        plVar4 = (longlong *)
                 CONCAT26(uStack_24a,CONCAT15(uStack_24b,CONCAT14(uStack_24c,uStack_250)));
        if (plVar4 != (longlong *)0x0) {
          uStack_128 = (char *)plVar4;
          if (puStack_210 == (undefined4 *)0x0) {
                    /* WARNING: Subroutine does not return */
            __Xbad_function_call_std__YAXXZ();
          }
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_210,&uStack_128);
          uStack_250 = 0;
          uStack_24c = 0;
          uStack_24b = 0;
          uStack_24a = 0;
        }
        if (puStack_1d0 != (undefined1 *)0x0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_1d0,puStack_1d0 != auStack_208);
          puStack_1d0 = (undefined1 *)0x0;
        }
        if (puStack_210 != (undefined4 *)0x0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_210,puStack_210 != &uStack_248);
        }
      }
      uStack_328 = 0x6fdc517d02df6c76;
      pcStack_320 = "-";
      uStack_318 = 1;
      uStack_310 = 0x1c6;
      pcStack_308 = FUN_1400aa6d0;
      pcStack_300 = FUN_1403afb90;
      puVar16 = (undefined8 *)FUN_1403afac0(&pcStack_198,0x108,0x2d,&pcStack_308,&uStack_328);
      lVar19 = lStack_168;
      bVar24 = *(byte *)(puVar16 + 8);
      if (bVar24 == 0) {
        uStack_128 = (char *)*puVar16;
        uStack_120 = (undefined8 *)puVar16[1];
        uStack_118 = puVar16[2];
        uStack_110 = puVar16[3];
        pcStack_108 = (char *)puVar16[4];
        lStack_100 = puVar16[5];
        puVar16[2] = 0;
        puVar16[3] = 0;
        puVar16[4] = 0;
        puVar16[5] = 0;
        lStack_f8 = puVar16[6];
        puStack_f0 = (undefined8 *)puVar16[7];
        puVar16[6] = 0;
        puVar16[7] = 0;
      }
      bStack_e8 = bVar24;
      if ((uStack_158 & 1) == 0) {
        if (lStack_170 != 0) {
          for (lVar17 = lStack_170; lVar17 != lVar19; lVar17 = lVar17 + 0x40) {
            FUN_14009c590(&lStack_170,lVar17);
          }
          uVar22 = lStack_160 - lStack_170;
          lVar19 = lStack_170;
          if (0xfff < uVar22) {
            lVar19 = *(longlong *)(lStack_170 + -8);
            if (0x1f < (ulonglong)((lStack_170 + -8) - lVar19)) goto LAB_140081260;
            uVar22 = uVar22 | 0x27;
          }
          thunk_FUN_140392840(lVar19,uVar22);
          lStack_170 = 0;
          lStack_168 = 0;
          lStack_160 = 0;
        }
        bVar24 = bStack_e8;
        FUN_14009c650(&uStack_188);
      }
      if ((bVar24 & 1) == 0) {
        lVar19 = *(longlong *)(param_1 + 0x70);
        *(undefined8 *)(param_1 + 0x68) = 0;
        *(undefined8 *)(param_1 + 0x70) = 0;
        if (lVar19 != 0) {
          LOCK();
          piVar1 = (int *)(lVar19 + 8);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19);
            LOCK();
            piVar1 = (int *)(lVar19 + 0xc);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar19);
            }
          }
        }
      }
      lVar19 = lStack_f8;
      if ((bStack_e8 & 1) == 0) {
        if (lStack_100 != 0) {
          for (lVar17 = lStack_100; lVar17 != lVar19; lVar17 = lVar17 + 0x40) {
            FUN_14009c590(&lStack_100,lVar17);
          }
          uVar22 = (longlong)puStack_f0 - lStack_100;
          lVar19 = lStack_100;
          if (0xfff < uVar22) {
            lVar19 = *(longlong *)(lStack_100 + -8);
            if (0x1f < (ulonglong)((lStack_100 + -8) - lVar19)) goto LAB_140081260;
            uVar22 = uVar22 | 0x27;
          }
          thunk_FUN_140392840(lVar19,uVar22);
          lStack_100 = 0;
          lStack_f8 = 0;
          puStack_f0 = (undefined8 *)0x0;
        }
        FUN_14009c650(&uStack_118);
      }
      return 1;
    }
  }
  else {
    __Throw_Cpp_error_std__YAXH_Z(5);
  }
  _DAT_1528cbdc4 = 0x7ffffffe;
  __Throw_Cpp_error_std__YAXH_Z(6);
LAB_140081260:
                    /* WARNING: Subroutine does not return */
  _invoke_watson(0,0,0,0,0);
}



// =========================================================
// request: 1400b03e0
// function: FUN_1400b03e0 @ 1400b03e0 (body 1400b03e0..1400b0555)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1400b03e0(undefined8 param_1,undefined4 *param_2)

{
  undefined8 uVar1;
  ulonglong uVar2;
  char *pcVar3;
  undefined4 uStack_b8;
  undefined4 uStack_b4;
  undefined4 uStack_b0;
  undefined4 uStack_ac;
  undefined8 uStack_a8;
  undefined8 uStack_a0;
  char *pcStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  ulonglong uStack_80;
  undefined1 uStack_76;
  undefined8 uStack_74;
  char cStack_68;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined4 uStack_38;
  undefined4 uStack_34;
  undefined4 uStack_30;
  undefined4 uStack_2c;
  undefined1 auStack_28 [24];
  
  uStack_38 = *param_2;
  uStack_34 = param_2[1];
  uStack_30 = param_2[2];
  uStack_2c = param_2[3];
  pcStack_98 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
  if (pcStack_98 == (char *)0x0) {
    FUN_1409bc760(0x30);
  }
  uVar1 = s_Could_not_find_GameInputRedist_I_14f56b39e._24_8_;
  *(undefined8 *)(pcStack_98 + 0x10) = s_Could_not_find_GameInputRedist_I_14f56b39e._16_8_;
  *(undefined8 *)(pcStack_98 + 0x18) = uVar1;
  uVar1 = s_Could_not_find_GameInputRedist_I_14f56b39e._8_8_;
  *(undefined8 *)pcStack_98 = s_Could_not_find_GameInputRedist_I_14f56b39e._0_8_;
  *(undefined8 *)(pcStack_98 + 8) = uVar1;
  pcStack_98[0x20] = 'n';
  pcStack_98[0x21] = 's';
  pcStack_98[0x22] = 't';
  pcStack_98[0x23] = 'a';
  pcStack_98[0x24] = 'l';
  pcStack_98[0x25] = 'l';
  pcStack_98[0x26] = 'e';
  pcStack_98[0x27] = 'r';
  pcStack_98[0x28] = '\0';
  uStack_a8 = _DAT_14efc9b90;
  uStack_a0 = _UNK_14efc9b98;
  uStack_b8 = _DAT_14efc9b80;
  uStack_b4 = _UNK_14efc9b84;
  uStack_b0 = _UNK_14efc9b88;
  uStack_ac = _UNK_14efc9b8c;
  uStack_90 = 0;
  uStack_88 = 0x28;
  uStack_80 = 0x2f;
  uStack_76 = 0;
  uStack_74 = 0;
  cStack_68 = '\x01';
  FUN_1403ad450(auStack_28,&uStack_b8);
  uStack_58 = 0;
  uStack_50 = 0;
  uStack_48 = 0;
  FUN_1403ad610(param_1,&uStack_38,auStack_28,&uStack_58);
  if ((cStack_68 == '\x01') && (0xf < uStack_80)) {
    uVar2 = uStack_80 + 1;
    pcVar3 = pcStack_98;
    if (0xfff < uVar2) {
      pcVar3 = *(char **)(pcStack_98 + -8);
      if ((char *)0x1f < pcStack_98 + (-8 - (longlong)pcVar3)) {
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar2 = uStack_80 + 0x28;
    }
    thunk_FUN_140392840(pcVar3,uVar2);
  }
  return;
}



// =========================================================
// request: 141bc3b30
// function: FUN_141bc3b30 @ 141bc3b30 (body 141bc3b30..141bc3dd5)
// =========================================================

void FUN_141bc3b30(undefined8 param_1,undefined8 param_2,undefined8 param_3,undefined8 param_4)

{
  undefined8 *puVar1;
  undefined8 *puVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  char *pcVar7;
  longlong lVar8;
  ulonglong uVar9;
  undefined8 in_stack_fffffffffffffe18;
  uint uVar10;
  undefined4 auStack_1d8 [72];
  undefined1 auStack_b8 [8];
  undefined8 *puStack_b0;
  longlong lStack_a0;
  undefined8 uStack_98;
  longlong lStack_90;
  undefined8 uStack_78;
  undefined8 uStack_70;
  undefined8 uStack_68;
  char *pcStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  
  uVar10 = (uint)((ulonglong)in_stack_fffffffffffffe18 >> 0x20);
  uStack_40 = 0xfffffffffffffffe;
  uVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  uStack_78 = 0;
  uStack_70 = 0;
  uStack_68 = 0;
  uVar5 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_1);
  auStack_1d8[0] = 0;
  FUN_14099e8f0(auStack_b8,auStack_1d8,&pcStack_60);
  FUN_141b15c90(uVar6,auStack_b8,uVar5,&uStack_78);
  uStack_58 = 0;
  pcVar7 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar7 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar4 = s_PartyPlayFabError_14f562763._12_4_;
  uVar3 = s_PartyPlayFabError_14f562763._8_4_;
  uVar5 = s_PartyPlayFabError_14f562763._4_4_;
  uStack_50 = 0x11;
  uStack_48 = 0x1f;
  *(undefined4 *)pcVar7 = s_PartyPlayFabError_14f562763._0_4_;
  *(undefined4 *)(pcVar7 + 4) = uVar5;
  *(undefined4 *)(pcVar7 + 8) = uVar3;
  *(undefined4 *)(pcVar7 + 0xc) = uVar4;
  pcVar7[0x10] = 'r';
  pcVar7[0x11] = '\0';
  pcStack_60 = pcVar7;
  uVar5 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_1);
  FUN_141afab70(auStack_1d8,uVar5,&pcStack_60,auStack_b8,(ulonglong)uVar10 << 0x20);
  thunk_FUN_140392840(pcVar7,0x20);
  if (lStack_a0 != 0) {
    uVar9 = lStack_90 - lStack_a0;
    lVar8 = lStack_a0;
    if (0xfff < uVar9) {
      lVar8 = *(longlong *)(lStack_a0 + -8);
      if (0x1f < (ulonglong)((lStack_a0 + -8) - lVar8)) {
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar9 = uVar9 + 0x27;
    }
    thunk_FUN_140392840(lVar8,uVar9);
    lStack_a0 = 0;
    uStack_98 = 0;
    lStack_90 = 0;
  }
  *(undefined8 *)puStack_b0[1] = 0;
  puVar2 = (undefined8 *)*puStack_b0;
  while (puVar2 != (undefined8 *)0x0) {
    puVar1 = (undefined8 *)*puVar2;
    FUN_14099eb20(puVar2 + 2);
    thunk_FUN_140392840(puVar2,0x68);
    puVar2 = puVar1;
  }
  thunk_FUN_140392840(puStack_b0,0x68);
  FUN_140075c10(&uStack_78);
  FUN_1406f4a30(auStack_1d8,"functionName",param_2,0xb,1);
  FUN_1406f4a30(auStack_1d8,"errorMessage",param_3,3,1);
  FUN_1406f4a30(auStack_1d8,"partyId",param_4,9,1);
  FUN_141afb640(uVar6,auStack_1d8);
  FUN_141afbc50(auStack_1d8);
  return;
}



// =========================================================
// request: 141cb2060
// function: FUN_141cb2060 @ 141cb2060 (body 141cb2060..141cb2e5f)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_141cb2060(longlong param_1,undefined8 param_2,undefined8 *param_3)

{
  code *pcVar1;
  int *piVar2;
  undefined4 uVar3;
  ulonglong uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  byte bVar7;
  int iVar8;
  undefined8 *puVar9;
  ulonglong uVar10;
  char *pcVar11;
  longlong lVar12;
  ulonglong uVar13;
  undefined8 uVar14;
  longlong lVar15;
  ulonglong uVar16;
  ulonglong uVar17;
  code *pcVar18;
  undefined8 *puVar19;
  ulonglong *puVar20;
  undefined *puVar21;
  undefined8 uStack_1e8;
  undefined8 uStack_1e0;
  undefined8 uStack_1d8;
  undefined8 uStack_1d0;
  undefined8 *puStack_1a0;
  byte bStack_198;
  char cStack_190;
  char *pcStack_188;
  undefined8 uStack_180;
  longlong lStack_178;
  undefined8 *puStack_170;
  longlong lStack_168;
  ulonglong uStack_160;
  ulonglong uStack_158;
  ulonglong uStack_150;
  longlong lStack_148;
  byte bStack_140;
  undefined8 *puStack_138;
  ulonglong uStack_130;
  ulonglong uStack_128;
  longlong lStack_120;
  undefined4 uStack_118;
  undefined4 uStack_114;
  undefined4 uStack_110;
  undefined4 uStack_10c;
  uint uStack_108;
  undefined4 uStack_104;
  undefined *puStack_100;
  ulonglong uStack_f8;
  ulonglong uStack_f0;
  char *pcStack_e8;
  undefined8 uStack_e0;
  undefined8 uStack_d8;
  undefined8 uStack_d0;
  ulonglong uStack_c8;
  ulonglong uStack_c0;
  ulonglong uStack_b8;
  longlong lStack_b0;
  undefined8 *puStack_a0;
  longlong lStack_98;
  longlong lStack_90;
  longlong lStack_88;
  longlong lStack_80;
  longlong lStack_78;
  longlong lStack_70;
  longlong lStack_68;
  longlong lStack_60;
  ulonglong uStack_58;
  longlong lStack_50;
  undefined8 uStack_48;
  
  uStack_48 = 0xfffffffffffffffe;
  lStack_50 = param_1 + 0x4e8;
  func_0x00014e943620();
  uStack_1d8 = &UNK_14efca680;
  uStack_1d0 = _Thrd_yield;
  puStack_1a0 = &uStack_1d8;
  FUN_140770490(param_1 + 0x210);
  *(undefined2 *)(param_1 + 0x510) = 0;
  *(undefined4 *)(param_1 + 0x50c) = 0x80000000;
  *(undefined1 *)(param_1 + 0x514) = 0;
  *(undefined8 *)(param_1 + 0x4f0) = 0;
  func_0x00014e943644(param_1 + 0x4e8);
  LOCK();
  *(undefined4 *)(param_1 + 0x70) = 1;
  UNLOCK();
  *(undefined1 *)(param_1 + 0xd1f) = 0;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(*param_3,&uStack_130,3);
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(*param_3,&uStack_1d8,1);
  pcVar18 = uStack_1d0;
  uStack_118 = (undefined4)uStack_1d8;
  uStack_114 = uStack_1d8._4_4_;
  uStack_110 = (undefined4)uStack_1d0;
  uStack_10c = uStack_1d0._4_4_;
  bVar7 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  FUN_141cb3290(*(undefined8 *)(param_1 + 0xb0),&uStack_1d8,0);
  if ((cStack_190 == '\x01') && (((bStack_198 ^ 1) & bVar7) == 1)) {
    uStack_1e8 = 0;
    uStack_1e0 = 0;
    FUN_141cb4140(param_1,param_2,param_3,&uStack_1e8);
    goto LAB_141cb23ac;
  }
  if (uStack_128 == 0) {
    uStack_158 = 0;
  }
  else {
    LOCK();
    *(int *)(uStack_128 + 8) = *(int *)(uStack_128 + 8) + 1;
    UNLOCK();
    pcVar18 = (code *)CONCAT44(uStack_10c,uStack_110);
    uStack_158 = uStack_128;
  }
  uStack_160 = uStack_130;
  if (pcVar18 == (code *)0x0) {
    lStack_148 = 0;
  }
  else {
    LOCK();
    *(int *)(pcVar18 + 8) = *(int *)(pcVar18 + 8) + 1;
    UNLOCK();
    lStack_148 = CONCAT44(uStack_10c,uStack_110);
  }
  uVar13 = CONCAT44(uStack_114,uStack_118);
  lStack_168 = param_1;
  uStack_150 = uVar13;
  bStack_140 = bVar7;
  puStack_138 = &uStack_1d8;
  if (((uVar13 == 0) || ((*(byte *)(uVar13 + 0x211) & 1) != 0)) ||
     (*(longlong *)(*(longlong *)(uVar13 + 0x1e0) + 0x78) == 0)) {
    if (bVar7 != 0) {
      if ((cStack_190 == '\x01') && (bStack_198 != 0)) {
        FUN_141cb87b0(*(undefined8 *)(param_1 + 0xb0),0);
      }
      pcStack_e8 = (char *)0x0;
      uStack_e0 = 0;
      FUN_141cb4140(param_1,param_2,param_3,&pcStack_e8);
LAB_141cb233d:
      lVar12 = lStack_148;
      if (lStack_148 != 0) {
        LOCK();
        piVar2 = (int *)(lStack_148 + 8);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_148);
          LOCK();
          piVar2 = (int *)(lVar12 + 0xc);
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (*piVar2 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
          }
        }
      }
      uVar13 = uStack_158;
      if (uStack_158 != 0) {
        LOCK();
        piVar2 = (int *)(uStack_158 + 8);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_158);
          LOCK();
          piVar2 = (int *)(uVar13 + 0xc);
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (*piVar2 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar13);
          }
        }
      }
      pcVar18 = (code *)CONCAT44(uStack_10c,uStack_110);
LAB_141cb23ac:
      FUN_141bdb050(&uStack_1d8);
      if (pcVar18 != (code *)0x0) {
        LOCK();
        pcVar1 = pcVar18 + 8;
        *(int *)pcVar1 = *(int *)pcVar1 + -1;
        UNLOCK();
        if (*(int *)pcVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar18);
          LOCK();
          pcVar1 = pcVar18 + 0xc;
          *(int *)pcVar1 = *(int *)pcVar1 + -1;
          UNLOCK();
          if (*(int *)pcVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar18);
          }
        }
      }
      if (uStack_128 != 0) {
        LOCK();
        piVar2 = (int *)(uStack_128 + 8);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_128);
          LOCK();
          piVar2 = (int *)(uStack_128 + 0xc);
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (*piVar2 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_128);
          }
        }
      }
      return param_2;
    }
    pcStack_e8 = (char *)0x0;
    uStack_e0 = 0;
    uStack_d8 = 0;
    uStack_d0 = 0xf;
    uStack_108 = 0x405;
    puStack_100 = &UNK_14f112f10;
    iVar8 = _Mtx_lock(param_1 + 0x360);
    if (iVar8 == 0) {
      if (*(int *)(param_1 + 0x3ac) != 0x7fffffff) {
        uVar3 = *(undefined4 *)(param_1 + 0xd18);
        _Mtx_unlock(param_1 + 0x360);
        FUN_140cdfab0(param_1,param_2,uVar3,param_3,&uStack_108,&pcStack_e8,0);
        goto LAB_141cb233d;
      }
    }
    else {
      __Throw_Cpp_error_std__YAXH_Z(5);
    }
    *(undefined4 *)(param_1 + 0x3ac) = 0x7ffffffe;
    __Throw_Cpp_error_std__YAXH_Z(6);
LAB_141cb2dff:
    __Throw_Cpp_error_std__YAXH_Z(5);
  }
  else {
    if (uStack_158 == 0) {
      uStack_c0 = 0;
    }
    else {
      LOCK();
      *(int *)(uStack_158 + 8) = *(int *)(uStack_158 + 8) + 1;
      UNLOCK();
      uStack_c0 = uStack_158;
    }
    uStack_c8 = uStack_130;
    if (lStack_148 == 0) {
      lStack_b0 = 0;
    }
    else {
      LOCK();
      *(int *)(lStack_148 + 8) = *(int *)(lStack_148 + 8) + 1;
      UNLOCK();
      lStack_b0 = lStack_148;
    }
    uStack_b8 = uVar13;
    FUN_141cb6c30(param_1,0);
    puVar9 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar13);
    FUN_141cb6ff0(param_1,&uStack_108,puVar9);
    lStack_178 = param_1 + 0x360;
    iVar8 = _Mtx_lock();
    if (iVar8 != 0) goto LAB_141cb2dff;
    if (*(int *)(param_1 + 0x3ac) != 0x7fffffff) {
      puVar19 = (undefined8 *)(param_1 + 0x488);
      if (puVar19 != puVar9) {
        uVar13 = puVar9[2];
        if (0xf < (ulonglong)puVar9[3]) {
          puVar9 = (undefined8 *)*puVar9;
        }
        if (*(ulonglong *)(param_1 + 0x4a0) < uVar13) {
          FUN_14009d6d0(puVar19,uVar13);
        }
        else {
          if (0xf < *(ulonglong *)(param_1 + 0x4a0)) {
            puVar19 = *(undefined8 **)(param_1 + 0x488);
          }
          *(ulonglong *)(param_1 + 0x498) = uVar13;
          memmove(puVar19,puVar9,uVar13);
          *(undefined1 *)((longlong)puVar19 + uVar13) = 0;
        }
      }
      uVar17 = uStack_f0;
      uVar13 = uStack_f8;
      if (uStack_f8 == 0) {
        uVar13 = *(ulonglong *)(param_1 + 0x3c0);
        if (*(ulonglong *)(param_1 + 0x3c8) < 0x10) {
          puVar20 = (ulonglong *)(param_1 + 0x3b0);
        }
        else {
          puVar20 = *(ulonglong **)(param_1 + 0x3b0);
        }
        if ((longlong)uVar13 < 0) {
          FUN_140075720();
          pcVar18 = (code *)swi(3);
          uVar14 = (*pcVar18)();
          return uVar14;
        }
        if (uVar13 < 0x10) {
          uVar16 = *puVar20;
          puVar21 = (undefined *)puVar20[1];
          uVar17 = 0xf;
        }
        else {
          uVar16 = uVar13 | 0xf;
          uVar17 = 0x16;
          if (0x16 < uVar16) {
            uVar17 = uVar16;
          }
          if (uVar16 < 0xfff) {
            uVar16 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar17 + 1);
            if (uVar16 == 0) {
              FUN_1409bc760(uVar17 + 1);
              uVar16 = 0;
            }
          }
          else {
            lVar12 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar17 + 0x28)
            ;
            if (lVar12 == 0) {
              FUN_1409bc760(uVar17 + 0x28);
            }
            uVar16 = lVar12 + 0x27U & 0xffffffffffffffe0;
            *(longlong *)(uVar16 - 8) = lVar12;
          }
          memcpy(uVar16,puVar20,uVar13 + 1);
          puVar21 = (undefined *)0x0;
        }
      }
      else {
        uVar16 = CONCAT44(uStack_104,uStack_108);
        uStack_f8 = 0;
        uStack_f0 = 0xf;
        uStack_108 = uStack_108 & 0xffffff00;
        puVar21 = puStack_100;
      }
      uVar4 = *(ulonglong *)(param_1 + 0x3c8);
      if (0xf < uVar4) {
        lVar12 = *(longlong *)(param_1 + 0x3b0);
        uVar10 = uVar4 + 1;
        lVar15 = lVar12;
        if (0xfff < uVar10) {
          lVar15 = *(longlong *)(lVar12 + -8);
          if (0x1f < (ulonglong)((lVar12 + -8) - lVar15)) goto LAB_141cb2e3f;
          uVar10 = uVar4 + 0x28;
        }
        thunk_FUN_140392840(lVar15,uVar10);
      }
      *(ulonglong *)(param_1 + 0x3b0) = uVar16;
      *(undefined **)(param_1 + 0x3b8) = puVar21;
      *(ulonglong *)(param_1 + 0x3c0) = uVar13;
      *(ulonglong *)(param_1 + 0x3c8) = uVar17;
      *(undefined4 *)(param_1 + 0xd18) = 4;
      _Mtx_unlock(param_1 + 0x360);
      FUN_141cb58e0(param_1);
      puVar9 = (undefined8 *)(param_1 + 0x580);
      func_0x00014e943620(puVar9);
      if (*(longlong *)(param_1 + 0x80) == 0) {
        lStack_70 = 0;
      }
      else {
        LOCK();
        piVar2 = (int *)(*(longlong *)(param_1 + 0x80) + 8);
        *piVar2 = *piVar2 + 1;
        UNLOCK();
        lStack_70 = *(longlong *)(param_1 + 0x80);
      }
      lStack_78 = *(longlong *)(param_1 + 0x78);
      if (lStack_78 == 0) goto LAB_141cb2d86;
      if (*(longlong *)(param_1 + 0x90) == 0) {
        lStack_60 = 0;
      }
      else {
        LOCK();
        piVar2 = (int *)(*(longlong *)(param_1 + 0x90) + 8);
        *piVar2 = *piVar2 + 1;
        UNLOCK();
        lStack_60 = *(longlong *)(param_1 + 0x90);
      }
      lStack_68 = *(longlong *)(param_1 + 0x88);
      if (lStack_68 == 0) goto LAB_141cb2d86;
      if (uStack_c0 == 0) {
        uVar17 = 0;
      }
      else {
        LOCK();
        *(int *)(uStack_c0 + 0xc) = *(int *)(uStack_c0 + 0xc) + 1;
        UNLOCK();
        uVar17 = uStack_c8;
      }
      uStack_58 = uStack_c0;
      lStack_50 = lStack_b0;
      if (lStack_b0 == 0) {
        uVar13 = 0;
      }
      else {
        LOCK();
        *(int *)(lStack_b0 + 0xc) = *(int *)(lStack_b0 + 0xc) + 1;
        UNLOCK();
        uVar13 = uStack_b8;
      }
      puStack_170 = puVar9;
      puVar9 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x1a8)
      ;
      if (puVar9 == (undefined8 *)0x0) goto LAB_141cb2d8c;
      do {
        puVar9[1] = 0x100000001;
        *puVar9 = &UNK_14efd15e0;
        if (lStack_70 == 0) {
          lStack_90 = 0;
        }
        else {
          LOCK();
          *(int *)(lStack_70 + 8) = *(int *)(lStack_70 + 8) + 1;
          UNLOCK();
          lStack_90 = lStack_70;
        }
        lStack_98 = lStack_78;
        if (lStack_78 != 0) {
          if (lStack_60 == 0) {
            lStack_80 = 0;
          }
          else {
            LOCK();
            *(int *)(lStack_60 + 8) = *(int *)(lStack_60 + 8) + 1;
            UNLOCK();
            lStack_80 = lStack_60;
          }
          lStack_88 = lStack_68;
          if (lStack_68 != 0) {
            if (uStack_58 == 0) {
              uVar17 = 0;
              if (lStack_50 == 0) goto LAB_141cb287c;
LAB_141cb286d:
              LOCK();
              *(int *)(lStack_50 + 0xc) = *(int *)(lStack_50 + 0xc) + 1;
              UNLOCK();
            }
            else {
              LOCK();
              *(int *)(uStack_58 + 0xc) = *(int *)(uStack_58 + 0xc) + 1;
              UNLOCK();
              if (lStack_50 != 0) goto LAB_141cb286d;
LAB_141cb287c:
              uVar13 = 0;
            }
            puVar9[2] = &UNK_14f10f878;
            uStack_d8 = 0;
            uStack_d0 = 0;
            pcStack_e8 = (char *)0x0;
            uStack_e0 = 0;
            puStack_a0 = puVar9;
            pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20)
            ;
            if (pcVar11 == (char *)0x0) {
              FUN_1409bc760(0x20);
            }
            uVar6 = s_PlayFabSignInHandler_XBL_14f7caf34._12_4_;
            uVar5 = s_PlayFabSignInHandler_XBL_14f7caf34._8_4_;
            uVar3 = s_PlayFabSignInHandler_XBL_14f7caf34._4_4_;
            uStack_d8 = 0x18;
            uStack_d0 = 0x1f;
            *(undefined4 *)pcVar11 = s_PlayFabSignInHandler_XBL_14f7caf34._0_4_;
            *(undefined4 *)(pcVar11 + 4) = uVar3;
            *(undefined4 *)(pcVar11 + 8) = uVar5;
            *(undefined4 *)(pcVar11 + 0xc) = uVar6;
            pcVar11[0x10] = 'd';
            pcVar11[0x11] = 'l';
            pcVar11[0x12] = 'e';
            pcVar11[0x13] = 'r';
            pcVar11[0x14] = '_';
            pcVar11[0x15] = 'X';
            pcVar11[0x16] = 'B';
            pcVar11[0x17] = 'L';
            pcVar11[0x18] = '\0';
            pcStack_e8 = pcVar11;
            if (_DAT_1528d3d68 == 0) {
              lVar12 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
              if (lVar12 == 0) {
                FUN_1409bc760(0x70);
              }
              pcStack_188 = "Main Thread";
              uStack_180 = 0xb;
              lStack_120 = lVar12;
              FUN_1407708a0(lVar12,&pcStack_188,0x3c);
              lVar12 = _DAT_1528d3d68;
              _DAT_1528d3d68 = lStack_120;
              if (lVar12 != 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12,1);
              }
            }
            if (_DAT_1528d3d70 == (char *)0x0) {
              _DAT_00000000 = 0xdeadc0de;
            }
            if (*_DAT_1528d3d70 == '\0') {
              _DAT_00000000 = 0xdeadc0de;
            }
            FUN_140772400(puVar9 + 3,_DAT_1528d3d80,_DAT_1528d3d68,&pcStack_e8);
            uVar16 = uStack_58;
            puStack_a0[0x2d] = 0;
            puStack_a0[0x2e] = 0;
            if (lStack_50 != 0) {
              puStack_a0[0x2d] = uVar13;
              puStack_a0[0x2e] = lStack_50;
              LOCK();
              *(int *)(lStack_50 + 0xc) = *(int *)(lStack_50 + 0xc) + 1;
              UNLOCK();
            }
            puStack_a0[0x2f] = 0;
            puStack_a0[0x30] = 0;
            if (uStack_58 != 0) {
              puStack_a0[0x2f] = uVar17;
              puStack_a0[0x30] = uStack_58;
              LOCK();
              *(int *)(uStack_58 + 0xc) = *(int *)(uStack_58 + 0xc) + 1;
              UNLOCK();
            }
            puStack_a0[0x31] = 0;
            puStack_a0[0x32] = 0;
            if (lStack_80 == 0) {
              lVar12 = 0;
            }
            else {
              LOCK();
              *(int *)(lStack_80 + 8) = *(int *)(lStack_80 + 8) + 1;
              UNLOCK();
              lVar12 = lStack_80;
            }
            puStack_a0[0x31] = lStack_88;
            puStack_a0[0x32] = lVar12;
            uVar13 = uStack_58;
            if (lStack_88 != 0) {
              puStack_a0[0x33] = 0;
              puStack_a0[0x34] = 0;
              if (lStack_90 == 0) {
                lVar12 = 0;
              }
              else {
                LOCK();
                *(int *)(lStack_90 + 8) = *(int *)(lStack_90 + 8) + 1;
                UNLOCK();
                lVar12 = lStack_90;
              }
              puStack_a0[0x33] = lStack_98;
              puStack_a0[0x34] = lVar12;
              if (lStack_98 != 0) goto code_r0x000141cb2aa8;
            }
          }
        }
LAB_141cb2d86:
        FUN_140078ed0();
LAB_141cb2d8c:
        FUN_1409bc760(0x1a8);
      } while( true );
    }
  }
  *(undefined4 *)(param_1 + 0x3ac) = 0x7ffffffe;
  __Throw_Cpp_error_std__YAXH_Z(6);
LAB_141cb2e1f:
  __Throw_Cpp_error_std__YAXH_Z(5);
  goto LAB_141cb2e2a;
code_r0x000141cb2aa8:
  *(undefined1 *)(puStack_a0 + 0xe) = 0;
  if (lStack_50 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_50 + 0xc);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  if (uVar16 != 0) {
    LOCK();
    piVar2 = (int *)(uVar16 + 0xc);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar16);
    }
  }
  lVar12 = lStack_80;
  if (lStack_80 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_80 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_80);
      LOCK();
      piVar2 = (int *)(lVar12 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
      }
    }
  }
  lVar12 = lStack_90;
  if (lStack_90 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_90 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_90);
      LOCK();
      piVar2 = (int *)(lVar12 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
      }
    }
  }
  if (lStack_50 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_50 + 0xc);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  if (uVar16 != 0) {
    LOCK();
    piVar2 = (int *)(uVar16 + 0xc);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar16);
    }
  }
  lVar12 = lStack_60;
  if (lStack_60 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_60 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_60);
      LOCK();
      piVar2 = (int *)(lVar12 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
      }
    }
  }
  lVar12 = lStack_70;
  if (lStack_70 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_70 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_70);
      LOCK();
      piVar2 = (int *)(lVar12 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
      }
    }
  }
  *(undefined8 **)(param_1 + 0x588) = puVar9 + 2;
  lVar12 = *(longlong *)(param_1 + 0x590);
  *(undefined8 **)(param_1 + 0x590) = puStack_a0;
  if (lVar12 != 0) {
    LOCK();
    piVar2 = (int *)(lVar12 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
      LOCK();
      piVar2 = (int *)(lVar12 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
      }
    }
  }
  func_0x00014e943644(param_1 + 0x580);
  iVar8 = _Mtx_lock(param_1 + 0x360);
  if (iVar8 != 0) goto LAB_141cb2e1f;
  if (*(int *)(param_1 + 0x3ac) != 0x7fffffff) {
    lVar12 = param_1 + 0x3b0;
    if (*(longlong *)(param_1 + 0x40) != 0) {
      lVar12 = param_1 + 0x30;
    }
    _Mtx_unlock(param_1 + 0x360);
    FUN_141cb76f0(param_1,param_2,param_1 + 0x588,lVar12,param_3);
    if (0xf < uStack_f0) {
      lVar15 = CONCAT44(uStack_104,uStack_108);
      uVar13 = uStack_f0 + 1;
      lVar12 = lVar15;
      if (0xfff < uVar13) {
        lVar12 = *(longlong *)(lVar15 + -8);
        if (0x1f < (ulonglong)((lVar15 + -8) - lVar12)) goto LAB_141cb2e3f;
        uVar13 = uStack_f0 + 0x28;
      }
      thunk_FUN_140392840(lVar12,uVar13);
    }
    lVar12 = lStack_b0;
    if (lStack_b0 != 0) {
      LOCK();
      piVar2 = (int *)(lStack_b0 + 8);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_b0);
        LOCK();
        piVar2 = (int *)(lVar12 + 0xc);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
        }
      }
    }
    uVar13 = uStack_c0;
    if (uStack_c0 != 0) {
      LOCK();
      piVar2 = (int *)(uStack_c0 + 8);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_c0);
        LOCK();
        piVar2 = (int *)(uVar13 + 0xc);
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (*piVar2 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar13);
        }
      }
    }
    goto LAB_141cb233d;
  }
LAB_141cb2e2a:
  *(undefined4 *)(param_1 + 0x3ac) = 0x7ffffffe;
  __Throw_Cpp_error_std__YAXH_Z(6);
LAB_141cb2e3f:
                    /* WARNING: Subroutine does not return */
  _invoke_watson(0,0,0,0,0);
}



// =========================================================
// request: 141cb4140
// function: FUN_141cb4140 @ 141cb4140 (body 141cb4140..141cb46f3)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 FUN_141cb4140(longlong param_1,undefined8 param_2,undefined8 param_3,undefined8 *param_4)

{
  int *piVar1;
  code *pcVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  int iVar6;
  undefined8 *puVar7;
  char *pcVar8;
  longlong lVar9;
  longlong lVar10;
  undefined8 *puVar11;
  undefined8 uVar12;
  longlong lVar13;
  char *pcStack_e8;
  undefined8 uStack_e0;
  char *pcStack_d8;
  undefined8 uStack_d0;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined8 *puStack_b0;
  longlong lStack_a8;
  longlong lStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  longlong lStack_88;
  longlong lStack_80;
  longlong lStack_78;
  longlong lStack_70;
  longlong lStack_68;
  longlong lStack_60;
  undefined8 *puStack_50;
  undefined8 uStack_48;
  
  uStack_48 = 0xfffffffffffffffe;
  lStack_a8 = param_1 + 0x580;
  func_0x00014e943620();
  puVar7 = (undefined8 *)*param_4;
  puStack_b0 = param_4;
  if (puVar7 == (undefined8 *)0x0) {
    if (*(longlong *)(param_1 + 0xb8) == 0) {
      lStack_70 = 0;
    }
    else {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0xb8) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
      lStack_70 = *(longlong *)(param_1 + 0xb8);
    }
    lStack_78 = *(longlong *)(param_1 + 0xb0);
    if (*(longlong *)(param_1 + 0x90) == 0) {
      lStack_60 = 0;
    }
    else {
      LOCK();
      piVar1 = (int *)(*(longlong *)(param_1 + 0x90) + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
      lStack_60 = *(longlong *)(param_1 + 0x90);
    }
    lStack_68 = *(longlong *)(param_1 + 0x88);
    puVar7 = (undefined8 *)0x0;
    if (lStack_68 == 0) goto LAB_141cb467d;
    puVar7 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x188);
    if (puVar7 == (undefined8 *)0x0) goto LAB_141cb4683;
    do {
      lVar10 = lStack_68;
      puVar7[1] = 0x100000001;
      *puVar7 = &UNK_14effa050;
      if (lStack_70 == 0) {
        lStack_80 = 0;
      }
      else {
        LOCK();
        *(int *)(lStack_70 + 8) = *(int *)(lStack_70 + 8) + 1;
        UNLOCK();
        lStack_80 = lStack_70;
      }
      lStack_88 = lStack_78;
      if (lStack_78 != 0) {
        if (lStack_60 == 0) {
          lVar13 = 0;
        }
        else {
          LOCK();
          *(int *)(lStack_60 + 8) = *(int *)(lStack_60 + 8) + 1;
          UNLOCK();
          lVar13 = lStack_60;
        }
        uStack_98 = lStack_68;
        uStack_90 = lVar13;
        if (lStack_68 != 0) {
          puVar7[2] = &UNK_14f10f868;
          uStack_c8 = 0;
          uStack_c0 = 0;
          pcStack_d8 = (char *)0x0;
          uStack_d0 = 0;
          puStack_50 = puVar7;
          pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
          if (pcVar8 == (char *)0x0) {
            FUN_1409bc760(0x20);
          }
          uVar12 = s_PlayFabSignInHandler_Device_14f5e94dc._19_8_;
          uStack_c8 = 0x1b;
          uStack_c0 = 0x1f;
          *(ulonglong *)(pcVar8 + 0xb) =
               CONCAT35(s_PlayFabSignInHandler_Device_14f5e94dc._16_3_,
                        CONCAT41(s_PlayFabSignInHandler_Device_14f5e94dc._12_4_,
                                 s_PlayFabSignInHandler_Device_14f5e94dc[0xb]));
          *(undefined8 *)(pcVar8 + 0x13) = uVar12;
          uVar5 = s_PlayFabSignInHandler_Device_14f5e94dc._12_4_;
          uVar4 = s_PlayFabSignInHandler_Device_14f5e94dc._8_4_;
          uVar3 = s_PlayFabSignInHandler_Device_14f5e94dc._4_4_;
          *(undefined4 *)pcVar8 = s_PlayFabSignInHandler_Device_14f5e94dc._0_4_;
          *(undefined4 *)(pcVar8 + 4) = uVar3;
          *(undefined4 *)(pcVar8 + 8) = uVar4;
          *(undefined4 *)(pcVar8 + 0xc) = uVar5;
          pcVar8[0x1b] = '\0';
          pcStack_d8 = pcVar8;
          if (_DAT_1528d3d68 == 0) {
            lVar9 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
            if (lVar9 == 0) {
              FUN_1409bc760(0x70);
            }
            pcStack_e8 = "Main Thread";
            uStack_e0 = 0xb;
            lStack_a0 = lVar9;
            FUN_1407708a0(lVar9,&pcStack_e8,0x3c);
            lVar9 = _DAT_1528d3d68;
            _DAT_1528d3d68 = lStack_a0;
            if (lVar9 != 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9,1);
            }
          }
          if (_DAT_1528d3d70 == (char *)0x0) {
            _DAT_00000000 = 0xdeadc0de;
          }
          if (*_DAT_1528d3d70 == '\0') {
            _DAT_00000000 = 0xdeadc0de;
          }
          FUN_140772400(puVar7 + 3,_DAT_1528d3d80,_DAT_1528d3d68,&pcStack_d8);
          lVar9 = uStack_90;
          puStack_50[0x2d] = 0;
          puStack_50[0x2e] = 0;
          if (lVar13 == 0) {
            puStack_50[0x2d] = lVar10;
            puStack_50[0x2e] = 0;
          }
          else {
            LOCK();
            *(int *)(lVar13 + 8) = *(int *)(lVar13 + 8) + 1;
            UNLOCK();
            *(undefined4 *)(puVar7 + 0x2d) = (undefined4)uStack_98;
            *(undefined4 *)((longlong)puVar7 + 0x16c) = uStack_98._4_4_;
            *(undefined4 *)(puVar7 + 0x2e) = (undefined4)uStack_90;
            *(undefined4 *)((longlong)puVar7 + 0x174) = uStack_90._4_4_;
            if (uStack_98 == 0) goto LAB_141cb467d;
          }
          puStack_50[0x2f] = 0;
          puStack_50[0x30] = 0;
          if (lStack_80 == 0) {
            lVar10 = 0;
          }
          else {
            LOCK();
            *(int *)(lStack_80 + 8) = *(int *)(lStack_80 + 8) + 1;
            UNLOCK();
            lVar10 = lStack_80;
          }
          puStack_50[0x2f] = lStack_88;
          puStack_50[0x30] = lVar10;
          if (lStack_88 != 0) goto code_r0x000141cb4466;
        }
      }
LAB_141cb467d:
      FUN_140078ed0();
LAB_141cb4683:
      FUN_1409bc760(0x188);
    } while( true );
  }
  if (param_4[1] == 0) {
    puVar11 = (undefined8 *)0x0;
  }
  else {
    LOCK();
    piVar1 = (int *)(param_4[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
    puVar7 = (undefined8 *)*param_4;
    puVar11 = (undefined8 *)param_4[1];
  }
LAB_141cb454a:
  *(undefined8 **)(param_1 + 0x588) = puVar7;
  lVar10 = *(longlong *)(param_1 + 0x590);
  *(undefined8 **)(param_1 + 0x590) = puVar11;
  if (lVar10 != 0) {
    LOCK();
    piVar1 = (int *)(lVar10 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  lVar10 = param_1 + 0x360;
  iVar6 = _Mtx_lock(lVar10);
  if (iVar6 == 0) {
    if (*(int *)(param_1 + 0x3ac) == 0x7fffffff) goto LAB_141cb46be;
    *(undefined4 *)(param_1 + 0xd18) = 1;
    _Mtx_unlock(lVar10);
    iVar6 = _Mtx_lock(lVar10);
    if (iVar6 == 0) {
      if (*(int *)(param_1 + 0x3ac) != 0x7fffffff) {
        lVar13 = param_1 + 0x3b0;
        if (*(longlong *)(param_1 + 0x40) != 0) {
          lVar13 = param_1 + 0x30;
        }
        _Mtx_unlock(lVar10);
        FUN_141cb76f0(param_1,param_2,param_1 + 0x588,lVar13,param_3);
        func_0x00014e943644(lStack_a8);
        lVar10 = puStack_b0[1];
        if (lVar10 != 0) {
          LOCK();
          piVar1 = (int *)(lVar10 + 8);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
            LOCK();
            piVar1 = (int *)(lVar10 + 0xc);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
            }
          }
        }
        return param_2;
      }
      goto LAB_141cb46de;
    }
  }
  else {
    __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141cb46be:
    *(undefined4 *)(param_1 + 0x3ac) = 0x7ffffffe;
    __Throw_Cpp_error_std__YAXH_Z(6);
  }
  __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141cb46de:
  *(undefined4 *)(param_1 + 0x3ac) = 0x7ffffffe;
  __Throw_Cpp_error_std__YAXH_Z(6);
  pcVar2 = (code *)swi(3);
  uVar12 = (*pcVar2)();
  return uVar12;
code_r0x000141cb4466:
  *(undefined1 *)(puStack_50 + 0xe) = 0;
  if (uStack_90 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_90 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_90);
      LOCK();
      piVar1 = (int *)(lVar9 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar9);
      }
    }
  }
  lVar10 = lStack_80;
  if (lStack_80 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_80 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_80);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  lVar10 = lStack_60;
  if (lStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_60 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_60);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  lVar10 = lStack_70;
  puVar7 = puVar7 + 2;
  if (lStack_70 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_70 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_70);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  puVar11 = puStack_50;
  goto LAB_141cb454a;
}



// =========================================================
// request: 141cbd890
// function: FUN_141cbd890 @ 141cbd890 (body 141cbd890..141cbee8c)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_141cbd890(ulonglong *param_1,undefined8 *param_2,ulonglong *param_3,char param_4)

{
  int *piVar1;
  int iVar2;
  code *pcVar3;
  longlong lVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  char cVar10;
  int iVar11;
  longlong lVar12;
  ulonglong *puVar13;
  ulonglong *puVar14;
  ulonglong uVar15;
  ulonglong *puVar16;
  ulonglong uVar17;
  undefined8 *puVar18;
  ulonglong uVar19;
  ulonglong uVar20;
  undefined8 unaff_RBX;
  ulonglong *puVar21;
  ulonglong *unaff_R13;
  bool bVar22;
  ulonglong in_stack_fffffffffffffbe8;
  undefined8 uStack_3e8;
  undefined8 uStack_3e0;
  undefined8 uStack_3d8;
  undefined8 uStack_3d0;
  undefined8 uStack_3c8;
  undefined8 uStack_3c0;
  undefined8 uStack_3b8;
  undefined8 uStack_3b0;
  undefined *puStack_3a0;
  longlong lStack_398;
  char *pcStack_390;
  longlong lStack_388;
  undefined8 uStack_380;
  undefined8 uStack_378;
  undefined8 uStack_370;
  undefined8 uStack_368;
  undefined8 uStack_360;
  undefined8 uStack_358;
  undefined8 uStack_350;
  undefined8 uStack_348;
  undefined8 uStack_340;
  undefined8 uStack_338;
  undefined8 uStack_330;
  undefined8 uStack_328;
  undefined8 uStack_320;
  undefined8 uStack_318;
  undefined8 uStack_310;
  undefined8 uStack_308;
  undefined8 uStack_300;
  undefined8 uStack_2f8;
  undefined8 uStack_2f0;
  undefined8 uStack_2e8;
  undefined8 uStack_2e0;
  undefined8 uStack_2d8;
  undefined8 uStack_2d0;
  undefined8 uStack_2c8;
  undefined8 uStack_2c0;
  undefined8 uStack_2b8;
  undefined8 uStack_2b0;
  undefined4 uStack_2a8;
  undefined1 uStack_270;
  undefined8 uStack_268;
  longlong lStack_260;
  ulonglong *puStack_258;
  ulonglong *puStack_250;
  ulonglong *puStack_248;
  ulonglong *puStack_240;
  ulonglong *puStack_238;
  int iStack_230;
  undefined4 uStack_22c;
  undefined4 uStack_228;
  undefined4 uStack_224;
  undefined8 uStack_220;
  ulonglong uStack_218;
  char cStack_210;
  ulonglong *puStack_208;
  ulonglong *puStack_200;
  ulonglong *puStack_1f8;
  ulonglong *puStack_1e8;
  undefined8 uStack_1e0;
  undefined8 uStack_1d8;
  ulonglong uStack_1d0;
  undefined8 uStack_1c8;
  char cStack_1c0;
  undefined8 *puStack_1b0;
  ulonglong *puStack_1a8;
  ulonglong *puStack_1a0;
  undefined4 uStack_198;
  undefined4 uStack_194;
  ulonglong uStack_190;
  ulonglong uStack_188;
  undefined4 uStack_180;
  undefined4 uStack_17c;
  char cStack_178;
  undefined8 uStack_168;
  undefined8 uStack_160;
  ulonglong uStack_158;
  ulonglong uStack_150;
  undefined4 uStack_148;
  undefined4 uStack_144;
  undefined4 uStack_140;
  undefined4 uStack_13c;
  char cStack_138;
  undefined8 *puStack_130;
  ulonglong *puStack_128;
  ulonglong uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  undefined8 uStack_108;
  undefined8 uStack_100;
  undefined1 uStack_f8;
  undefined8 uStack_f0;
  ulonglong *puStack_e8;
  ulonglong *puStack_e0;
  undefined8 uStack_d8;
  ulonglong uStack_d0;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined1 uStack_b8;
  undefined8 uStack_b0;
  ulonglong *puStack_a0;
  ulonglong *puStack_98;
  ulonglong *puStack_90;
  ulonglong *puStack_80;
  ulonglong *puStack_78;
  ulonglong *puStack_70;
  undefined1 uStack_61;
  undefined8 uStack_60;
  
  uStack_60 = 0xfffffffffffffffe;
  puStack_80 = param_3;
  cVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  if (cVar10 == '\0') {
    puStack_3a0 = (undefined *)((ulonglong)puStack_3a0 & 0xffffffffffff0000);
    lStack_398 = 0;
    pcStack_390 = (char *)0x0;
    lStack_388 = 0;
    uStack_380 = 0xf;
    uStack_378 = 0;
    uStack_370 = 0;
    uStack_368 = 0;
    uStack_360 = 0xf;
    uStack_358 = 0;
    uStack_350 = 0;
    uStack_348 = 0;
    uStack_340 = 0xf;
    uStack_338 = 0;
    uStack_330 = 0;
    uStack_328 = 0;
    uStack_320 = 0;
    uStack_318 = 0;
    uStack_310 = 0xf;
    uStack_308 = 0;
    uStack_300 = 0;
    uStack_2f8 = 0;
    uStack_2f0 = 0xf;
    uStack_2e8 = 0;
    uStack_2e0 = 0;
    uStack_2d8 = 0;
    uStack_2d0 = 0xf;
    uStack_2c8 = 0;
    uStack_2c0 = 0;
    uStack_2b8 = 0;
    uStack_2b0 = 0xf;
    uStack_2a8 = 0x3f9;
    uStack_270 = 0;
    FUN_141cf49a0(&uStack_168,&puStack_3a0);
    *(undefined4 *)param_2 = (undefined4)uStack_168;
    *(undefined4 *)((longlong)param_2 + 4) = uStack_168._4_4_;
    *(undefined4 *)(param_2 + 1) = (undefined4)uStack_160;
    *(undefined4 *)((longlong)param_2 + 0xc) = uStack_160._4_4_;
    FUN_141cbbec0(&puStack_3a0);
  }
  else {
    if (param_4 == '\0') {
      func_0x00014e943628(&DAT_1528c1488);
      LOCK();
      _DAT_1528c14e8 = _DAT_1528c14e8 + 1;
      UNLOCK();
      func_0x00014e94364c(&DAT_1528c1488);
      if ((_DAT_1528c14f0 == (char *)0x0) || (*_DAT_1528c14f0 != '\x01')) {
        puStack_3a0 = (undefined *)0x0;
        lStack_398 = (ulonglong)lStack_398._1_7_ << 8;
        FUN_1403b1f00(&DAT_1528c1488);
      }
      else {
        if (_DAT_1528c14f8 == 0) {
          lVar12 = 0;
        }
        else {
          LOCK();
          *(int *)(_DAT_1528c14f8 + 8) = *(int *)(_DAT_1528c14f8 + 8) + 1;
          UNLOCK();
          lVar12 = _DAT_1528c14f8;
        }
        uVar9 = _DAT_1528c1500;
        puStack_3a0 = &DAT_1528c1488;
        lStack_398 = CONCAT71(lStack_398._1_7_,1);
        uStack_380 = _DAT_1528c1500;
        if ((_DAT_1528c14f0 != (char *)0x0) && (*_DAT_1528c14f0 == '\x01')) {
          uStack_168 = (ulonglong *)0x0;
          uStack_160 = (ulonglong *)0x0;
          uStack_158 = 0;
          uStack_150 = 0xf;
          uStack_3e8 = 0;
          uStack_3e0 = 0;
          uStack_3d8 = 0;
          uStack_3d0 = 0xf;
          uStack_3c8 = 0;
          uStack_3c0 = 0;
          uStack_3b8 = 0;
          uStack_3b0 = 0xf;
          uStack_d8 = 0;
          uStack_d0 = 0;
          puStack_e8 = (ulonglong *)0x0;
          puStack_e0 = (ulonglong *)0x0;
          uStack_61 = 1;
          pcStack_390 = _DAT_1528c14f0;
          lStack_388 = lVar12;
          puVar16 = (ulonglong *)
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
          if (puVar16 == (ulonglong *)0x0) {
            uStack_61 = 1;
            FUN_1409bc760(0x40);
          }
          uVar8 = s_PlayFabSignInHandler_Device___De_14f598f9c._40_8_;
          uStack_d8 = 0x31;
          uStack_d0 = 0x3f;
          puVar16[4] = s_PlayFabSignInHandler_Device___De_14f598f9c._32_8_;
          puVar16[5] = uVar8;
          uVar8 = s_PlayFabSignInHandler_Device___De_14f598f9c._24_8_;
          puVar16[2] = s_PlayFabSignInHandler_Device___De_14f598f9c._16_8_;
          puVar16[3] = uVar8;
          uVar7 = s_PlayFabSignInHandler_Device___De_14f598f9c._12_4_;
          uVar6 = s_PlayFabSignInHandler_Device___De_14f598f9c._8_4_;
          uVar5 = s_PlayFabSignInHandler_Device___De_14f598f9c._4_4_;
          *(undefined4 *)puVar16 = s_PlayFabSignInHandler_Device___De_14f598f9c._0_4_;
          *(undefined4 *)((longlong)puVar16 + 4) = uVar5;
          *(undefined4 *)(puVar16 + 1) = uVar6;
          *(undefined4 *)((longlong)puVar16 + 0xc) = uVar7;
          *(undefined2 *)(puVar16 + 6) = 0x6e;
          puStack_e8 = puVar16;
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                    (uVar9,1,0,&puStack_e8,in_stack_fffffffffffffbe8 & 0xffffffffffffff00,1,
                     0xffffffff,0,&uStack_3e8,&uStack_168);
          if (0xf < uStack_d0) {
            uVar17 = uStack_d0 + 1;
            puVar16 = puStack_e8;
            if (0xfff < uVar17) {
              puVar16 = (ulonglong *)puStack_e8[-1];
              if (0x1f < (ulonglong)((longlong)puStack_e8 + (-8 - (longlong)puVar16)))
              goto LAB_141cbee3f;
              uVar17 = uStack_d0 + 0x28;
            }
            thunk_FUN_140392840(puVar16,uVar17);
          }
          if (0xf < uStack_150) {
            uVar17 = uStack_150 + 1;
            puVar16 = uStack_168;
            if (0xfff < uVar17) {
              puVar16 = (ulonglong *)uStack_168[-1];
              if (0x1f < (ulonglong)((longlong)uStack_168 + (-8 - (longlong)puVar16)))
              goto LAB_141cbee3f;
              uVar17 = uStack_150 + 0x28;
            }
            thunk_FUN_140392840(puVar16,uVar17);
          }
        }
        pcStack_390 = (char *)0x0;
        lStack_388 = 0;
        if (lVar12 != 0) {
          LOCK();
          piVar1 = (int *)(lVar12 + 8);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
            LOCK();
            piVar1 = (int *)(lVar12 + 0xc);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
            }
          }
          lVar12 = lStack_388;
          uStack_380 = 0;
          if (lStack_388 != 0) {
            LOCK();
            piVar1 = (int *)(lStack_388 + 8);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_388);
              LOCK();
              piVar1 = (int *)(lVar12 + 0xc);
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (*piVar1 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
              }
            }
          }
        }
      }
      if ((char)lStack_398 == '\x01') {
        FUN_1403b1f00(puStack_3a0);
      }
    }
    FUN_141cb3290(param_1[0x2d],&puStack_3a0,
                  CONCAT71((int7)((ulonglong)unaff_RBX >> 8),param_4) & 0xffffffff ^ 1);
    if ((char)uStack_358 == '\x01') {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                (param_1[0x2b],&puStack_78,&puStack_3a0,&uStack_380);
      uStack_120 = 0;
      uStack_118 = 0;
      uStack_110 = 0;
      uStack_108 = 0;
      uVar17 = puStack_80[2];
      puVar16 = puStack_80;
      if (0xf < puStack_80[3]) {
        puVar16 = (ulonglong *)*puStack_80;
      }
      if ((longlong)uVar17 < 0) {
        puStack_128 = param_1;
        FUN_140075720();
LAB_141cbee5f:
        FUN_140075720();
LAB_141cbee65:
        FUN_140075720();
LAB_141cbee6b:
        __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141cbee76:
        *(undefined4 *)((longlong)unaff_R13 + 0x184) = 0x7ffffffe;
        __Throw_Cpp_error_std__YAXH_Z(6);
        pcVar3 = (code *)swi(3);
        puVar18 = (undefined8 *)(*pcVar3)();
        return puVar18;
      }
      if (uVar17 < 0x10) {
        uStack_108 = 0xf;
        uStack_120 = *puVar16;
        uStack_118 = puVar16[1];
        puStack_128 = param_1;
        uStack_110 = uVar17;
      }
      else {
        uVar20 = uVar17 | 0xf;
        uVar15 = 0x16;
        if (0x16 < uVar20) {
          uVar15 = uVar20;
        }
        if (uVar20 < 0xfff) {
          puStack_1b0 = param_2;
          puStack_128 = param_1;
          uVar20 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 1);
          if (uVar20 == 0) {
            FUN_1409bc760(uVar15 + 1);
            uVar20 = 0;
          }
        }
        else {
          puStack_1b0 = param_2;
          puStack_128 = param_1;
          lVar12 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 0x28);
          if (lVar12 == 0) {
            FUN_1409bc760(uVar15 + 0x28);
          }
          uVar20 = lVar12 + 0x27U & 0xffffffffffffffe0;
          *(longlong *)(uVar20 - 8) = lVar12;
        }
        uStack_120 = uVar20;
        uStack_110 = uVar17;
        uStack_108 = uVar15;
        memcpy(uVar20,puVar16,uVar17 + 1);
        param_2 = puStack_1b0;
      }
      uStack_1e0 = puStack_70;
      puStack_1e8 = puStack_78;
      uStack_158 = uStack_120;
      uStack_100 = CONCAT71(uStack_100._1_7_,param_4);
      puStack_e8 = (ulonglong *)0x14f5301a7;
      puStack_e0 = (ulonglong *)0x2c;
      uStack_d8 = 0;
      uStack_d0 = 0;
      uStack_c8 = 0;
      uStack_c0 = 0xffffffff00000001;
      uStack_b8 = 0;
      uStack_b0 = 0;
      puStack_78 = (ulonglong *)0x0;
      puStack_70 = (ulonglong *)0x0;
      uStack_148 = (undefined4)uStack_110;
      uStack_144 = uStack_110._4_4_;
      uStack_140 = (undefined4)uStack_108;
      uStack_13c = uStack_108._4_4_;
      uStack_198 = (undefined4)uStack_118;
      uStack_194 = uStack_118._4_4_;
      uStack_110 = 0;
      uStack_108 = 0xf;
      uStack_120 = uStack_120 & 0xffffffffffffff00;
      uStack_180 = CONCAT31(uStack_180._1_3_,param_4);
      uStack_168 = (ulonglong *)&UNK_14f110770;
      uStack_150 = uStack_118;
      uStack_190 = 0;
      uStack_188 = 0xf;
      puStack_1a0 = (ulonglong *)(uStack_158 & 0xffffffffffffff00);
      puStack_98 = (ulonglong *)0x0;
      puStack_90 = (ulonglong *)0x0;
      puStack_1a8 = param_1;
      uStack_160 = param_1;
      cStack_138 = param_4;
      FUN_141ce8650(&puStack_238,param_1 + 1,&puStack_e8,&puStack_1e8,&uStack_168);
      puVar16 = puStack_238;
      if (CONCAT44(uStack_22c,iStack_230) == 0) {
        puVar21 = (ulonglong *)0x0;
      }
      else {
        LOCK();
        piVar1 = (int *)(CONCAT44(uStack_22c,iStack_230) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
        puVar21 = (ulonglong *)CONCAT44(uStack_22c,iStack_230);
      }
      puStack_208 = puStack_238;
      puStack_200 = puVar21;
      FUN_140773200(param_1 + 1,&puStack_208);
      puVar14 = puVar16 + 0x12;
      if (puVar16 == (ulonglong *)0x0) {
        puVar14 = (ulonglong *)0x0;
      }
      if (0xf < uStack_188) {
        uVar17 = uStack_188 + 1;
        puVar16 = puStack_1a0;
        if (0xfff < uVar17) {
          puVar16 = (ulonglong *)puStack_1a0[-1];
          if (0x1f < (ulonglong)((longlong)puStack_1a0 + (-8 - (longlong)puVar16)))
          goto LAB_141cbee3f;
          uVar17 = uStack_188 + 0x28;
        }
        thunk_FUN_140392840(puVar16,uVar17);
      }
      puVar16 = puStack_90;
      if (puStack_90 != (ulonglong *)0x0) {
        LOCK();
        puVar13 = puStack_90 + 1;
        *(int *)puVar13 = (int)*puVar13 + -1;
        UNLOCK();
        if ((int)*puVar13 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_90);
          LOCK();
          piVar1 = (int *)((longlong)puVar16 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
          }
        }
      }
      *param_2 = puVar14;
      param_2[1] = puVar21;
      puVar16 = puStack_70;
      if (0xf < uStack_108) {
        uVar17 = uStack_108 + 1;
        uVar15 = uStack_120;
        if (0xfff < uVar17) {
          uVar15 = *(ulonglong *)(uStack_120 - 8);
          if (0x1f < (uStack_120 - 8) - uVar15) goto LAB_141cbee3f;
          uVar17 = uStack_108 + 0x28;
        }
        thunk_FUN_140392840(uVar15,uVar17);
        puVar16 = puStack_70;
      }
    }
    else {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_1[0x2b],&puStack_258);
      uStack_1e0 = (ulonglong *)0x0;
      uStack_1d8 = 0;
      uStack_1d0 = 0;
      uStack_1c8 = 0;
      uVar17 = puStack_80[2];
      puVar16 = puStack_80;
      if (0xf < puStack_80[3]) {
        puVar16 = (ulonglong *)*puStack_80;
      }
      puStack_1e8 = param_1;
      if ((longlong)uVar17 < 0) goto LAB_141cbee5f;
      if (uVar17 < 0x10) {
        uStack_1c8 = 0xf;
        uStack_1e0 = (ulonglong *)*puVar16;
        uStack_1d8 = puVar16[1];
        uStack_1d0 = uVar17;
        puStack_1b0 = param_2;
      }
      else {
        uVar20 = uVar17 | 0xf;
        uVar15 = 0x16;
        if (0x16 < uVar20) {
          uVar15 = uVar20;
        }
        if (uVar20 < 0xfff) {
          puStack_1b0 = param_2;
          uVar20 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 1);
          if (uVar20 == 0) {
            FUN_1409bc760(uVar15 + 1);
            uVar20 = 0;
          }
        }
        else {
          puStack_1b0 = param_2;
          lVar12 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 0x28);
          if (lVar12 == 0) {
            FUN_1409bc760(uVar15 + 0x28);
          }
          uVar20 = lVar12 + 0x27U & 0xffffffffffffffe0;
          *(longlong *)(uVar20 - 8) = lVar12;
        }
        uStack_1e0 = (ulonglong *)uVar20;
        uStack_1d0 = uVar17;
        uStack_1c8 = uVar15;
        memcpy(uVar20,puVar16,uVar17 + 1);
      }
      uStack_188 = uStack_1d0;
      uVar17 = (ulonglong)uStack_1e0;
      puStack_240 = puStack_250;
      puStack_248 = puStack_258;
      puStack_128 = (ulonglong *)0x14f538323;
      uStack_120 = 0x1d;
      uStack_118 = 0;
      uStack_110 = 0;
      uStack_108 = 0;
      uStack_100 = 0xffffffff00000001;
      uStack_f8 = 0;
      uStack_f0 = 0;
      puStack_258 = (ulonglong *)0x0;
      puStack_250 = (ulonglong *)0x0;
      uStack_198 = (undefined4)uStack_1e0;
      uStack_194 = uStack_1e0._4_4_;
      uStack_180 = (undefined4)uStack_1c8;
      uStack_17c = uStack_1c8._4_4_;
      uStack_22c = uStack_1e0._4_4_;
      uStack_228 = (undefined4)uStack_1d8;
      uStack_224 = uStack_1d8._4_4_;
      uStack_1d0 = 0;
      uStack_1c8 = 0xf;
      uStack_1e0 = (ulonglong *)((ulonglong)uStack_1e0 & 0xffffffffffffff00);
      puStack_1a8 = (ulonglong *)&UNK_14f110840;
      uStack_190 = uStack_1d8;
      uStack_220 = 0;
      uStack_218 = 0xf;
      iStack_230._1_3_ = (uint3)(uVar17 >> 8);
      iStack_230 = (uint)iStack_230._1_3_ << 8;
      uStack_268 = 0;
      lStack_260 = 0;
      puStack_238 = param_1;
      cStack_210 = param_4;
      cStack_1c0 = param_4;
      puStack_1a0 = param_1;
      cStack_178 = param_4;
      puVar16 = (ulonglong *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x1d8)
      ;
      if (puVar16 == (ulonglong *)0x0) {
        FUN_1409bc760(0x1d8);
      }
      puVar21 = param_1 + 1;
      puVar16[1] = 0x100000001;
      *puVar16 = (ulonglong)&UNK_14f0a22f0;
      puStack_e8 = (ulonglong *)0x0;
      puStack_e0 = (ulonglong *)0x0;
      if (puStack_1a8 == (ulonglong *)0x0) {
        puStack_e8 = (ulonglong *)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&puStack_1a8,&puStack_e8);
        puStack_e8 = puStack_1a8;
      }
      puStack_1a8 = (ulonglong *)0x0;
      puVar14 = puVar16 + 2;
      puStack_a0 = puVar16;
      FUN_14076b600(puVar14,puVar21,&puStack_128,1);
      uStack_168 = (ulonglong *)0x0;
      uStack_160 = (ulonglong *)0x0;
      if (puStack_e8 == (ulonglong *)0x0) {
        uStack_168 = (ulonglong *)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&puStack_e8,&uStack_168);
        uStack_168 = puStack_e8;
      }
      puVar16 = puStack_a0;
      puStack_e8 = (ulonglong *)0x0;
      puStack_a0[0x15] = 0;
      puStack_a0[0x16] = 0;
      puStack_a0[0x14] = (ulonglong)&UNK_14efcd320;
      puStack_a0[0x17] = (ulonglong)&UNK_14f0e3cf0;
      puStack_a0[0x18] = 0;
      puStack_a0[0x19] = 0;
      if (uStack_168 == (ulonglong *)0x0) {
        puVar13 = (ulonglong *)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_168,puStack_a0 + 0x18);
        puVar13 = uStack_168;
      }
      uStack_168 = (ulonglong *)0x0;
      puVar16[0x18] = (ulonglong)puVar13;
      puVar16[0x20] = 1;
      puVar16[0x21] = 0;
      puVar16[0x22] = 0;
      puVar16[0x23] = 0;
      puVar16[0x24] = 0xf;
      *(undefined1 *)(puVar16 + 0x25) = 1;
      *(undefined1 *)(puVar16 + 0x28) = 0;
      puVar16[2] = (ulonglong)&UNK_14f110790;
      puVar16[0x14] = (ulonglong)&UNK_14f1107c0;
      puVar16[0x17] = (ulonglong)&UNK_14f1107e0;
      *(undefined4 *)(puVar16 + 0x29) = 0;
      puVar16[0x2a] = 0;
      puVar16[0x2b] = 0;
      puVar16[0x2c] = 0;
      puVar16[0x2d] = 0;
      puVar16[0x2e] = 0;
      puVar16[0x2f] = 0;
      puVar16[0x30] = 0;
      puVar16[0x31] = 0;
      puVar16[0x32] = 0;
      _Mtx_init_in_situ(puVar16 + 0x29,2);
      *(undefined4 *)(puVar16 + 0x33) = 1;
      puVar16[0x34] = 0;
      puVar16[0x35] = 0;
      *(undefined8 *)((longlong)puVar16 + 0x1a9) = 0;
      *(undefined8 *)((longlong)puVar16 + 0x1b1) = 0;
      puVar16[0x38] = 0;
      puVar16[0x39] = 0;
      puVar16[0x3a] = 0;
      if (puVar16[0x18] == 0) {
        _DAT_00000000 = 0xdeadc0de;
      }
      if (puStack_e8 != (ulonglong *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&puStack_e8);
      }
      puStack_70 = puVar16;
      puStack_78 = puVar14;
      if ((puVar16[0x16] == 0) || (*(int *)(puVar16[0x16] + 8) == 0)) {
        LOCK();
        *(int *)(puVar16 + 1) = (int)puVar16[1] + 1;
        UNLOCK();
        if (puVar16 == (ulonglong *)0x0) {
          puVar14 = (ulonglong *)0x0;
        }
        else {
          puVar14 = puVar16 + 0x14;
          LOCK();
          *(int *)((longlong)puVar16 + 0xc) = *(int *)((longlong)puVar16 + 0xc) + 1;
          UNLOCK();
        }
        puVar16[0x15] = (ulonglong)puVar14;
        uVar17 = puVar16[0x16];
        puVar16[0x16] = (ulonglong)puVar16;
        if (uVar17 != 0) {
          LOCK();
          piVar1 = (int *)(uVar17 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          }
        }
        if (puVar16 != (ulonglong *)0x0) {
          LOCK();
          puVar14 = puVar16 + 1;
          *(int *)puVar14 = (int)*puVar14 + -1;
          UNLOCK();
          if ((int)*puVar14 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
            LOCK();
            piVar1 = (int *)((longlong)puVar16 + 0xc);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
            }
          }
        }
      }
      if (puStack_70 == (ulonglong *)0x0) {
        puStack_e0 = (ulonglong *)0x0;
      }
      else {
        LOCK();
        *(int *)(puStack_70 + 1) = (int)puStack_70[1] + 1;
        UNLOCK();
        puStack_e0 = puStack_70;
      }
      puStack_e8 = puStack_78;
      puStack_a0 = puVar21;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar21,&puStack_e8);
      unaff_R13 = puStack_78;
      puVar16 = puStack_248;
      if (puStack_248 != (ulonglong *)0x0) {
        FUN_140a2aab0(puStack_78,0,0,0);
        puVar21 = puStack_240;
        puStack_248 = (ulonglong *)0x0;
        puStack_240 = (ulonglong *)0x0;
        puStack_98 = puVar16;
        puStack_90 = puVar21;
        iVar11 = _Mtx_lock(unaff_R13 + 0x27);
        if (iVar11 == 0) {
          if (*(int *)((longlong)unaff_R13 + 0x184) == 0x7fffffff) goto LAB_141cbee76;
          *(undefined1 *)(unaff_R13 + 0x35) = 0;
          if (puVar21 != (ulonglong *)0x0) {
            LOCK();
            *(int *)(puVar21 + 1) = (int)puVar21[1] + 1;
            UNLOCK();
          }
          unaff_R13[0x36] = (ulonglong)puVar16;
          uVar17 = unaff_R13[0x37];
          unaff_R13[0x37] = (ulonglong)puVar21;
          if (uVar17 != 0) {
            LOCK();
            piVar1 = (int *)(uVar17 + 8);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar17);
              LOCK();
              piVar1 = (int *)(uVar17 + 0xc);
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (*piVar1 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar17);
              }
            }
          }
          _Mtx_unlock(unaff_R13 + 0x27);
          uVar17 = unaff_R13[0x14];
          if (uVar17 == 0) {
LAB_141cbee39:
            FUN_1400a4710();
            goto LAB_141cbee3f;
          }
          iVar11 = *(int *)(uVar17 + 8);
          do {
            if (iVar11 == 0) goto LAB_141cbee39;
            LOCK();
            iVar2 = *(int *)(uVar17 + 8);
            bVar22 = iVar11 == iVar2;
            if (bVar22) {
              *(int *)(uVar17 + 8) = iVar11 + 1;
            }
            else {
              iVar11 = iVar2;
            }
            UNLOCK();
          } while (!bVar22);
          uVar17 = unaff_R13[0x14];
          puVar14 = (ulonglong *)(unaff_R13[0x13] - 0x90);
          if (unaff_R13[0x13] == 0) {
            puVar14 = (ulonglong *)0x0;
          }
          if (uVar17 == 0) {
            puVar14 = (ulonglong *)0x0;
          }
          else {
            LOCK();
            *(int *)(uVar17 + 0xc) = *(int *)(uVar17 + 0xc) + 1;
            UNLOCK();
            LOCK();
            piVar1 = (int *)(uVar17 + 8);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              piVar1 = (int *)(uVar17 + 0xc);
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar17);
              LOCK();
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (*piVar1 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar17);
              }
            }
          }
          uStack_168 = (ulonglong *)&UNK_14f110810;
          puStack_130 = &uStack_168;
          uStack_160 = puVar14;
          uStack_158 = uVar17;
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
          if (puVar21 != (ulonglong *)0x0) {
            LOCK();
            puVar16 = puVar21 + 1;
            *(int *)puVar16 = (int)*puVar16 + -1;
            UNLOCK();
            if ((int)*puVar16 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar21);
              LOCK();
              piVar1 = (int *)((longlong)puVar21 + 0xc);
              *piVar1 = *piVar1 + -1;
              UNLOCK();
              if (*piVar1 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar21);
              }
            }
          }
          goto LAB_141cbe56a;
        }
        goto LAB_141cbee6b;
      }
LAB_141cbe56a:
      puVar16 = puStack_240;
      if (puStack_240 != (ulonglong *)0x0) {
        LOCK();
        puVar21 = puStack_240 + 1;
        *(int *)puVar21 = (int)*puVar21 + -1;
        UNLOCK();
        if ((int)*puVar21 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_240);
          LOCK();
          piVar1 = (int *)((longlong)puVar16 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
          }
        }
      }
      if (puStack_1a8 != (ulonglong *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&puStack_1a8);
      }
      puVar21 = puStack_78;
      puVar16 = param_1 + 1;
      if (puStack_70 == (ulonglong *)0x0) {
        puVar14 = (ulonglong *)0x0;
      }
      else {
        LOCK();
        *(int *)(puStack_70 + 1) = (int)puStack_70[1] + 1;
        UNLOCK();
        puVar14 = puStack_70;
      }
      uStack_168 = puStack_78;
      uStack_160 = puVar14;
      FUN_140773200(puVar16,&uStack_168);
      puStack_78 = (ulonglong *)0x0;
      puStack_70 = (ulonglong *)0x0;
      puStack_98 = puVar21 + 0x12;
      if (puVar21 == (ulonglong *)0x0) {
        puStack_98 = (ulonglong *)0x0;
      }
      puStack_90 = puVar14;
      FUN_141ce5d80(&puStack_e8,&puStack_98);
      puStack_208 = puStack_e8;
      puStack_200 = puStack_e0;
      puStack_e8 = (ulonglong *)0x0;
      puStack_e0 = (ulonglong *)0x0;
      puStack_1f8 = puVar16;
      if (0xf < uStack_218) {
        lVar4 = CONCAT44(uStack_22c,iStack_230);
        uVar17 = uStack_218 + 1;
        lVar12 = lVar4;
        if (0xfff < uVar17) {
          lVar12 = *(longlong *)(lVar4 + -8);
          if (0x1f < (ulonglong)((lVar4 + -8) - lVar12)) goto LAB_141cbee3f;
          uVar17 = uStack_218 + 0x28;
        }
        thunk_FUN_140392840(lVar12,uVar17);
      }
      lVar12 = lStack_260;
      if (lStack_260 != 0) {
        LOCK();
        piVar1 = (int *)(lStack_260 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_260);
          LOCK();
          piVar1 = (int *)(lVar12 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar12);
          }
        }
      }
      unaff_R13 = puStack_80;
      if (0xf < uStack_1c8) {
        uVar17 = uStack_1c8 + 1;
        puVar16 = uStack_1e0;
        if (0xfff < uVar17) {
          puVar16 = (ulonglong *)uStack_1e0[-1];
          if (0x1f < (ulonglong)((longlong)uStack_1e0 + (-8 - (longlong)puVar16)))
          goto LAB_141cbee3f;
          uVar17 = uStack_1c8 + 0x28;
        }
        thunk_FUN_140392840(puVar16,uVar17);
      }
      uStack_120 = 0;
      uStack_118 = 0;
      uStack_110 = 0;
      uStack_108 = 0;
      uVar17 = unaff_R13[2];
      if (0xf < unaff_R13[3]) {
        unaff_R13 = (ulonglong *)*unaff_R13;
      }
      puStack_128 = param_1;
      if ((longlong)uVar17 < 0) goto LAB_141cbee65;
      if (uVar17 < 0x10) {
        uStack_108 = 0xf;
        uStack_120 = *unaff_R13;
        uStack_118 = unaff_R13[1];
        uStack_110 = uVar17;
      }
      else {
        uVar20 = uVar17 | 0xf;
        uVar15 = 0x16;
        if (0x16 < uVar20) {
          uVar15 = uVar20;
        }
        if (uVar20 < 0xfff) {
          uVar20 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 1);
          if (uVar20 == 0) {
            FUN_1409bc760(uVar15 + 1);
            uVar20 = 0;
          }
        }
        else {
          lVar12 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 0x28);
          if (lVar12 == 0) {
            FUN_1409bc760(uVar15 + 0x28);
          }
          uVar20 = lVar12 + 0x27U & 0xffffffffffffffe0;
          *(longlong *)(uVar20 - 8) = lVar12;
        }
        uStack_120 = uVar20;
        uStack_110 = uVar17;
        uStack_108 = uVar15;
        memcpy(uVar20,unaff_R13,uVar17 + 1);
      }
      puVar21 = puStack_a0;
      uStack_158 = uStack_120;
      uStack_1e0 = puStack_200;
      puStack_1e8 = puStack_208;
      uStack_100 = CONCAT71(uStack_100._1_7_,param_4);
      puStack_e8 = (ulonglong *)0x14f53010d;
      puStack_e0 = (ulonglong *)0x27;
      uStack_d8 = 0;
      uStack_d0 = 0;
      uStack_c8 = 0;
      uStack_c0 = 0xffffffff00000001;
      uStack_b8 = 0;
      uStack_b0 = 0;
      puStack_208 = (ulonglong *)0x0;
      puStack_200 = (ulonglong *)0x0;
      uStack_148 = (undefined4)uStack_110;
      uStack_144 = uStack_110._4_4_;
      uStack_140 = (undefined4)uStack_108;
      uStack_13c = uStack_108._4_4_;
      uStack_198 = (undefined4)uStack_118;
      uStack_194 = uStack_118._4_4_;
      uStack_110 = 0;
      uStack_108 = 0xf;
      uStack_120 = uStack_120 & 0xffffffffffffff00;
      uStack_180 = CONCAT31(uStack_180._1_3_,param_4);
      uStack_168 = (ulonglong *)&UNK_14f110858;
      uStack_150 = uStack_118;
      uStack_190 = 0;
      uStack_188 = 0xf;
      puStack_1a0 = (ulonglong *)(uStack_158 & 0xffffffffffffff00);
      puStack_78 = (ulonglong *)0x0;
      puStack_70 = (ulonglong *)0x0;
      puStack_1a8 = param_1;
      uStack_160 = param_1;
      cStack_138 = param_4;
      FUN_141ce8650(&puStack_238,puStack_a0,&puStack_e8,&puStack_1e8,&uStack_168);
      param_2 = puStack_1b0;
      puVar16 = puStack_238;
      if (CONCAT44(uStack_22c,iStack_230) == 0) {
        puVar14 = (ulonglong *)0x0;
      }
      else {
        LOCK();
        piVar1 = (int *)(CONCAT44(uStack_22c,iStack_230) + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
        puVar14 = (ulonglong *)CONCAT44(uStack_22c,iStack_230);
      }
      puStack_98 = puStack_238;
      puStack_90 = puVar14;
      FUN_140773200(puVar21,&puStack_98);
      puVar21 = puVar16 + 0x12;
      if (puVar16 == (ulonglong *)0x0) {
        puVar21 = (ulonglong *)0x0;
      }
      if (0xf < uStack_188) {
        uVar17 = uStack_188 + 1;
        puVar16 = puStack_1a0;
        if (0xfff < uVar17) {
          puVar16 = (ulonglong *)puStack_1a0[-1];
          if (0x1f < (ulonglong)((longlong)puStack_1a0 + (-8 - (longlong)puVar16)))
          goto LAB_141cbee3f;
          uVar17 = uStack_188 + 0x28;
        }
        thunk_FUN_140392840(puVar16,uVar17);
      }
      puVar16 = puStack_70;
      if (puStack_70 != (ulonglong *)0x0) {
        LOCK();
        puVar13 = puStack_70 + 1;
        *(int *)puVar13 = (int)*puVar13 + -1;
        UNLOCK();
        if ((int)*puVar13 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_70);
          LOCK();
          piVar1 = (int *)((longlong)puVar16 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
          }
        }
      }
      *param_2 = puVar21;
      param_2[1] = puVar14;
      if (0xf < uStack_108) {
        uVar17 = uStack_108 + 1;
        uVar15 = uStack_120;
        if (0xfff < uVar17) {
          uVar15 = *(ulonglong *)(uStack_120 - 8);
          if (0x1f < (uStack_120 - 8) - uVar15) goto LAB_141cbee3f;
          uVar17 = uStack_108 + 0x28;
        }
        thunk_FUN_140392840(uVar15,uVar17);
      }
      puVar21 = puStack_200;
      puVar16 = puStack_250;
      if (puStack_200 != (ulonglong *)0x0) {
        LOCK();
        puVar14 = puStack_200 + 1;
        *(int *)puVar14 = (int)*puVar14 + -1;
        UNLOCK();
        if ((int)*puVar14 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_200);
          LOCK();
          piVar1 = (int *)((longlong)puVar21 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          puVar16 = puStack_250;
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar21);
            puVar16 = puStack_250;
          }
        }
      }
    }
    if (puVar16 != (ulonglong *)0x0) {
      LOCK();
      puVar21 = puVar16 + 1;
      *(int *)puVar21 = (int)*puVar21 + -1;
      UNLOCK();
      if ((int)*puVar21 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
        LOCK();
        piVar1 = (int *)((longlong)puVar16 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar16);
        }
      }
    }
    FUN_141bdb050(&puStack_3a0);
  }
  uVar17 = puStack_80[3];
  if (0xf < uVar17) {
    uVar20 = *puStack_80;
    uVar15 = uVar17 + 1;
    uVar19 = uVar20;
    if (0xfff < uVar15) {
      uVar19 = *(ulonglong *)(uVar20 - 8);
      if (0x1f < (uVar20 - 8) - uVar19) {
LAB_141cbee3f:
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar15 = uVar17 + 0x28;
    }
    thunk_FUN_140392840(uVar19,uVar15);
  }
  return param_2;
}



// =========================================================
// request: 141cbf540
// function: FUN_141cbf540 @ 141cbf540 (body 141cbf540..141cc0dbe)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_141cbf540(longlong param_1,undefined8 *param_2,longlong *param_3,char param_4)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  char *pcVar4;
  code *pcVar5;
  undefined8 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  char cVar10;
  int iVar11;
  ulonglong uVar12;
  undefined8 *puVar13;
  undefined8 *puVar14;
  char *pcVar15;
  ulonglong uVar16;
  undefined8 *puVar17;
  longlong lVar18;
  char *pcVar19;
  int *piVar20;
  bool bVar21;
  ulonglong in_stack_fffffffffffffc68;
  undefined8 uStack_368;
  undefined8 uStack_360;
  undefined8 uStack_358;
  undefined8 uStack_350;
  undefined8 uStack_348;
  undefined8 uStack_340;
  undefined8 uStack_338;
  undefined8 uStack_330;
  char *pcStack_328;
  undefined8 uStack_320;
  undefined8 uStack_318;
  undefined8 uStack_310;
  undefined8 uStack_308;
  undefined8 uStack_300;
  undefined1 uStack_2f8;
  undefined8 uStack_2f0;
  char *pcStack_2e8;
  undefined8 *puStack_2e0;
  char *pcStack_2d8;
  undefined8 *puStack_2d0;
  char *pcStack_2c8;
  undefined8 uStack_2c0;
  undefined8 uStack_2b8;
  char **ppcStack_2b0;
  undefined8 uStack_2a8;
  undefined8 uStack_2a0;
  undefined8 uStack_298;
  undefined8 uStack_290;
  undefined8 uStack_288;
  undefined8 uStack_280;
  undefined8 uStack_278;
  undefined8 uStack_270;
  undefined8 uStack_268;
  undefined8 uStack_260;
  undefined8 uStack_258;
  undefined8 uStack_250;
  undefined8 uStack_248;
  undefined8 uStack_240;
  undefined8 uStack_238;
  undefined8 uStack_230;
  undefined8 uStack_228;
  undefined8 uStack_220;
  undefined8 uStack_218;
  undefined8 uStack_210;
  undefined8 uStack_208;
  undefined8 uStack_200;
  undefined8 uStack_1f8;
  undefined4 uStack_1f0;
  undefined1 uStack_1b8;
  char *pcStack_1a8;
  undefined8 *puStack_1a0;
  undefined8 uStack_198;
  longlong lStack_190;
  longlong *plStack_188;
  char *pcStack_180;
  undefined8 uStack_178;
  longlong lStack_170;
  longlong lStack_168;
  longlong lStack_160;
  char *pcStack_158;
  longlong lStack_150;
  undefined8 uStack_148;
  ulonglong uStack_140;
  undefined8 uStack_118;
  longlong lStack_110;
  char *pcStack_108;
  undefined8 *puStack_100;
  char *pcStack_f8;
  undefined8 *puStack_f0;
  char *pcStack_e8;
  undefined8 *puStack_e0;
  undefined8 uStack_d8;
  undefined8 uStack_d0;
  undefined8 uStack_c8;
  ulonglong uStack_c0;
  undefined8 uStack_b8;
  char *pcStack_98;
  undefined8 *puStack_90;
  undefined8 *puStack_80;
  undefined1 uStack_71;
  undefined8 uStack_70;
  
  uStack_70 = 0xfffffffffffffffe;
  uStack_198 = 0;
  lStack_190 = 0;
  lVar3 = *(longlong *)(param_1 + 0x160);
  plStack_188 = param_3;
  if (lVar3 != 0) {
    iVar11 = *(int *)(lVar3 + 8);
    do {
      if (iVar11 == 0) goto LAB_141cbf5d0;
      LOCK();
      iVar2 = *(int *)(lVar3 + 8);
      bVar21 = iVar11 == iVar2;
      if (bVar21) {
        *(int *)(lVar3 + 8) = iVar11 + 1;
      }
      else {
        iVar11 = iVar2;
      }
      UNLOCK();
    } while (!bVar21);
    uStack_198 = *(undefined8 *)(param_1 + 0x158);
    lStack_190 = *(longlong *)(param_1 + 0x160);
    if (*(longlong *)(param_1 + 0x158) != 0) {
      if (param_4 != '\0') goto LAB_141cbf805;
      func_0x00014e943628(&DAT_1528c1488);
      LOCK();
      _DAT_1528c14e8 = _DAT_1528c14e8 + 1;
      UNLOCK();
      func_0x00014e94364c(&DAT_1528c1488);
      if ((_DAT_1528c14f0 == (char *)0x0) || (*_DAT_1528c14f0 != '\x01')) {
        pcStack_2e8 = (char *)0x0;
        puStack_2e0 = (undefined8 *)((ulonglong)puStack_2e0._1_7_ << 8);
        FUN_1403b1f00(&DAT_1528c1488);
        goto LAB_141cbf7f6;
      }
      if (_DAT_1528c14f8 == (undefined8 *)0x0) {
        puVar13 = (undefined8 *)0x0;
      }
      else {
        LOCK();
        *(int *)(_DAT_1528c14f8 + 1) = *(int *)(_DAT_1528c14f8 + 1) + 1;
        UNLOCK();
        puVar13 = _DAT_1528c14f8;
      }
      pcVar19 = _DAT_1528c1500;
      pcStack_2e8 = &DAT_1528c1488;
      puStack_2e0 = (undefined8 *)CONCAT71(puStack_2e0._1_7_,1);
      pcStack_2c8 = _DAT_1528c1500;
      if (_DAT_1528c14f0 == (char *)0x0) goto LAB_141cc0c70;
      if (*_DAT_1528c14f0 != '\x01') goto LAB_141cc0c70;
      uStack_d8 = (char *)0x0;
      uStack_d0 = (undefined8 *)0x0;
      uStack_c8 = 0;
      uStack_c0 = 0xf;
      uStack_368 = 0;
      uStack_360 = 0;
      uStack_358 = 0;
      uStack_350 = 0xf;
      uStack_348 = 0;
      uStack_340 = 0;
      uStack_338 = 0;
      uStack_330 = 0xf;
      uStack_148 = 0;
      uStack_140 = 0;
      pcStack_158 = (char *)0x0;
      lStack_150 = 0;
      uStack_71 = 1;
      pcStack_2d8 = _DAT_1528c14f0;
      puStack_2d0 = puVar13;
      pcVar15 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
      if (pcVar15 == (char *)0x0) goto LAB_141cc0d41;
      while( true ) {
        uVar6 = s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._35_8_;
        uStack_148 = 0x2b;
        uStack_140 = 0x2f;
        *(ulonglong *)(pcVar15 + 0x1b) =
             CONCAT35(s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._32_3_,
                      s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._27_5_);
        *(undefined8 *)(pcVar15 + 0x23) = uVar6;
        uVar6 = CONCAT53(s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._27_5_,
                         s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._24_3_);
        *(undefined8 *)(pcVar15 + 0x10) = s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._16_8_;
        *(undefined8 *)(pcVar15 + 0x18) = uVar6;
        uVar9 = s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._12_4_;
        uVar8 = s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._8_4_;
        uVar7 = s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._4_4_;
        *(undefined4 *)pcVar15 = s_PlayFabSignInHandler_XBL___XBL_A_14f598fce._0_4_;
        *(undefined4 *)(pcVar15 + 4) = uVar7;
        *(undefined4 *)(pcVar15 + 8) = uVar8;
        *(undefined4 *)(pcVar15 + 0xc) = uVar9;
        pcVar15[0x2b] = '\0';
        in_stack_fffffffffffffc68 = in_stack_fffffffffffffc68 & 0xffffffffffffff00;
        pcStack_158 = pcVar15;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                  (pcVar19,4,0,&pcStack_158,in_stack_fffffffffffffc68,1,0xffffffff,0,&uStack_368,
                   &uStack_d8);
        if (0xf < uStack_140) {
          uVar16 = uStack_140 + 1;
          pcVar19 = pcStack_158;
          if (0xfff < uVar16) {
            pcVar19 = *(char **)(pcStack_158 + -8);
            if ((char *)0x1f < pcStack_158 + (-8 - (longlong)pcVar19)) goto LAB_141cc0d63;
            uVar16 = uStack_140 + 0x28;
          }
          thunk_FUN_140392840(pcVar19,uVar16);
        }
        if (0xf < uStack_c0) {
          uVar16 = uStack_c0 + 1;
          pcVar19 = uStack_d8;
          if (0xfff < uVar16) {
            pcVar19 = *(char **)(uStack_d8 + -8);
            if ((char *)0x1f < uStack_d8 + (-8 - (longlong)pcVar19)) goto LAB_141cc0d63;
            uVar16 = uStack_c0 + 0x28;
          }
          thunk_FUN_140392840(pcVar19,uVar16);
        }
LAB_141cc0c70:
        pcStack_2d8 = (char *)0x0;
        puStack_2d0 = (undefined8 *)0x0;
        if (puVar13 != (undefined8 *)0x0) {
          LOCK();
          piVar20 = (int *)(puVar13 + 1);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
            LOCK();
            piVar20 = (int *)((longlong)puVar13 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
            }
          }
          puVar13 = puStack_2d0;
          pcStack_2c8 = (char *)0x0;
          if (puStack_2d0 != (undefined8 *)0x0) {
            LOCK();
            piVar20 = (int *)(puStack_2d0 + 1);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_2d0);
              LOCK();
              piVar20 = (int *)((longlong)puVar13 + 0xc);
              *piVar20 = *piVar20 + -1;
              UNLOCK();
              if (*piVar20 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
              }
            }
          }
        }
LAB_141cbf7f6:
        if ((char)puStack_2e0 == '\x01') {
          FUN_1403b1f00(pcStack_2e8);
        }
LAB_141cbf805:
        uStack_118 = 0;
        lStack_110 = 0;
        lVar3 = *(longlong *)(param_1 + 0x160);
        if (lVar3 != 0) break;
LAB_141cbf870:
        pcStack_2e8 = (char *)0x0;
        puStack_2e0 = (undefined8 *)0x0;
        pcStack_2d8 = (char *)0x0;
        puStack_2d0 = (undefined8 *)0xf;
        pcStack_2c8 = (char *)0x2ffffffff;
        uStack_c8 = 0;
        uStack_c0 = 0xf;
        uStack_d8 = (char *)0x0;
        uStack_d0 = (undefined8 *)0x0;
        uStack_b8 = 0x2ffffffff;
        puVar13 = (undefined8 *)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x60);
        if (puVar13 == (undefined8 *)0x0) {
          FUN_1409bc760(0x60);
        }
        piVar20 = (int *)(puVar13 + 1);
        puVar13[1] = 0x100000001;
        *puVar13 = &UNK_14f110e80;
        uStack_c8 = 0;
        uStack_c0 = 0xf;
        uStack_d8 = (char *)((ulonglong)uStack_d8 & 0xffffffffffffff00);
        puVar13[3] = 0;
        puVar13[4] = 0;
        puVar13[2] = &UNK_14f110ea0;
        puVar13[5] = &UNK_14f110ec0;
        puVar13[6] = 0;
        puVar13[7] = 0;
        puVar13[8] = 0;
        puVar13[9] = 0xf;
        puVar13[10] = 0x2ffffffff;
        *(undefined1 *)(puVar13 + 0xb) = 1;
        LOCK();
        *(int *)(puVar13 + 1) = *(int *)(puVar13 + 1) + 1;
        UNLOCK();
        pcVar19 = (char *)(puVar13 + 2);
        LOCK();
        *(int *)((longlong)puVar13 + 0xc) = *(int *)((longlong)puVar13 + 0xc) + 1;
        UNLOCK();
        puVar13[3] = pcVar19;
        lVar3 = puVar13[4];
        puVar13[4] = puVar13;
        if (lVar3 != 0) {
          LOCK();
          piVar1 = (int *)(lVar3 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          }
        }
        LOCK();
        *piVar20 = *piVar20 + -1;
        UNLOCK();
        if (*piVar20 == 0) {
          piVar20 = (int *)((longlong)puVar13 + 0xc);
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
          LOCK();
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
          }
        }
        pcStack_108 = pcVar19;
        puStack_100 = puVar13;
        if (0xf < uStack_c0) {
          uVar16 = uStack_c0 + 1;
          pcVar19 = uStack_d8;
          if (0xfff < uVar16) {
            pcVar19 = *(char **)(uStack_d8 + -8);
            if ((char *)0x1f < uStack_d8 + (-8 - (longlong)pcVar19)) goto LAB_141cc0d63;
            uVar16 = uStack_c0 + 0x28;
          }
          thunk_FUN_140392840(pcVar19,uVar16);
        }
        if ((undefined8 *)0xf < puStack_2d0) {
          puVar13 = (undefined8 *)((longlong)puStack_2d0 + 1);
          pcVar19 = pcStack_2e8;
          if ((undefined8 *)0xfff < puVar13) {
            pcVar19 = *(char **)(pcStack_2e8 + -8);
            if ((char *)0x1f < pcStack_2e8 + (-8 - (longlong)pcVar19)) goto LAB_141cc0d63;
            puVar13 = puStack_2d0 + 5;
          }
          thunk_FUN_140392840(pcVar19,puVar13);
        }
LAB_141cc039c:
        lVar3 = lStack_110;
        if (lStack_110 != 0) {
          LOCK();
          piVar20 = (int *)(lStack_110 + 8);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_110);
            LOCK();
            piVar20 = (int *)(lVar3 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
            }
          }
        }
        puStack_f0 = puStack_100;
        pcStack_f8 = pcStack_108;
        pcStack_328 = "getAuthTokenXboxLive";
        uStack_320 = 0x14;
        uStack_318 = 0;
        uStack_310 = 0;
        uStack_308 = 0;
        uStack_300 = 0xffffffff00000001;
        uStack_2f8 = 0;
        uStack_2f0 = 0;
        pcStack_108 = (char *)0x0;
        puStack_100 = (undefined8 *)0x0;
        pcStack_158 = &UNK_14f110920;
        uStack_178 = 0;
        lStack_170 = 0;
        lStack_150 = param_1;
        puVar13 = (undefined8 *)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x1d8);
        if (puVar13 == (undefined8 *)0x0) {
          FUN_1409bc760(0x1d8);
        }
        param_1 = param_1 + 8;
        puVar13[1] = 0x100000001;
        *puVar13 = &UNK_14f0a22f0;
        uStack_d8 = (char *)0x0;
        uStack_d0 = (undefined8 *)0x0;
        if (pcStack_158 == (char *)0x0) {
          uStack_d8 = (char *)0x0;
        }
        else {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pcStack_158,&uStack_d8);
          uStack_d8 = pcStack_158;
        }
        pcStack_158 = (char *)0x0;
        pcVar19 = (char *)(puVar13 + 2);
        puStack_80 = puVar13;
        FUN_14076b600(pcVar19,param_1,&pcStack_328,1);
        pcStack_2e8 = (char *)0x0;
        puStack_2e0 = (undefined8 *)0x0;
        if (uStack_d8 == (char *)0x0) {
          pcStack_2e8 = (char *)0x0;
        }
        else {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_d8,&pcStack_2e8);
          pcStack_2e8 = uStack_d8;
        }
        puVar13 = puStack_80;
        uStack_d8 = (char *)0x0;
        puStack_80[0x15] = 0;
        puStack_80[0x16] = 0;
        puStack_80[0x14] = &UNK_14efcd320;
        puStack_80[0x17] = &UNK_14f0e3cf0;
        puStack_80[0x18] = 0;
        puStack_80[0x19] = 0;
        if (pcStack_2e8 == (char *)0x0) {
          pcVar15 = (char *)0x0;
        }
        else {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pcStack_2e8,puStack_80 + 0x18);
          pcVar15 = pcStack_2e8;
        }
        pcStack_2e8 = (char *)0x0;
        puVar13[0x18] = pcVar15;
        puVar13[0x20] = 0;
        puVar13[0x21] = 0;
        puVar13[0x22] = 0;
        puVar13[0x23] = 0xf;
        puVar13[0x24] = 0x100000000;
        *(undefined1 *)(puVar13 + 0x25) = 1;
        *(undefined1 *)(puVar13 + 0x28) = 0;
        puVar13[2] = &UNK_14f110870;
        puVar13[0x14] = &UNK_14f1108a0;
        puVar13[0x17] = &UNK_14f1108c0;
        *(undefined4 *)(puVar13 + 0x29) = 0;
        puVar13[0x2a] = 0;
        puVar13[0x2b] = 0;
        puVar13[0x2c] = 0;
        puVar13[0x2d] = 0;
        puVar13[0x2e] = 0;
        puVar13[0x2f] = 0;
        puVar13[0x30] = 0;
        puVar13[0x31] = 0;
        puVar13[0x32] = 0;
        _Mtx_init_in_situ(puVar13 + 0x29,2);
        *(undefined4 *)(puVar13 + 0x33) = 1;
        puVar13[0x34] = 0;
        puVar13[0x35] = 0;
        *(undefined8 *)((longlong)puVar13 + 0x1a9) = 0;
        *(undefined8 *)((longlong)puVar13 + 0x1b1) = 0;
        puVar13[0x38] = 0;
        puVar13[0x39] = 0;
        puVar13[0x3a] = 0;
        if (puVar13[0x18] == 0) {
          _DAT_00000000 = 0xdeadc0de;
        }
        if (uStack_d8 != (char *)0x0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_d8);
        }
        puStack_90 = puVar13;
        pcStack_98 = pcVar19;
        if ((puVar13[0x16] == 0) || (*(int *)(puVar13[0x16] + 8) == 0)) {
          LOCK();
          *(int *)(puVar13 + 1) = *(int *)(puVar13 + 1) + 1;
          UNLOCK();
          if (puVar13 == (undefined8 *)0x0) {
            puVar14 = (undefined8 *)0x0;
          }
          else {
            puVar14 = puVar13 + 0x14;
            LOCK();
            *(int *)((longlong)puVar13 + 0xc) = *(int *)((longlong)puVar13 + 0xc) + 1;
            UNLOCK();
          }
          puVar13[0x15] = puVar14;
          lVar3 = puVar13[0x16];
          puVar13[0x16] = puVar13;
          if (lVar3 != 0) {
            LOCK();
            piVar20 = (int *)(lVar3 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
            }
          }
          if (puVar13 != (undefined8 *)0x0) {
            LOCK();
            piVar20 = (int *)(puVar13 + 1);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
              LOCK();
              piVar20 = (int *)((longlong)puVar13 + 0xc);
              *piVar20 = *piVar20 + -1;
              UNLOCK();
              if (*piVar20 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
              }
            }
          }
        }
        if (puStack_90 == (undefined8 *)0x0) {
          uStack_d0 = (undefined8 *)0x0;
        }
        else {
          LOCK();
          *(int *)(puStack_90 + 1) = *(int *)(puStack_90 + 1) + 1;
          UNLOCK();
          uStack_d0 = puStack_90;
        }
        uStack_d8 = pcStack_98;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_1,&uStack_d8);
        pcVar15 = pcStack_98;
        pcVar19 = pcStack_f8;
        if (pcStack_f8 == (char *)0x0) goto LAB_141cc093d;
        FUN_140a2aab0(pcStack_98,0,0,0);
        puVar13 = puStack_f0;
        pcStack_f8 = (char *)0x0;
        puStack_f0 = (undefined8 *)0x0;
        pcStack_e8 = pcVar19;
        puStack_e0 = puVar13;
        iVar11 = _Mtx_lock(pcVar15 + 0x138);
        if (iVar11 != 0) {
          __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141cc0d88:
          pcVar15[0x184] = -2;
          pcVar15[0x185] = -1;
          pcVar15[0x186] = -1;
          pcVar15[0x187] = '\x7f';
          __Throw_Cpp_error_std__YAXH_Z(6);
          goto LAB_141cc0d9e;
        }
        if (*(int *)(pcVar15 + 0x184) == 0x7fffffff) goto LAB_141cc0d88;
        pcVar15[0x1a8] = '\0';
        if (puVar13 != (undefined8 *)0x0) {
          LOCK();
          *(int *)(puVar13 + 1) = *(int *)(puVar13 + 1) + 1;
          UNLOCK();
        }
        *(char **)(pcVar15 + 0x1b0) = pcVar19;
        lVar3 = *(longlong *)(pcVar15 + 0x1b8);
        *(undefined8 **)(pcVar15 + 0x1b8) = puVar13;
        if (lVar3 != 0) {
          LOCK();
          piVar20 = (int *)(lVar3 + 8);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
            LOCK();
            piVar20 = (int *)(lVar3 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
            }
          }
        }
        _Mtx_unlock(pcVar15 + 0x138);
        lVar3 = *(longlong *)(pcVar15 + 0xa0);
        if (lVar3 != 0) {
          iVar11 = *(int *)(lVar3 + 8);
          while (iVar11 != 0) {
            LOCK();
            iVar2 = *(int *)(lVar3 + 8);
            bVar21 = iVar11 == iVar2;
            if (bVar21) {
              *(int *)(lVar3 + 8) = iVar11 + 1;
            }
            else {
              iVar11 = iVar2;
            }
            UNLOCK();
            if (bVar21) {
              pcVar4 = *(char **)(pcVar15 + 0xa0);
              puVar14 = (undefined8 *)(*(longlong *)(pcVar15 + 0x98) + -0x90);
              if (*(longlong *)(pcVar15 + 0x98) == 0) {
                puVar14 = (undefined8 *)0x0;
              }
              if (pcVar4 == (char *)0x0) {
                puVar14 = (undefined8 *)0x0;
              }
              else {
                LOCK();
                *(int *)(pcVar4 + 0xc) = *(int *)(pcVar4 + 0xc) + 1;
                UNLOCK();
                LOCK();
                piVar20 = (int *)(pcVar4 + 8);
                *piVar20 = *piVar20 + -1;
                UNLOCK();
                if (*piVar20 == 0) {
                  piVar20 = (int *)(pcVar4 + 0xc);
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar4);
                  LOCK();
                  *piVar20 = *piVar20 + -1;
                  UNLOCK();
                  if (*piVar20 == 0) {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar4);
                  }
                }
              }
              pcStack_2e8 = &UNK_14f1108f0;
              ppcStack_2b0 = &pcStack_2e8;
              puStack_2e0 = puVar14;
              pcStack_2d8 = pcVar4;
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar19);
              if (puVar13 != (undefined8 *)0x0) {
                LOCK();
                piVar20 = (int *)(puVar13 + 1);
                *piVar20 = *piVar20 + -1;
                UNLOCK();
                if (*piVar20 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
                  LOCK();
                  piVar20 = (int *)((longlong)puVar13 + 0xc);
                  *piVar20 = *piVar20 + -1;
                  UNLOCK();
                  if (*piVar20 == 0) {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
                  }
                }
              }
              goto LAB_141cc093d;
            }
          }
        }
        pcVar15 = (char *)FUN_1400a4710();
LAB_141cc0d41:
        uStack_71 = 1;
        FUN_1409bc760(0x30);
      }
      iVar11 = *(int *)(lVar3 + 8);
      do {
        if (iVar11 == 0) goto LAB_141cbf870;
        LOCK();
        iVar2 = *(int *)(lVar3 + 8);
        bVar21 = iVar11 == iVar2;
        if (bVar21) {
          *(int *)(lVar3 + 8) = iVar11 + 1;
        }
        else {
          iVar11 = iVar2;
        }
        UNLOCK();
      } while (!bVar21);
      uStack_118 = *(undefined8 *)(param_1 + 0x158);
      lStack_110 = *(longlong *)(param_1 + 0x160);
      lVar3 = *(longlong *)(param_1 + 0x158);
      if (lVar3 == 0) goto LAB_141cbf870;
      if (lStack_110 == 0) {
        lStack_160 = 0;
      }
      else {
        LOCK();
        *(int *)(lStack_110 + 8) = *(int *)(lStack_110 + 8) + 1;
        UNLOCK();
        lStack_160 = lStack_110;
      }
      lStack_168 = lVar3;
      if ((((*(byte *)(lVar3 + 0x211) & 1) != 0) ||
          (*(longlong *)(*(longlong *)(lVar3 + 0x1e0) + 0x78) == 0)) &&
         (cVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(), cVar10 == '\0')) {
        pcStack_2e8 = (char *)0x0;
        puStack_2e0 = (undefined8 *)0x0;
        pcStack_2d8 = (char *)0x0;
        puStack_2d0 = (undefined8 *)0xf;
        pcStack_2c8 = (char *)0x3ffffffff;
        uStack_c8 = 0;
        uStack_c0 = 0xf;
        uStack_d8 = (char *)0x0;
        uStack_d0 = (undefined8 *)0x0;
        uStack_b8 = 0x3ffffffff;
        puVar13 = (undefined8 *)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x60);
        if (puVar13 == (undefined8 *)0x0) {
          FUN_1409bc760(0x60);
        }
        piVar20 = (int *)(puVar13 + 1);
        puVar13[1] = 0x100000001;
        *puVar13 = &UNK_14f110e80;
        uStack_c8 = 0;
        uStack_c0 = 0xf;
        uStack_d8 = (char *)((ulonglong)uStack_d8 & 0xffffffffffffff00);
        puVar13[3] = 0;
        puVar13[4] = 0;
        puVar13[2] = &UNK_14f110ea0;
        puVar13[5] = &UNK_14f110ec0;
        puVar13[6] = 0;
        puVar13[7] = 0;
        puVar13[8] = 0;
        puVar13[9] = 0xf;
        puVar13[10] = 0x3ffffffff;
        *(undefined1 *)(puVar13 + 0xb) = 1;
        LOCK();
        *(int *)(puVar13 + 1) = *(int *)(puVar13 + 1) + 1;
        UNLOCK();
        pcVar19 = (char *)(puVar13 + 2);
        LOCK();
        *(int *)((longlong)puVar13 + 0xc) = *(int *)((longlong)puVar13 + 0xc) + 1;
        UNLOCK();
        puVar13[3] = pcVar19;
        lVar3 = puVar13[4];
        puVar13[4] = puVar13;
        if (lVar3 != 0) {
          LOCK();
          piVar1 = (int *)(lVar3 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          }
        }
        LOCK();
        *piVar20 = *piVar20 + -1;
        UNLOCK();
        if (*piVar20 == 0) {
          piVar20 = (int *)((longlong)puVar13 + 0xc);
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
          LOCK();
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
          }
        }
        pcStack_108 = pcVar19;
        puStack_100 = puVar13;
        if (0xf < uStack_c0) {
          uVar16 = uStack_c0 + 1;
          pcVar19 = uStack_d8;
          if (0xfff < uVar16) {
            pcVar19 = *(char **)(uStack_d8 + -8);
            if ((char *)0x1f < uStack_d8 + (-8 - (longlong)pcVar19)) goto LAB_141cc0d63;
            uVar16 = uStack_c0 + 0x28;
          }
          thunk_FUN_140392840(pcVar19,uVar16);
        }
        if ((undefined8 *)0xf < puStack_2d0) {
          puVar13 = (undefined8 *)((longlong)puStack_2d0 + 1);
          pcVar19 = pcStack_2e8;
          if ((undefined8 *)0xfff < puVar13) {
            pcVar19 = *(char **)(pcStack_2e8 + -8);
            if ((char *)0x1f < pcStack_2e8 + (-8 - (longlong)pcVar19)) goto LAB_141cc0d63;
            puVar13 = puStack_2d0 + 5;
          }
          thunk_FUN_140392840(pcVar19,puVar13);
        }
LAB_141cc0365:
        lVar3 = lStack_160;
        if (lStack_160 != 0) {
          LOCK();
          piVar20 = (int *)(lStack_160 + 8);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_160);
            LOCK();
            piVar20 = (int *)(lVar3 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
            }
          }
        }
        goto LAB_141cc039c;
      }
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_118,&pcStack_1a8,&DAT_1529403b8);
      puStack_f0 = puStack_1a0;
      pcStack_f8 = pcStack_1a8;
      pcStack_328 = "checkAuthTokenXboxLive";
      uStack_320 = 0x16;
      uStack_318 = 0;
      uStack_310 = 0;
      uStack_308 = 0;
      uStack_300 = 0xffffffff00000001;
      uStack_2f8 = 0;
      uStack_2f0 = 0;
      pcStack_1a8 = (char *)0x0;
      puStack_1a0 = (undefined8 *)0x0;
      lStack_150 = 0;
      pcStack_158 = &UNK_14f110a20;
      uStack_178 = 0;
      lStack_170 = 0;
      puVar13 = (undefined8 *)
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x1e8);
      if (puVar13 == (undefined8 *)0x0) {
        FUN_1409bc760(0x1e8);
      }
      lVar3 = param_1 + 8;
      puVar13[1] = 0x100000001;
      *puVar13 = &UNK_14effc990;
      uStack_d8 = (char *)0x0;
      uStack_d0 = (undefined8 *)0x0;
      if (pcStack_158 == (char *)0x0) {
        uStack_d8 = (char *)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pcStack_158,&uStack_d8);
        uStack_d8 = pcStack_158;
      }
      pcStack_158 = (char *)0x0;
      pcVar19 = (char *)(puVar13 + 2);
      puStack_80 = puVar13;
      FUN_14076b600(pcVar19,lVar3,&pcStack_328,1);
      pcStack_2e8 = (char *)0x0;
      puStack_2e0 = (undefined8 *)0x0;
      if (uStack_d8 == (char *)0x0) {
        pcStack_2e8 = (char *)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_d8,&pcStack_2e8);
        pcStack_2e8 = uStack_d8;
      }
      puVar13 = puStack_80;
      uStack_d8 = (char *)0x0;
      puStack_80[0x15] = 0;
      puStack_80[0x16] = 0;
      puStack_80[0x14] = &UNK_14efcd320;
      puStack_80[0x17] = &UNK_14f1109c0;
      puStack_80[0x18] = 0;
      puStack_80[0x19] = 0;
      if (pcStack_2e8 == (char *)0x0) {
        pcVar15 = (char *)0x0;
      }
      else {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pcStack_2e8,puStack_80 + 0x18);
        pcVar15 = pcStack_2e8;
      }
      pcStack_2e8 = (char *)0x0;
      puVar13[0x18] = pcVar15;
      puVar13[0x20] = 0;
      puVar13[0x21] = 0;
      puVar13[0x22] = 0;
      puVar13[0x23] = 0xf;
      *(undefined1 *)(puVar13 + 0x24) = 1;
      *(undefined1 *)(puVar13 + 0x2a) = 0;
      puVar13[2] = &UNK_14f110940;
      puVar13[0x14] = &UNK_14f110970;
      puVar13[0x17] = &UNK_14f110990;
      puVar14 = puVar13 + 0x2b;
      *(undefined4 *)(puVar13 + 0x2b) = 0;
      puVar13[0x2c] = 0;
      puVar13[0x2d] = 0;
      puVar13[0x2e] = 0;
      puVar13[0x2f] = 0;
      puVar13[0x30] = 0;
      puVar13[0x31] = 0;
      puVar13[0x32] = 0;
      puVar13[0x33] = 0;
      puVar13[0x34] = 0;
      _Mtx_init_in_situ(puVar14,2);
      *(undefined4 *)(puVar13 + 0x35) = 1;
      puVar13[0x36] = 0;
      puVar13[0x37] = 0;
      *(undefined8 *)((longlong)puVar13 + 0x1b9) = 0;
      *(undefined8 *)((longlong)puVar13 + 0x1c1) = 0;
      puVar13[0x3a] = 0;
      puVar13[0x3b] = 0;
      puVar13[0x3c] = 0;
      if (puVar13[0x18] == 0) {
        _DAT_00000000 = 0xdeadc0de;
      }
      if (uStack_d8 != (char *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_d8);
      }
      pcStack_180 = (char *)(puStack_80 + 0x14);
      puStack_90 = puStack_80;
      pcStack_98 = pcVar19;
      if ((puStack_80[0x16] == 0) || (*(int *)(puStack_80[0x16] + 8) == 0)) {
        LOCK();
        *(int *)(puStack_80 + 1) = *(int *)(puStack_80 + 1) + 1;
        UNLOCK();
        piVar20 = (int *)(puStack_80 + 1);
        LOCK();
        *(int *)((longlong)puStack_80 + 0xc) = *(int *)((longlong)puStack_80 + 0xc) + 1;
        UNLOCK();
        puStack_80[0x15] = pcStack_180;
        lVar18 = puStack_80[0x16];
        puStack_80[0x16] = puStack_80;
        if (lVar18 != 0) {
          LOCK();
          piVar1 = (int *)(lVar18 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          }
        }
        LOCK();
        *piVar20 = *piVar20 + -1;
        UNLOCK();
        if (*piVar20 == 0) {
          piVar20 = (int *)((longlong)puStack_80 + 0xc);
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          LOCK();
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          }
        }
      }
      LOCK();
      *(int *)(puStack_80 + 1) = *(int *)(puStack_80 + 1) + 1;
      UNLOCK();
      uStack_d0 = puStack_80;
      uStack_d8 = pcVar19;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3,&uStack_d8);
      pcVar15 = pcStack_f8;
      if (pcStack_f8 == (char *)0x0) {
LAB_141cc0264:
        puVar13 = puStack_f0;
        if (puStack_f0 != (undefined8 *)0x0) {
          LOCK();
          piVar20 = (int *)(puStack_f0 + 1);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_f0);
            LOCK();
            piVar20 = (int *)((longlong)puVar13 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
            }
          }
        }
        if (pcStack_158 != (char *)0x0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pcStack_158);
        }
        puVar13 = puStack_80;
        LOCK();
        *(int *)(puStack_80 + 1) = *(int *)(puStack_80 + 1) + 1;
        UNLOCK();
        puStack_2e0 = puStack_80;
        pcStack_2e8 = pcVar19;
        FUN_140773200(lVar3,&pcStack_2e8);
        lVar3 = lStack_170;
        if (lStack_170 != 0) {
          LOCK();
          piVar20 = (int *)(lStack_170 + 8);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_170);
            LOCK();
            piVar20 = (int *)(lVar3 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
            }
          }
        }
        puVar14 = puStack_1a0;
        pcStack_108 = pcStack_180;
        puStack_100 = puVar13;
        if (puStack_1a0 != (undefined8 *)0x0) {
          LOCK();
          piVar20 = (int *)(puStack_1a0 + 1);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_1a0);
            LOCK();
            piVar20 = (int *)((longlong)puVar14 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar14);
            }
          }
        }
        goto LAB_141cc0365;
      }
      FUN_140cf66e0(pcVar19,0,0,0);
      puVar13 = puStack_f0;
      pcStack_f8 = (char *)0x0;
      puStack_f0 = (undefined8 *)0x0;
      pcStack_e8 = pcVar15;
      puStack_e0 = puVar13;
      iVar11 = _Mtx_lock(puVar14);
      if (iVar11 != 0) {
LAB_141cc0d9e:
        puVar17 = (undefined8 *)__Throw_Cpp_error_std__YAXH_Z(5);
LAB_141cc0da9:
        *(undefined4 *)((longlong)puVar17 + 0x1a4) = 0x7ffffffe;
        __Throw_Cpp_error_std__YAXH_Z(6);
        pcVar5 = (code *)swi(3);
        puVar13 = (undefined8 *)(*pcVar5)();
        return puVar13;
      }
      puVar17 = puStack_80;
      if (*(int *)((longlong)puStack_80 + 0x1a4) == 0x7fffffff) goto LAB_141cc0da9;
      *(undefined1 *)(puStack_80 + 0x39) = 0;
      if (puVar13 == (undefined8 *)0x0) {
        puVar13 = (undefined8 *)0x0;
      }
      else {
        LOCK();
        *(int *)(puVar13 + 1) = *(int *)(puVar13 + 1) + 1;
        UNLOCK();
        puVar13 = puStack_e0;
        pcVar15 = pcStack_e8;
      }
      puStack_80[0x3a] = pcVar15;
      lVar18 = puStack_80[0x3b];
      puStack_80[0x3b] = puVar13;
      if (lVar18 != 0) {
        LOCK();
        piVar20 = (int *)(lVar18 + 8);
        *piVar20 = *piVar20 + -1;
        UNLOCK();
        if (*piVar20 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar18);
          LOCK();
          piVar20 = (int *)(lVar18 + 0xc);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar18);
          }
        }
      }
      _Mtx_unlock(puVar14);
      lVar18 = puStack_80[0x16];
      if (lVar18 != 0) {
        iVar11 = *(int *)(lVar18 + 8);
        do {
          if (iVar11 == 0) goto LAB_141cc0d5d;
          LOCK();
          iVar2 = *(int *)(lVar18 + 8);
          bVar21 = iVar11 == iVar2;
          if (bVar21) {
            *(int *)(lVar18 + 8) = iVar11 + 1;
          }
          else {
            iVar11 = iVar2;
          }
          UNLOCK();
        } while (!bVar21);
        pcVar15 = (char *)puStack_80[0x16];
        puVar13 = (undefined8 *)(puStack_80[0x15] + -0x90);
        if (puStack_80[0x15] == 0) {
          puVar13 = (undefined8 *)0x0;
        }
        if (pcVar15 == (char *)0x0) {
          puVar13 = (undefined8 *)0x0;
        }
        else {
          LOCK();
          *(int *)(pcVar15 + 0xc) = *(int *)(pcVar15 + 0xc) + 1;
          UNLOCK();
          LOCK();
          piVar20 = (int *)(pcVar15 + 8);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            piVar20 = (int *)(pcVar15 + 0xc);
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar15);
            LOCK();
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcVar15);
            }
          }
        }
        pcStack_2e8 = &UNK_14f1109f0;
        ppcStack_2b0 = &pcStack_2e8;
        puStack_2e0 = puVar13;
        pcStack_2d8 = pcVar15;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        puVar13 = puStack_e0;
        if (puStack_e0 != (undefined8 *)0x0) {
          LOCK();
          piVar20 = (int *)(puStack_e0 + 1);
          *piVar20 = *piVar20 + -1;
          UNLOCK();
          if (*piVar20 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_e0);
            LOCK();
            piVar20 = (int *)((longlong)puVar13 + 0xc);
            *piVar20 = *piVar20 + -1;
            UNLOCK();
            if (*piVar20 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
            }
          }
        }
        goto LAB_141cc0264;
      }
LAB_141cc0d5d:
      FUN_1400a4710();
      goto LAB_141cc0d63;
    }
  }
LAB_141cbf5d0:
  pcStack_2e8 = (char *)((ulonglong)pcStack_2e8 & 0xffffffffffff0000);
  puStack_2e0 = (undefined8 *)0x0;
  pcStack_2d8 = (char *)0x0;
  puStack_2d0 = (undefined8 *)0x0;
  pcStack_2c8 = (char *)0xf;
  uStack_2c0 = 0;
  uStack_2b8 = 0;
  ppcStack_2b0 = (char **)0x0;
  uStack_2a8 = 0xf;
  uStack_2a0 = 0;
  uStack_298 = 0;
  uStack_290 = 0;
  uStack_288 = 0xf;
  uStack_280 = 0;
  uStack_278 = 0;
  uStack_270 = 0;
  uStack_268 = 0;
  uStack_260 = 0;
  uStack_258 = 0xf;
  uStack_250 = 0;
  uStack_248 = 0;
  uStack_240 = 0;
  uStack_238 = 0xf;
  uStack_230 = 0;
  uStack_228 = 0;
  uStack_220 = 0;
  uStack_218 = 0xf;
  uStack_210 = 0;
  uStack_208 = 0;
  uStack_200 = 0;
  uStack_1f8 = 0xf;
  uStack_1f0 = 0x400;
  uStack_1b8 = 0;
  FUN_141cf49a0(&uStack_d8,&pcStack_2e8);
  *(undefined4 *)param_2 = (undefined4)uStack_d8;
  *(undefined4 *)((longlong)param_2 + 4) = uStack_d8._4_4_;
  *(undefined4 *)(param_2 + 1) = (undefined4)uStack_d0;
  *(undefined4 *)((longlong)param_2 + 0xc) = uStack_d0._4_4_;
  FUN_141cbbec0(&pcStack_2e8);
  goto LAB_141cbf6d1;
LAB_141cc093d:
  puVar13 = puStack_f0;
  if (puStack_f0 != (undefined8 *)0x0) {
    LOCK();
    piVar20 = (int *)(puStack_f0 + 1);
    *piVar20 = *piVar20 + -1;
    UNLOCK();
    if (*piVar20 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_f0);
      LOCK();
      piVar20 = (int *)((longlong)puVar13 + 0xc);
      *piVar20 = *piVar20 + -1;
      UNLOCK();
      if (*piVar20 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar13);
      }
    }
  }
  if (pcStack_158 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pcStack_158);
  }
  pcVar19 = pcStack_98;
  if (puStack_90 == (undefined8 *)0x0) {
    puVar13 = (undefined8 *)0x0;
  }
  else {
    LOCK();
    *(int *)(puStack_90 + 1) = *(int *)(puStack_90 + 1) + 1;
    UNLOCK();
    puVar13 = puStack_90;
  }
  pcStack_2e8 = pcStack_98;
  puStack_2e0 = puVar13;
  FUN_140773200(param_1,&pcStack_2e8);
  pcStack_98 = (char *)0x0;
  puStack_90 = (undefined8 *)0x0;
  pcStack_e8 = pcVar19 + 0x90;
  if (pcVar19 == (char *)0x0) {
    pcStack_e8 = (char *)0x0;
  }
  puStack_e0 = puVar13;
  FUN_141ce5d80(&uStack_d8,&pcStack_e8);
  puVar13 = uStack_d0;
  pcVar19 = uStack_d8;
  lVar3 = lStack_170;
  uStack_d8 = (char *)0x0;
  uStack_d0 = (undefined8 *)0x0;
  if (lStack_170 != 0) {
    LOCK();
    piVar20 = (int *)(lStack_170 + 8);
    *piVar20 = *piVar20 + -1;
    UNLOCK();
    if (*piVar20 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_170);
      LOCK();
      piVar20 = (int *)(lVar3 + 0xc);
      *piVar20 = *piVar20 + -1;
      UNLOCK();
      if (*piVar20 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
      }
    }
  }
  puVar14 = puStack_100;
  *param_2 = pcVar19;
  param_2[1] = puVar13;
  if (puStack_100 != (undefined8 *)0x0) {
    LOCK();
    piVar20 = (int *)(puStack_100 + 1);
    *piVar20 = *piVar20 + -1;
    UNLOCK();
    if (*piVar20 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_100);
      LOCK();
      piVar20 = (int *)((longlong)puVar14 + 0xc);
      *piVar20 = *piVar20 + -1;
      UNLOCK();
      if (*piVar20 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar14);
      }
    }
  }
LAB_141cbf6d1:
  lVar3 = lStack_190;
  if (lStack_190 != 0) {
    LOCK();
    piVar20 = (int *)(lStack_190 + 8);
    *piVar20 = *piVar20 + -1;
    UNLOCK();
    if (*piVar20 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_190);
      LOCK();
      piVar20 = (int *)(lVar3 + 0xc);
      *piVar20 = *piVar20 + -1;
      UNLOCK();
      if (*piVar20 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar3);
      }
    }
  }
  uVar16 = plStack_188[3];
  if (0xf < uVar16) {
    lVar3 = *plStack_188;
    uVar12 = uVar16 + 1;
    lVar18 = lVar3;
    if (0xfff < uVar12) {
      lVar18 = *(longlong *)(lVar3 + -8);
      if (0x1f < (ulonglong)((lVar3 + -8) - lVar18)) {
LAB_141cc0d63:
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar12 = uVar16 + 0x28;
    }
    thunk_FUN_140392840(lVar18,uVar12);
  }
  return param_2;
}



// =========================================================
// request: 141cde360
// function: FUN_141cde360 @ 141cde360 (body 141cde360..141ce0d9f)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_141cde360(undefined8 *param_1,longlong param_2)

{
  undefined8 *puVar1;
  int *piVar2;
  char *pcVar3;
  int iVar4;
  ulonglong **ppuVar5;
  code *pcVar6;
  longlong lVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  char cVar10;
  int iVar11;
  uint uVar12;
  undefined8 uVar13;
  ulonglong ****ppppuVar14;
  ulonglong **ppuVar15;
  ulonglong ****ppppuVar16;
  ulonglong ***pppuVar17;
  ulonglong uVar18;
  undefined8 *puVar19;
  undefined4 uVar20;
  ulonglong ****ppppuVar21;
  ulonglong ****ppppuVar22;
  ulonglong uVar23;
  longlong lVar24;
  ulonglong ***pppuVar25;
  ulonglong ****ppppuVar26;
  ulonglong ****ppppuVar27;
  undefined8 ***unaff_R13;
  undefined8 ****ppppuVar28;
  ulonglong ****unaff_R14;
  bool bVar29;
  ulonglong ****ppppuStack_458;
  ulonglong ****ppppuStack_450;
  ulonglong ****ppppuStack_440;
  ulonglong ****ppppuStack_438;
  ulonglong ****ppppuStack_430;
  ulonglong ****ppppuStack_428;
  ulonglong ****ppppuStack_420;
  undefined8 uStack_418;
  longlong lStack_410;
  undefined8 uStack_408;
  longlong lStack_400;
  ulonglong ****ppppuStack_3f8;
  ulonglong ****ppppuStack_3f0;
  ulonglong ****ppppuStack_3e8;
  undefined4 uStack_3e0;
  undefined4 uStack_3dc;
  undefined8 uStack_3d8;
  longlong lStack_3d0;
  undefined8 uStack_3c8;
  longlong lStack_3c0;
  undefined4 uStack_3b8;
  undefined4 uStack_3b4;
  undefined4 uStack_3b0;
  undefined4 uStack_3ac;
  ulonglong ***pppuStack_3a0;
  ulonglong ****ppppuStack_398;
  undefined4 uStack_390;
  ulonglong ****ppppuStack_388;
  ulonglong ****ppppuStack_380;
  ulonglong ***pppuStack_378;
  ulonglong ***pppuStack_370;
  ulonglong ***pppuStack_360;
  ulonglong ****ppppuStack_358;
  undefined8 uStack_350;
  ulonglong ***pppuStack_348;
  ulonglong ***pppuStack_340;
  ulonglong ***pppuStack_338;
  ulonglong ***pppuStack_330;
  ulonglong ****ppppuStack_328;
  ulonglong ****ppppuStack_320;
  ulonglong ****ppppuStack_318;
  ulonglong ****ppppuStack_310;
  ulonglong ****ppppuStack_308;
  ulonglong ****ppppuStack_2f8;
  ulonglong ****ppppuStack_2f0;
  ulonglong ***pppuStack_2e8;
  ulonglong ***pppuStack_2e0;
  ulonglong **ppuStack_2d8;
  ulonglong uStack_2d0;
  undefined8 uStack_2c8;
  undefined8 uStack_2c0;
  undefined1 uStack_2b8;
  undefined8 uStack_2b0;
  ulonglong ****ppppuStack_2a8;
  ulonglong ****ppppuStack_2a0;
  undefined8 uStack_298;
  undefined8 uStack_290;
  ulonglong ****ppppuStack_288;
  ulonglong ****ppppuStack_280;
  ulonglong ***pppuStack_278;
  undefined8 uStack_270;
  undefined8 uStack_268;
  undefined8 uStack_260;
  undefined8 uStack_258;
  ulonglong ***pppuStack_250;
  undefined8 uStack_248;
  undefined8 uStack_240;
  ulonglong auStack_238 [2];
  undefined8 ****ppppuStack_228;
  undefined8 uStack_220;
  ulonglong ****ppppuStack_218;
  ulonglong ****ppppuStack_210;
  undefined8 uStack_208;
  undefined8 uStack_200;
  undefined8 uStack_1f8;
  undefined8 uStack_1f0;
  undefined8 uStack_1e8;
  undefined8 uStack_1e0;
  undefined8 uStack_1d8;
  undefined8 uStack_1d0;
  undefined8 uStack_1c8;
  undefined8 uStack_1c0;
  undefined8 uStack_1b8;
  undefined8 uStack_1b0;
  undefined8 uStack_1a8;
  undefined4 uStack_1a0;
  undefined1 uStack_168;
  ulonglong ****ppppuStack_158;
  ulonglong ****ppppuStack_150;
  ulonglong ****ppppuStack_148;
  ulonglong ****ppppuStack_140;
  ulonglong ***pppuStack_138;
  uint uStack_130;
  undefined4 uStack_12c;
  undefined4 uStack_128;
  undefined4 uStack_124;
  undefined8 *puStack_120;
  ulonglong uStack_118;
  ulonglong ***apppuStack_110 [7];
  ulonglong ****ppppuStack_d8;
  ulonglong ****ppppuStack_d0;
  ulonglong ****ppppuStack_c8;
  ulonglong ****ppppuStack_c0;
  ulonglong ****ppppuStack_b8;
  ulonglong ****ppppuStack_b0;
  ulonglong ****ppppuStack_a8;
  ulonglong ****ppppuStack_a0;
  ulonglong ****ppppuStack_90;
  ulonglong ****ppppuStack_88;
  ulonglong ****ppppuStack_80;
  ulonglong ****ppppuStack_78;
  undefined8 uStack_70;
  
  uStack_70 = 0xfffffffffffffffe;
  puVar19 = *(undefined8 **)(param_2 + 8);
  ppppuVar21 = (ulonglong ****)*puVar19;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar19[1],&ppppuStack_440,3);
  ppppuVar14 = (ulonglong ****)&uStack_298;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar19[1],ppppuVar14,1);
  ppppuVar27 = uStack_298;
  uStack_3b8 = (undefined4)uStack_298;
  uStack_3b4 = uStack_298._4_4_;
  uStack_3b0 = (undefined4)uStack_290;
  uStack_3ac = uStack_290._4_4_;
  ppppuStack_78 = ppppuVar21 + 0x6c;
  iVar11 = _Mtx_lock();
  if (iVar11 != 0) {
    __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141ce0c97:
    pcVar3 = (char *)((longlong)ppppuVar21 + 0x3ac);
    pcVar3[0] = -2;
    pcVar3[1] = -1;
    pcVar3[2] = -1;
    pcVar3[3] = '\x7f';
    __Throw_Cpp_error_std__YAXH_Z(6);
    goto LAB_141ce0cac;
  }
  if (*(int *)((longlong)ppppuVar21 + 0x3ac) == 0x7fffffff) goto LAB_141ce0c97;
  puVar1 = puVar19 + 1;
  uVar12 = *(uint *)(ppppuVar21 + 0x1a3);
  unaff_R14 = (ulonglong ****)(ulonglong)uVar12;
  _Mtx_unlock(ppppuVar21 + 0x6c);
  if (uVar12 - 5 < 2) {
    if (ppppuStack_440 == (ulonglong ****)0x0) {
      uStack_298 = (ulonglong ****)0x0;
      uStack_290 = (ulonglong ****)0x0;
      ppppuStack_288 = (ulonglong ****)0x0;
      ppppuStack_280 = (ulonglong ****)0xf;
      ppppuStack_158 = (ulonglong ****)CONCAT44(ppppuStack_158._4_4_,0x401);
      ppppuStack_150 = (ulonglong ****)&UNK_14f112f10;
      FUN_140cdfab0(ppppuVar21,param_1,uVar12,puVar1,&ppppuStack_158,&uStack_298,0);
      goto LAB_141cde9d3;
    }
    cVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    if (cVar10 == '\0') {
      uStack_298 = (ulonglong ****)0x0;
      uStack_290 = (ulonglong ****)0x0;
      ppppuStack_288 = (ulonglong ****)0x0;
      uVar20 = 0x403;
      if (uVar12 == 5) {
        uVar20 = 0x3f8;
      }
      ppppuStack_280 = (ulonglong ****)0xf;
      ppppuStack_158 = (ulonglong ****)CONCAT44(ppppuStack_158._4_4_,uVar20);
      ppppuStack_150 = (ulonglong ****)&UNK_14f112f10;
      FUN_140cdfab0(ppppuVar21,param_1,uVar12,puVar1,&ppppuStack_158,ppppuVar14,0);
      goto LAB_141cde9d3;
    }
    if (((ppppuVar27 != (ulonglong ****)0x0) && ((*(byte *)((longlong)ppppuVar27 + 0x211) & 1) == 0)
        ) && (ppppuVar27[0x3c][0xf] != (ulonglong **)0x0)) {
      uStack_298 = (ulonglong ****)0x0;
      uStack_290 = (ulonglong ****)0x0;
      ppppuStack_288 = (ulonglong ****)0x0;
      ppppuStack_280 = (ulonglong ****)0xf;
      iVar11 = _Mtx_lock(ppppuVar21 + 0x6c);
      if (iVar11 != 0) {
        __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141ce0d1a:
        pcVar3 = (char *)((longlong)ppppuVar21 + 0x3ac);
        pcVar3[0] = -2;
        pcVar3[1] = -1;
        pcVar3[2] = -1;
        pcVar3[3] = '\x7f';
        __Throw_Cpp_error_std__YAXH_Z(6);
        goto LAB_141ce0d2f;
      }
      if (*(int *)((longlong)ppppuVar21 + 0x3ac) == 0x7fffffff) goto LAB_141ce0d1a;
      ppppuVar27 = ppppuVar21 + 0x85;
      if (ppppuVar14 != ppppuVar27) {
        ppppuVar26 = (ulonglong ****)ppppuVar21[0x87];
        if ((ulonglong ***)0xf < ppppuVar21[0x88]) {
          ppppuVar27 = (ulonglong ****)ppppuVar21[0x85];
        }
        if (ppppuStack_280 < ppppuVar26) {
          FUN_14009d6d0(&uStack_298,ppppuVar26);
        }
        else {
          ppppuVar22 = ppppuVar14;
          if ((ulonglong ****)0xf < ppppuStack_280) {
            ppppuVar22 = uStack_298;
          }
          ppppuStack_288 = ppppuVar26;
          memmove(ppppuVar22,ppppuVar27,ppppuVar26);
          *(char *)((longlong)ppppuVar22 + (longlong)ppppuVar26) = '\0';
        }
      }
      _Mtx_unlock(ppppuVar21 + 0x6c);
      ppppuVar26 = ppppuStack_288;
      if (ppppuStack_288 != (ulonglong ****)0x0) {
        uVar13 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        cVar10 = FUN_14016f690(&uStack_298,uVar13);
        if (cVar10 == '\0') {
          FUN_141cb9310(ppppuVar21,param_1,puVar19 + 1,(uint)(uVar12 != 5) * 8 + 0x3fe);
          FUN_140073150(&uStack_298);
          goto LAB_141cde9d3;
        }
      }
      if ((ulonglong ****)0xf < ppppuStack_280) {
        ppppuVar27 = (ulonglong ****)((longlong)ppppuStack_280 + 1);
        ppppuVar22 = uStack_298;
        if ((ulonglong ****)0xfff < ppppuVar27) {
          ppppuVar22 = (ulonglong ****)uStack_298[-1];
          if ((char *)0x1f < (char *)((longlong)uStack_298 + (-8 - (longlong)ppppuVar22)))
          goto LAB_141ce0cf5;
          ppppuVar27 = ppppuStack_280 + 5;
        }
        thunk_FUN_140392840(ppppuVar22,ppppuVar27);
      }
      ppppuVar27 = (ulonglong ****)0x0;
      if (ppppuVar26 == (ulonglong ****)0x0) goto LAB_141cdea60;
    }
  }
  else if (((uVar12 == 1) && (ppppuVar27 != (ulonglong ****)0x0)) &&
          (((*(byte *)((longlong)ppppuVar27 + 0x211) & 1) == 0 &&
           (ppppuVar27[0x3c][0xf] != (ulonglong **)0x0)))) {
    ppppuStack_158 = (ulonglong ****)0x0;
    ppppuStack_150 = (ulonglong ****)0x0;
    ppppuStack_148 = (ulonglong ****)0x0;
    ppppuStack_140 = (ulonglong ****)0xf;
    iVar11 = _Mtx_lock(ppppuVar21 + 0x6c);
    if (iVar11 == 0) {
      if (*(int *)((longlong)ppppuVar21 + 0x3ac) != 0x7fffffff) {
        ppppuVar26 = ppppuVar21 + 0x85;
        ppppuVar27 = (ulonglong ****)&ppppuStack_158;
        if (ppppuVar27 != ppppuVar26) {
          ppppuVar14 = (ulonglong ****)ppppuVar21[0x87];
          if ((ulonglong ***)0xf < ppppuVar21[0x88]) {
            ppppuVar26 = (ulonglong ****)ppppuVar21[0x85];
          }
          if (ppppuStack_140 < ppppuVar14) {
            FUN_14009d6d0(&ppppuStack_158,ppppuVar14);
          }
          else {
            if ((ulonglong ****)0xf < ppppuStack_140) {
              ppppuVar27 = ppppuStack_158;
            }
            ppppuStack_148 = ppppuVar14;
            memmove(ppppuVar27,ppppuVar26,ppppuVar14);
            *(char *)((longlong)ppppuVar27 + (longlong)ppppuVar14) = '\0';
          }
        }
        _Mtx_unlock(ppppuVar21 + 0x6c);
        if (ppppuStack_148 == (ulonglong ****)0x0) {
          if ((ulonglong ****)0xf < ppppuStack_140) {
            ppppuVar26 = (ulonglong ****)((longlong)ppppuStack_140 + 1);
            ppppuVar22 = ppppuStack_158;
            if ((ulonglong ****)0xfff < ppppuVar26) {
              ppppuVar22 = (ulonglong ****)ppppuStack_158[-1];
              if ((char *)0x1f < (char *)((longlong)ppppuStack_158 + (-8 - (longlong)ppppuVar22)))
              goto LAB_141ce0cf5;
              ppppuVar26 = ppppuStack_140 + 5;
            }
            thunk_FUN_140392840(ppppuVar22,ppppuVar26);
          }
LAB_141cdea60:
          if (ppppuVar21[0x14] == (ulonglong ***)0x0) {
            ppppuStack_310 = (ulonglong ****)0x0;
          }
          else {
            LOCK();
            pppuVar17 = ppppuVar21[0x14] + 1;
            *(int *)pppuVar17 = *(int *)pppuVar17 + 1;
            UNLOCK();
            ppppuStack_310 = (ulonglong ****)ppppuVar21[0x14];
          }
          ppppuStack_318 = (ulonglong ****)ppppuVar21[0x13];
          ppppuStack_308 = (ulonglong ****)ppppuVar21[0x15];
          if (ppppuStack_318 == (ulonglong ****)0x0) goto LAB_141ce0c0f;
          if (*(char *)ppppuStack_318 == '\0') goto LAB_141ce0c0f;
          if (ppppuVar21[0x10] == (ulonglong ***)0x0) {
            pppuStack_330 = (ulonglong ***)0x0;
          }
          else {
            LOCK();
            pppuVar17 = ppppuVar21[0x10] + 1;
            *(int *)pppuVar17 = *(int *)pppuVar17 + 1;
            UNLOCK();
            pppuStack_330 = ppppuVar21[0x10];
          }
          pppuStack_338 = ppppuVar21[0xf];
          if (pppuStack_338 == (ulonglong ***)0x0) goto LAB_141ce0c0f;
          if (ppppuStack_438 == (ulonglong ****)0x0) {
            ppppuVar27 = (ulonglong ****)0x0;
          }
          else {
            LOCK();
            *(int *)((longlong)ppppuStack_438 + 0xc) = *(int *)((longlong)ppppuStack_438 + 0xc) + 1;
            UNLOCK();
            ppppuVar27 = ppppuStack_440;
          }
          ppppuStack_80 = (ulonglong ****)CONCAT44(uStack_3ac,uStack_3b0);
          ppppuStack_88 = ppppuStack_438;
          if (ppppuStack_80 == (ulonglong ****)0x0) {
            ppppuStack_90 = (ulonglong ****)0x0;
          }
          else {
            ppppuStack_90 = (ulonglong ****)CONCAT44(uStack_3b4,uStack_3b8);
            LOCK();
            *(int *)((longlong)ppppuStack_80 + 0xc) = *(int *)((longlong)ppppuStack_80 + 0xc) + 1;
            UNLOCK();
          }
          ppppuVar14 = (ulonglong ****)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x1b8);
          if (ppppuVar14 == (ulonglong ****)0x0) goto LAB_141ce0c15;
LAB_141cdeb66:
          ppppuVar26 = ppppuStack_80;
          if (ppppuStack_310 == (ulonglong ****)0x0) {
            ppppuStack_150 = (ulonglong ****)0x0;
          }
          else {
            LOCK();
            *(int *)(ppppuStack_310 + 1) = *(int *)(ppppuStack_310 + 1) + 1;
            UNLOCK();
            ppppuStack_150 = ppppuStack_310;
          }
          ppppuStack_158 = ppppuStack_318;
          ppppuStack_148 = ppppuStack_308;
          ppppuStack_78 = ppppuVar14;
          if (ppppuStack_318 != (ulonglong ****)0x0) {
            if (*(char *)ppppuStack_318 == '\0') goto LAB_141ce0c0f;
            if (pppuStack_330 == (ulonglong ***)0x0) {
              pppuStack_2e0 = (ulonglong ***)0x0;
            }
            else {
              LOCK();
              *(int *)(pppuStack_330 + 1) = *(int *)(pppuStack_330 + 1) + 1;
              UNLOCK();
              pppuStack_2e0 = pppuStack_330;
            }
            pppuStack_2e8 = pppuStack_338;
            if (pppuStack_338 == (ulonglong ***)0x0) goto LAB_141ce0c0f;
            if (ppppuStack_88 == (ulonglong ****)0x0) {
              ppppuVar22 = (ulonglong ****)0x0;
            }
            else {
              LOCK();
              *(int *)((longlong)ppppuStack_88 + 0xc) = *(int *)((longlong)ppppuStack_88 + 0xc) + 1;
              UNLOCK();
              ppppuVar22 = ppppuVar27;
            }
            ppppuVar14 = ppppuStack_78;
            if (ppppuVar26 == (ulonglong ****)0x0) {
              ppppuStack_90 = (ulonglong ****)0x0;
            }
            else {
              LOCK();
              piVar2 = (int *)((longlong)ppppuVar26 + 0xc);
              *piVar2 = *piVar2 + 1;
              UNLOCK();
            }
            ppppuStack_78[2] = (ulonglong ***)0x0;
            ppppuVar14[3] = (ulonglong ***)0x0;
            *ppppuVar14 = (ulonglong ***)0x0;
            ppppuVar14[1] = (ulonglong ***)0x0;
            ppppuVar27 = ppppuStack_78;
            ppppuVar14 = (ulonglong ****)ppppuVar21[0x97];
            if (ppppuVar21[0x98] < (ulonglong ***)0x10) {
              ppppuVar26 = ppppuVar21 + 0x95;
            }
            else {
              ppppuVar26 = (ulonglong ****)ppppuVar21[0x95];
            }
            if ((longlong)ppppuVar14 < 0) {
LAB_141ce0d2f:
              ppppuVar26 = (ulonglong ****)(puVar19 + 1);
              FUN_140075720();
LAB_141ce0d35:
              FUN_14e939160(&DAT_1528d1418);
              if (_DAT_1528d1418 == -1) {
                FUN_140498220(&DAT_1528d1290);
                FUN_14e935bf0(FUN_140498cb0);
                FUN_14e939220(&DAT_1528d1418);
              }
LAB_141cdfdc4:
              ppppuStack_c0 = ppppuVar14;
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&DAT_1528d1290);
              ppppuVar27 = uStack_290;
              ppppuVar14 = uStack_298;
              if (uStack_290 != (ulonglong ****)0x0) {
                LOCK();
                ppppuVar22 = uStack_290 + 1;
                *(int *)ppppuVar22 = *(int *)ppppuVar22 + -1;
                UNLOCK();
                if (*(int *)ppppuVar22 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_290);
                  LOCK();
                  piVar2 = (int *)((longlong)ppppuVar27 + 0xc);
                  *piVar2 = *piVar2 + -1;
                  UNLOCK();
                  if (*piVar2 == 0) {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar27);
                  }
                }
              }
              func_0x00014e943628(&DAT_1528c2c20);
              LOCK();
              _DAT_1528c2c80 = _DAT_1528c2c80 + 1;
              UNLOCK();
              func_0x00014e94364c(&DAT_1528c2c20);
              ppppuStack_80 = ppppuVar26;
              if ((_DAT_1528c2c88 == (ulonglong ****)0x0) || (*(char *)_DAT_1528c2c88 != '\x01')) {
                ppppuStack_158 = (ulonglong ****)0x0;
                ppppuStack_150 = (ulonglong ****)((ulonglong)ppppuStack_150._1_7_ << 8);
                ppppuStack_148 = (ulonglong ****)0x0;
                ppppuStack_140 = (ulonglong ****)0x0;
                pppuStack_138 = (ulonglong ***)0x0;
                FUN_1403b1f00(&DAT_1528c2c20);
                ppppuStack_c8 = (ulonglong ****)0x0;
              }
              else {
                if (_DAT_1528c2c90 == (ulonglong ****)0x0) {
                  ppppuStack_140 = (ulonglong ****)0x0;
                }
                else {
                  LOCK();
                  *(int *)(_DAT_1528c2c90 + 1) = *(int *)(_DAT_1528c2c90 + 1) + 1;
                  UNLOCK();
                  ppppuStack_140 = _DAT_1528c2c90;
                }
                ppppuStack_158 = (ulonglong ****)&DAT_1528c2c20;
                ppppuStack_150 = (ulonglong ****)CONCAT71(ppppuStack_150._1_7_,1);
                pppuStack_138 = _DAT_1528c2c98;
                pppuStack_2e8 = (ulonglong ***)0x0;
                pppuStack_2e0 = (ulonglong ***)0x0;
                ppuStack_2d8 = (ulonglong **)0x0;
                uStack_2d0 = 0xf;
                ppppuStack_148 = _DAT_1528c2c88;
                ppppuStack_c8 = ppppuStack_140;
                if ((_DAT_1528c2c88 != (ulonglong ****)0x0) && (*(char *)_DAT_1528c2c88 == '\x01'))
                {
                  if ((_DAT_1528c2c98[0x33] != (ulonglong **)0x0) &&
                     (*(char *)_DAT_1528c2c98[0x33] == '\0')) {
                    _DAT_00000000 = 0xdeadc0de;
                  }
                  ppuVar15 = _DAT_1528c2c98[0x35];
                  pppuVar17 = _DAT_1528c2c98 + 0x3a;
                  if (&pppuStack_2e8 != (ulonglong ****)pppuVar17) {
                    ppuVar5 = _DAT_1528c2c98[0x3c];
                    if ((ulonglong **)0xf < _DAT_1528c2c98[0x3d]) {
                      pppuVar17 = (ulonglong ***)_DAT_1528c2c98[0x3a];
                    }
                    if (ppuVar5 < (ulonglong **)0x10) {
                      ppuStack_2d8 = ppuVar5;
                      memmove(&pppuStack_2e8,pppuVar17,ppuVar5);
                      *(undefined1 *)((longlong)&pppuStack_2e8 + (longlong)ppuVar5) = 0;
                    }
                    else {
                      FUN_14009d6d0(&pppuStack_2e8,ppuVar5);
                    }
                  }
                  goto LAB_141cdfeea;
                }
              }
              uStack_2d0 = 0xf;
              ppuStack_2d8 = (ulonglong **)0x0;
              pppuStack_2e0 = (ulonglong ***)0x0;
              pppuStack_2e8 = (ulonglong ***)0x0;
              ppuVar15 = (ulonglong **)0x0;
LAB_141cdfeea:
              ppppuVar27 = ppppuVar14 + 5;
              FUN_1404a7e40(&uStack_298,ppppuVar27);
              FUN_1404a8690(ppppuVar14,&pppuStack_278);
              FUN_1404a8530(&uStack_258,ppppuVar27);
              if ((*ppppuStack_90 != (ulonglong ***)0x0) && (*(char *)*ppppuStack_90 == '\0')) {
                _DAT_00000000 = 0xdeadc0de;
              }
              ppppuStack_380 = (ulonglong ****)((ulonglong)ppppuStack_380 & 0xffffffffffffff00);
              ppppuStack_428 = (ulonglong ****)0x0;
              ppppuStack_420 = (ulonglong ****)0x0;
              uStack_418 = 0;
              FUN_1426fde00(auStack_238,&ppppuStack_428,&pppuStack_2e8,&pppuStack_3a0,
                            ppppuStack_78[0xc],ppuVar15);
              ppppuVar28 = &ppppuStack_228;
              if (ppppuStack_3f8 == (ulonglong ****)0x0) {
                uStack_220 = 0;
                ppppuStack_218 = (ulonglong ****)0x7;
                ppppuStack_210 = (ulonglong ****)0xf;
                ppppuStack_228 =
                     (undefined8 ****)
                     (ulonglong)
                     CONCAT34(s_Invalid_SizeUnknown_14f580218._16_3_,
                              s_Invalid_SizeUnknown_14f580218._12_4_);
                goto LAB_141ce01bd;
              }
              uVar12 = FUN_141cbd1c0();
              if (3 < uVar12) {
                ppppuStack_228 = (undefined8 ****)0x0;
                uStack_220 = 0;
                ppppuVar27 = (ulonglong ****)0xf;
                ppppuVar26 = (ulonglong ****)0x14f580224;
                ppppuVar14 = (ulonglong ****)0x7;
                goto LAB_141ce019e;
              }
              ppppuStack_90 = *(ulonglong *****)(&UNK_14f10fbb8 + (ulonglong)uVar12 * 8);
              ppppuVar14 = (ulonglong ****)strlen();
              ppppuStack_228 = (undefined8 ****)0x0;
              uStack_220 = 0;
              if (-1 < (longlong)ppppuVar14) {
                ppppuVar27 = (ulonglong ****)0xf;
                if (ppppuVar14 < &DAT_00000010) goto LAB_141ce0197;
                ppppuVar26 = (ulonglong ****)((ulonglong)ppppuVar14 | 0xf);
                ppppuVar27 = (ulonglong ****)0x16;
                if ((ulonglong ****)0x16 < ppppuVar26) {
                  ppppuVar27 = ppppuVar26;
                }
                if (ppppuVar26 < (ulonglong ****)0xfff) {
                  ppppuVar28 = (undefined8 ****)
                               (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                         (PTR_DAT_15233e1a8,(char *)((longlong)ppppuVar27 + 1));
                  if (ppppuVar28 != (undefined8 ****)0x0) goto LAB_141ce0190;
                  FUN_1409bc760((char *)((longlong)ppppuVar27 + 1));
                  ppppuVar28 = (undefined8 ****)0x0;
                  goto LAB_141ce0190;
                }
                unaff_R13 = (undefined8 ***)
                            (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                      (PTR_DAT_15233e1a8,ppppuVar27 + 5);
                if (unaff_R13 == (undefined8 ***)0x0) goto LAB_141ce0cb2;
                while( true ) {
                  ppppuVar28 = (undefined8 ****)((longlong)unaff_R13 + 0x27U & 0xffffffffffffffe0);
                  ppppuVar28[-1] = unaff_R13;
LAB_141ce0190:
                  ppppuStack_228 = ppppuVar28;
LAB_141ce0197:
                  ppppuVar26 = ppppuStack_90;
LAB_141ce019e:
                  ppppuStack_218 = ppppuVar14;
                  ppppuStack_210 = ppppuVar27;
                  memcpy(ppppuVar28,ppppuVar26,ppppuVar14);
                  *(char *)((longlong)ppppuVar28 + (longlong)ppppuVar14) = '\0';
LAB_141ce01bd:
                  FUN_140075c10(&ppppuStack_428);
                  ppppuVar27 = ppppuStack_78;
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                            (ppppuStack_78[8],&ppppuStack_458,ppppuStack_78,&uStack_298);
                  ppppuVar14 = ppppuStack_80;
                  FUN_140cf1c80(&uStack_298);
                  if (0xf < uStack_2d0) {
                    uVar18 = uStack_2d0 + 1;
                    pppuVar17 = pppuStack_2e8;
                    if (0xfff < uVar18) {
                      pppuVar17 = (ulonglong ***)pppuStack_2e8[-1];
                      if (0x1f < (ulonglong)((longlong)pppuStack_2e8 + (-8 - (longlong)pppuVar17)))
                      goto LAB_141ce0cf5;
                      uVar18 = uStack_2d0 + 0x28;
                    }
                    thunk_FUN_140392840(pppuVar17,uVar18);
                  }
                  ppppuVar26 = ppppuStack_c8;
                  ppppuStack_148 = (ulonglong ****)0x0;
                  ppppuStack_140 = (ulonglong ****)0x0;
                  if (ppppuStack_c8 != (ulonglong ****)0x0) {
                    LOCK();
                    ppppuVar22 = ppppuStack_c8 + 1;
                    *(int *)ppppuVar22 = *(int *)ppppuVar22 + -1;
                    UNLOCK();
                    if (*(int *)ppppuVar22 == 0) {
                      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_c8);
                      LOCK();
                      piVar2 = (int *)((longlong)ppppuVar26 + 0xc);
                      *piVar2 = *piVar2 + -1;
                      UNLOCK();
                      if (*piVar2 == 0) {
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar26);
                      }
                    }
                    ppppuVar26 = ppppuStack_140;
                    pppuStack_138 = (ulonglong ***)0x0;
                    if (ppppuStack_140 != (ulonglong ****)0x0) {
                      LOCK();
                      ppppuVar22 = ppppuStack_140 + 1;
                      *(int *)ppppuVar22 = *(int *)ppppuVar22 + -1;
                      UNLOCK();
                      if (*(int *)ppppuVar22 == 0) {
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_140);
                        LOCK();
                        piVar2 = (int *)((longlong)ppppuVar26 + 0xc);
                        *piVar2 = *piVar2 + -1;
                        UNLOCK();
                        if (*piVar2 == 0) {
                          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar26);
                        }
                      }
                    }
                  }
                  if ((char)ppppuStack_150 == '\x01') {
                    FUN_1403b1f00(ppppuStack_158);
                  }
                  ppppuVar26 = ppppuStack_3f0;
                  if (ppppuStack_3f0 != (ulonglong ****)0x0) {
                    LOCK();
                    ppppuVar22 = ppppuStack_3f0 + 1;
                    *(int *)ppppuVar22 = *(int *)ppppuVar22 + -1;
                    UNLOCK();
                    if (*(int *)ppppuVar22 == 0) {
                      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_3f0);
                      LOCK();
                      piVar2 = (int *)((longlong)ppppuVar26 + 0xc);
                      *piVar2 = *piVar2 + -1;
                      UNLOCK();
                      if (*piVar2 == 0) {
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar26);
                      }
                    }
                  }
                  ppppuVar26 = ppppuStack_88;
                  ppppuStack_2f0 = ppppuStack_450;
                  ppppuStack_2f8 = ppppuStack_458;
                  ppppuStack_3e8 = ppppuVar27;
                  uStack_3e0 = SUB84(unaff_R14,0);
                  if (ppppuVar14 == (ulonglong ****)0x0) {
                    ppppuStack_380 = (ulonglong ****)0x0;
                    ppppuStack_388 = ppppuStack_c0;
                  }
                  else {
                    LOCK();
                    ppppuVar14 = ppppuVar14 + 1;
                    *(int *)ppppuVar14 = *(int *)ppppuVar14 + 1;
                    UNLOCK();
                    ppppuStack_380 = ppppuStack_2a0;
                    ppppuStack_388 = ppppuStack_2a8;
                  }
                  if (pppuStack_340 == (ulonglong ***)0x0) {
                    pppuStack_370 = (ulonglong ***)0x0;
                  }
                  else {
                    LOCK();
                    *(int *)(pppuStack_340 + 1) = *(int *)(pppuStack_340 + 1) + 1;
                    UNLOCK();
                    pppuStack_370 = pppuStack_340;
                  }
                  pppuStack_2e8 = (ulonglong ***)0x14f826aac;
                  pppuStack_2e0 = (ulonglong ***)0x71;
                  ppuStack_2d8 = (ulonglong **)0x14f577c4d;
                  uStack_2d0 = 0x53;
                  uStack_2c8 = _DAT_14f0af770;
                  uStack_2c0 = _UNK_14f0af778;
                  uStack_2b8 = 0;
                  uStack_2b0 = 0;
                  ppppuStack_458 = (ulonglong ****)0x0;
                  ppppuStack_450 = (ulonglong ****)0x0;
                  ppppuStack_420 = (ulonglong ****)CONCAT44(ppppuStack_420._4_4_,uStack_3e0);
                  ppppuStack_428 = ppppuVar27;
                  uStack_3c8 = 0;
                  lStack_3c0 = 0;
                  uStack_3d8 = 0;
                  lStack_3d0 = 0;
                  pppuStack_3a0 = (ulonglong ***)&UNK_14f110550;
                  ppppuStack_398 = ppppuVar27;
                  uStack_418 = 0;
                  lStack_410 = 0;
                  pppuStack_378 = pppuStack_348;
                  uStack_408 = 0;
                  lStack_400 = 0;
                  ppppuStack_358 = (ulonglong ****)0x0;
                  uStack_350 = (ulonglong ****)0x0;
                  uStack_390 = uStack_3e0;
                  ppppuVar14 = (ulonglong ****)
                               (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                         (PTR_DAT_15233e1a8,0x1e8);
                  if (ppppuVar14 == (ulonglong ****)0x0) {
                    FUN_1409bc760(0x1e8);
                  }
                  ppppuVar14[1] = (ulonglong ***)0x100000001;
                  *ppppuVar14 = (ulonglong ***)&UNK_14effc990;
                  ppppuStack_158 = (ulonglong ****)0x0;
                  ppppuStack_150 = (ulonglong ****)0x0;
                  if (pppuStack_3a0 == (ulonglong ***)0x0) {
                    ppppuStack_158 = (ulonglong ****)0x0;
                  }
                  else {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pppuStack_3a0,&ppppuStack_158);
                    ppppuStack_158 = (ulonglong ****)pppuStack_3a0;
                  }
                  pppuStack_3a0 = (ulonglong ***)0x0;
                  ppppuVar27 = ppppuVar14 + 2;
                  ppppuStack_80 = ppppuVar14;
                  FUN_14076b600(ppppuVar27,ppppuVar26,&pppuStack_2e8,1);
                  uStack_298 = (ulonglong ****)0x0;
                  uStack_290 = (ulonglong ****)0x0;
                  if (ppppuStack_158 == (ulonglong ****)0x0) {
                    uStack_298 = (ulonglong ****)0x0;
                  }
                  else {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&ppppuStack_158,&uStack_298);
                    uStack_298 = ppppuStack_158;
                  }
                  ppppuVar14 = ppppuStack_80;
                  ppppuStack_158 = (ulonglong ****)0x0;
                  ppppuStack_80[0x15] = (ulonglong ***)0x0;
                  ppppuStack_80[0x16] = (ulonglong ***)0x0;
                  ppppuStack_80[0x14] = (ulonglong ***)&UNK_14efcd320;
                  ppppuStack_80[0x17] = (ulonglong ***)&UNK_14f0a25a0;
                  ppppuStack_80[0x18] = (ulonglong ***)0x0;
                  ppppuStack_80[0x19] = (ulonglong ***)0x0;
                  if (uStack_298 == (ulonglong ****)0x0) {
                    pppuVar17 = (ulonglong ***)0x0;
                  }
                  else {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&uStack_298,ppppuStack_80 + 0x18)
                    ;
                    pppuVar17 = (ulonglong ***)uStack_298;
                  }
                  uStack_298 = (ulonglong ****)0x0;
                  ppppuVar14[0x18] = pppuVar17;
                  ppppuVar14[0x20] = (ulonglong ***)0x1;
                  ppppuVar14[0x21] = (ulonglong ***)0x0;
                  ppppuVar14[0x22] = (ulonglong ***)0x0;
                  ppppuVar14[0x23] = (ulonglong ***)0x0;
                  ppppuVar14[0x24] = (ulonglong ***)0xf;
                  ppppuVar14[0x25] = (ulonglong ***)0x0;
                  ppppuVar14[0x26] = (ulonglong ***)0x0;
                  *(char *)(ppppuVar14 + 0x27) = '\x01';
                  *(char *)(ppppuVar14 + 0x2a) = '\0';
                  ppppuVar14[2] = (ulonglong ***)&UNK_14f0b12c0;
                  ppppuVar14[0x14] = (ulonglong ***)&UNK_14f0b12f0;
                  ppppuVar14[0x17] = (ulonglong ***)&UNK_14f0b1310;
                  *(undefined4 *)(ppppuVar14 + 0x2b) = 0;
                  ppppuVar14[0x2c] = (ulonglong ***)0x0;
                  ppppuVar14[0x2d] = (ulonglong ***)0x0;
                  ppppuVar14[0x2e] = (ulonglong ***)0x0;
                  ppppuVar14[0x2f] = (ulonglong ***)0x0;
                  ppppuVar14[0x30] = (ulonglong ***)0x0;
                  ppppuVar14[0x31] = (ulonglong ***)0x0;
                  ppppuVar14[0x32] = (ulonglong ***)0x0;
                  ppppuVar14[0x33] = (ulonglong ***)0x0;
                  ppppuVar14[0x34] = (ulonglong ***)0x0;
                  _Mtx_init_in_situ(ppppuVar14 + 0x2b,2);
                  *(undefined4 *)(ppppuVar14 + 0x35) = 1;
                  ppppuVar14[0x36] = (ulonglong ***)0x0;
                  ppppuVar14[0x37] = (ulonglong ***)0x0;
                  pcVar3 = (char *)((longlong)ppppuVar14 + 0x1b9);
                  pcVar3[0] = '\0';
                  pcVar3[1] = '\0';
                  pcVar3[2] = '\0';
                  pcVar3[3] = '\0';
                  pcVar3[4] = '\0';
                  pcVar3[5] = '\0';
                  pcVar3[6] = '\0';
                  pcVar3[7] = '\0';
                  pcVar3 = (char *)((longlong)ppppuVar14 + 0x1c1);
                  pcVar3[0] = '\0';
                  pcVar3[1] = '\0';
                  pcVar3[2] = '\0';
                  pcVar3[3] = '\0';
                  pcVar3[4] = '\0';
                  pcVar3[5] = '\0';
                  pcVar3[6] = '\0';
                  pcVar3[7] = '\0';
                  ppppuVar14[0x3a] = (ulonglong ***)0x0;
                  ppppuVar14[0x3b] = (ulonglong ***)0x0;
                  ppppuVar14[0x3c] = (ulonglong ***)0x0;
                  if (ppppuVar14[0x18] == (ulonglong ***)0x0) {
                    _DAT_00000000 = 0xdeadc0de;
                  }
                  if (ppppuStack_158 != (ulonglong ****)0x0) {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&ppppuStack_158);
                  }
                  ppppuStack_a0 = ppppuVar14;
                  ppppuStack_a8 = ppppuVar27;
                  if ((ppppuVar14[0x16] == (ulonglong ***)0x0) ||
                     (*(int *)(ppppuVar14[0x16] + 1) == 0)) {
                    LOCK();
                    *(int *)(ppppuVar14 + 1) = *(int *)(ppppuVar14 + 1) + 1;
                    UNLOCK();
                    if (ppppuVar14 == (ulonglong ****)0x0) {
                      ppppuVar27 = (ulonglong ****)0x0;
                    }
                    else {
                      ppppuVar27 = ppppuVar14 + 0x14;
                      LOCK();
                      *(int *)((longlong)ppppuVar14 + 0xc) =
                           *(int *)((longlong)ppppuVar14 + 0xc) + 1;
                      UNLOCK();
                    }
                    ppppuVar14[0x15] = (ulonglong ***)ppppuVar27;
                    pppuVar17 = ppppuVar14[0x16];
                    ppppuVar14[0x16] = (ulonglong ***)ppppuVar14;
                    if (pppuVar17 != (ulonglong ***)0x0) {
                      LOCK();
                      piVar2 = (int *)((longlong)pppuVar17 + 0xc);
                      *piVar2 = *piVar2 + -1;
                      UNLOCK();
                      if (*piVar2 == 0) {
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
                      }
                    }
                    if (ppppuVar14 != (ulonglong ****)0x0) {
                      LOCK();
                      ppppuVar27 = ppppuVar14 + 1;
                      *(int *)ppppuVar27 = *(int *)ppppuVar27 + -1;
                      UNLOCK();
                      if (*(int *)ppppuVar27 == 0) {
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                        LOCK();
                        piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
                        *piVar2 = *piVar2 + -1;
                        UNLOCK();
                        if (*piVar2 == 0) {
                          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                        }
                      }
                    }
                  }
                  if (ppppuStack_a0 == (ulonglong ****)0x0) {
                    ppppuStack_150 = (ulonglong ****)0x0;
                  }
                  else {
                    LOCK();
                    *(int *)(ppppuStack_a0 + 1) = *(int *)(ppppuStack_a0 + 1) + 1;
                    UNLOCK();
                    ppppuStack_150 = ppppuStack_a0;
                  }
                  ppppuStack_158 = ppppuStack_a8;
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar26,&ppppuStack_158);
                  ppppuVar14 = ppppuStack_a8;
                  ppppuVar27 = ppppuStack_2f8;
                  if (ppppuStack_2f8 == (ulonglong ****)0x0) goto LAB_141ce09a1;
                  FUN_140cf66e0(ppppuStack_a8,0,0,0);
                  ppppuVar26 = ppppuStack_2f0;
                  ppppuStack_2f8 = (ulonglong ****)0x0;
                  ppppuStack_2f0 = (ulonglong ****)0x0;
                  ppppuStack_b8 = ppppuVar27;
                  ppppuStack_b0 = ppppuVar26;
                  iVar11 = _Mtx_lock(ppppuVar14 + 0x29);
                  if (iVar11 != 0) break;
                  if (*(int *)((longlong)ppppuVar14 + 0x194) == 0x7fffffff) goto LAB_141ce0d83;
                  *(char *)(ppppuVar14 + 0x37) = '\0';
                  if (ppppuVar26 == (ulonglong ****)0x0) {
                    ppppuVar26 = (ulonglong ****)0x0;
                  }
                  else {
                    LOCK();
                    *(int *)(ppppuVar26 + 1) = *(int *)(ppppuVar26 + 1) + 1;
                    UNLOCK();
                    ppppuVar26 = ppppuStack_b0;
                    ppppuVar27 = ppppuStack_b8;
                  }
                  unaff_R13 = (undefined8 ***)(puVar19 + 1);
                  ppppuVar14[0x38] = (ulonglong ***)ppppuVar27;
                  ppppuVar27 = (ulonglong ****)ppppuVar14[0x39];
                  ppppuVar14[0x39] = (ulonglong ***)ppppuVar26;
                  if (ppppuVar27 != (ulonglong ****)0x0) {
                    LOCK();
                    ppppuVar26 = ppppuVar27 + 1;
                    *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
                    UNLOCK();
                    if (*(int *)ppppuVar26 == 0) {
                      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar27);
                      LOCK();
                      piVar2 = (int *)((longlong)ppppuVar27 + 0xc);
                      *piVar2 = *piVar2 + -1;
                      UNLOCK();
                      if (*piVar2 == 0) {
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar27);
                      }
                    }
                  }
                  _Mtx_unlock(ppppuVar14 + 0x29);
                  pppuVar17 = ppppuVar14[0x14];
                  if (pppuVar17 != (ulonglong ***)0x0) {
                    iVar11 = *(int *)(pppuVar17 + 1);
                    while (iVar11 != 0) {
                      LOCK();
                      iVar4 = *(int *)(pppuVar17 + 1);
                      bVar29 = iVar11 == iVar4;
                      if (bVar29) {
                        *(int *)(pppuVar17 + 1) = iVar11 + 1;
                      }
                      else {
                        iVar11 = iVar4;
                      }
                      UNLOCK();
                      if (bVar29) {
                        ppppuVar26 = (ulonglong ****)ppppuVar14[0x14];
                        ppppuVar27 = (ulonglong ****)(ppppuVar14[0x13] + -0x12);
                        if (ppppuVar14[0x13] == (ulonglong ***)0x0) {
                          ppppuVar27 = (ulonglong ****)0x0;
                        }
                        if (ppppuVar26 == (ulonglong ****)0x0) {
                          ppppuVar27 = (ulonglong ****)0x0;
                        }
                        else {
                          LOCK();
                          *(int *)((longlong)ppppuVar26 + 0xc) =
                               *(int *)((longlong)ppppuVar26 + 0xc) + 1;
                          UNLOCK();
                          LOCK();
                          ppppuVar14 = ppppuVar26 + 1;
                          *(int *)ppppuVar14 = *(int *)ppppuVar14 + -1;
                          UNLOCK();
                          if (*(int *)ppppuVar14 == 0) {
                            piVar2 = (int *)((longlong)ppppuVar26 + 0xc);
                            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar26);
                            LOCK();
                            *piVar2 = *piVar2 + -1;
                            UNLOCK();
                            if (*piVar2 == 0) {
                              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar26);
                            }
                          }
                        }
                        uStack_298 = (ulonglong ****)&UNK_14f110520;
                        uStack_260 = &uStack_298;
                        uStack_290 = ppppuVar27;
                        ppppuStack_288 = ppppuVar26;
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
                        ppppuVar14 = ppppuStack_b0;
                        if (ppppuStack_b0 != (ulonglong ****)0x0) {
                          LOCK();
                          ppppuVar27 = ppppuStack_b0 + 1;
                          *(int *)ppppuVar27 = *(int *)ppppuVar27 + -1;
                          UNLOCK();
                          if (*(int *)ppppuVar27 == 0) {
                            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_b0);
                            LOCK();
                            piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
                            *piVar2 = *piVar2 + -1;
                            UNLOCK();
                            if (*piVar2 == 0) {
                              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                            }
                          }
                        }
                        goto LAB_141ce09a1;
                      }
                    }
                  }
LAB_141ce0cac:
                  FUN_1400a4710();
LAB_141ce0cb2:
                  FUN_1409bc760(ppppuVar27 + 5);
                }
                __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141ce0d83:
                pcVar3 = (char *)((longlong)ppppuVar14 + 0x194);
                pcVar3[0] = -2;
                pcVar3[1] = -1;
                pcVar3[2] = -1;
                pcVar3[3] = '\x7f';
                __Throw_Cpp_error_std__YAXH_Z(6);
              }
              FUN_140075720();
              pcVar6 = (code *)swi(3);
              puVar19 = (undefined8 *)(*pcVar6)();
              return puVar19;
            }
            ppppuStack_c8 = ppppuVar22;
            if (ppppuVar14 < (ulonglong ****)0x10) {
              ppppuStack_78[2] = (ulonglong ***)ppppuVar14;
              ppppuVar27[3] = (ulonglong ***)0xf;
              pppuVar17 = ppppuVar26[1];
              *ppppuVar27 = *ppppuVar26;
              ppppuVar27[1] = pppuVar17;
            }
            else {
              pppuVar25 = (ulonglong ***)((ulonglong)ppppuVar14 | 0xf);
              pppuVar17 = (ulonglong ***)0x16;
              if ((ulonglong ***)0x16 < pppuVar25) {
                pppuVar17 = pppuVar25;
              }
              ppppuStack_c0 = ppppuVar26;
              if (pppuVar25 < (ulonglong ***)0xfff) {
                pppuStack_360 = (ulonglong ***)((longlong)pppuVar17 + 1);
                pppuVar25 = (ulonglong ***)(*(code *)PTR__guard_dispatch_icall_14f99ff70)();
                if (pppuVar25 == (ulonglong ***)0x0) {
                  FUN_1409bc760(pppuStack_360);
                  pppuVar25 = (ulonglong ***)0x0;
                }
              }
              else {
                pppuStack_360 = pppuVar17 + 5;
                ppuVar15 = (ulonglong **)(*(code *)PTR__guard_dispatch_icall_14f99ff70)();
                if (ppuVar15 == (ulonglong **)0x0) {
                  FUN_1409bc760(pppuStack_360);
                }
                pppuVar25 = (ulonglong ***)((longlong)ppuVar15 + 0x27U & 0xffffffffffffffe0);
                pppuVar25[-1] = ppuVar15;
              }
              ppppuVar27 = ppppuStack_78;
              *ppppuStack_78 = pppuVar25;
              ppppuVar27[2] = (ulonglong ***)ppppuVar14;
              ppppuVar27[3] = pppuVar17;
              ppppuVar14 = (ulonglong ****)((longlong)ppppuVar14 + 1);
              memcpy(pppuVar25,ppppuStack_c0,ppppuVar14);
            }
            ppppuVar27[4] = (ulonglong ***)0x0;
            ppppuVar27[5] = (ulonglong ***)0x0;
            if (ppppuStack_80 != (ulonglong ****)0x0) {
              ppppuVar27[4] = (ulonglong ***)ppppuStack_90;
              ppppuVar27[5] = (ulonglong ***)ppppuStack_80;
              LOCK();
              *(int *)((longlong)ppppuStack_80 + 0xc) = *(int *)((longlong)ppppuStack_80 + 0xc) + 1;
              UNLOCK();
            }
            ppppuVar27[6] = (ulonglong ***)0x0;
            ppppuVar27[7] = (ulonglong ***)0x0;
            if (ppppuStack_88 != (ulonglong ****)0x0) {
              ppppuVar27[6] = (ulonglong ***)ppppuStack_c8;
              ppppuVar27[7] = (ulonglong ***)ppppuStack_88;
              LOCK();
              *(int *)((longlong)ppppuStack_88 + 0xc) = *(int *)((longlong)ppppuStack_88 + 0xc) + 1;
              UNLOCK();
            }
            ppppuVar26 = ppppuStack_78;
            ppppuVar27[8] = (ulonglong ***)0x0;
            ppppuVar27[9] = (ulonglong ***)0x0;
            if (pppuStack_2e0 == (ulonglong ***)0x0) {
              pppuVar17 = (ulonglong ***)0x0;
            }
            else {
              LOCK();
              *(int *)(pppuStack_2e0 + 1) = *(int *)(pppuStack_2e0 + 1) + 1;
              UNLOCK();
              pppuVar17 = pppuStack_2e0;
            }
            ppppuStack_78[8] = pppuStack_2e8;
            ppppuVar26[9] = pppuVar17;
            if (pppuStack_2e8 == (ulonglong ***)0x0) goto LAB_141ce0c0f;
            ppppuVar26[10] = (ulonglong ***)0x0;
            ppppuVar26[0xb] = (ulonglong ***)0x0;
            ppppuVar22 = ppppuStack_78;
            ppppuVar26 = ppppuStack_158;
            if (ppppuStack_150 == (ulonglong ****)0x0) {
              ppppuVar16 = (ulonglong ****)0x0;
            }
            else {
              LOCK();
              *(int *)(ppppuStack_150 + 1) = *(int *)(ppppuStack_150 + 1) + 1;
              UNLOCK();
              ppppuVar16 = ppppuStack_150;
            }
            ppppuStack_78[10] = (ulonglong ***)ppppuStack_158;
            ppppuVar22[0xb] = (ulonglong ***)ppppuVar16;
            ppppuVar22[0xc] = (ulonglong ***)ppppuStack_148;
            if (ppppuVar26 == (ulonglong ****)0x0) goto LAB_141ce0c0f;
            if (*(char *)ppppuVar26 == '\0') goto LAB_141ce0c0f;
            ppppuStack_c8 = ppppuStack_78 + 8;
            ppppuStack_90 = ppppuStack_78 + 10;
            ppppuStack_288 = (ulonglong ****)0x0;
            ppppuStack_280 = (ulonglong ****)0x0;
            uStack_298 = (ulonglong ****)0x0;
            uStack_290 = (ulonglong ****)0x0;
            ppppuVar14 = (ulonglong ****)
                         (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
            if (ppppuVar14 == (ulonglong ****)0x0) {
              FUN_1409bc760(0x20);
            }
            uVar9 = s_PlayFabLinkingHandler_14f56bdda._12_4_;
            uVar8 = s_PlayFabLinkingHandler_14f56bdda._8_4_;
            uVar20 = s_PlayFabLinkingHandler_14f56bdda._4_4_;
            ppppuStack_288 = (ulonglong ****)0x15;
            ppppuStack_280 = (ulonglong ****)0x1f;
            *(undefined4 *)ppppuVar14 = s_PlayFabLinkingHandler_14f56bdda._0_4_;
            *(undefined4 *)((longlong)ppppuVar14 + 4) = uVar20;
            *(undefined4 *)(ppppuVar14 + 1) = uVar8;
            *(undefined4 *)((longlong)ppppuVar14 + 0xc) = uVar9;
            builtin_strncpy((char *)((longlong)ppppuVar14 + 0xd),"gHandler",8);
            *(char *)((longlong)ppppuVar14 + 0x15) = '\0';
            uStack_298 = ppppuVar14;
            if (_DAT_1528d3d68 == (ulonglong ****)0x0) {
              ppppuVar14 = (ulonglong ****)
                           (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
              if (ppppuVar14 == (ulonglong ****)0x0) {
                FUN_1409bc760(0x70);
              }
              pppuStack_3a0 = (ulonglong ***)0x14f6027bd;
              ppppuStack_398 = (ulonglong ****)0xb;
              ppppuStack_c0 = ppppuVar14;
              FUN_1407708a0(ppppuVar14,&pppuStack_3a0,0x3c);
              ppppuVar14 = _DAT_1528d3d68;
              _DAT_1528d3d68 = ppppuStack_c0;
              if (ppppuVar14 != (ulonglong ****)0x0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14,1);
              }
            }
            if (_DAT_1528d3d70 == (char *)0x0) {
              _DAT_00000000 = 0xdeadc0de;
            }
            ppppuVar27 = ppppuStack_78 + 0xd;
            if (*_DAT_1528d3d70 == '\0') {
              _DAT_00000000 = 0xdeadc0de;
            }
            FUN_140772400(ppppuVar27,_DAT_1528d3d80,_DAT_1528d3d68,&uStack_298);
            if (ppppuStack_80 != (ulonglong ****)0x0) {
              LOCK();
              piVar2 = (int *)((longlong)ppppuStack_80 + 0xc);
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (*piVar2 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
              }
            }
            if (ppppuStack_88 != (ulonglong ****)0x0) {
              LOCK();
              piVar2 = (int *)((longlong)ppppuStack_88 + 0xc);
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (*piVar2 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
              }
            }
            pppuVar17 = pppuStack_2e0;
            if (pppuStack_2e0 != (ulonglong ***)0x0) {
              LOCK();
              pppuVar25 = pppuStack_2e0 + 1;
              *(int *)pppuVar25 = *(int *)pppuVar25 + -1;
              UNLOCK();
              if (*(int *)pppuVar25 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppuStack_2e0);
                LOCK();
                piVar2 = (int *)((longlong)pppuVar17 + 0xc);
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (*piVar2 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppuVar17);
                }
              }
            }
            ppppuVar14 = ppppuStack_150;
            ppppuStack_158 = (ulonglong ****)0x0;
            ppppuStack_150 = (ulonglong ****)0x0;
            if (ppppuVar14 != (ulonglong ****)0x0) {
              LOCK();
              ppppuVar26 = ppppuVar14 + 1;
              *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
              UNLOCK();
              if (*(int *)ppppuVar26 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                LOCK();
                piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (*piVar2 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                }
              }
              ppppuVar14 = ppppuStack_150;
              ppppuStack_148 = (ulonglong ****)0x0;
              if (ppppuStack_150 != (ulonglong ****)0x0) {
                LOCK();
                ppppuVar26 = ppppuStack_150 + 1;
                *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
                UNLOCK();
                if (*(int *)ppppuVar26 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_150);
                  LOCK();
                  piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
                  *piVar2 = *piVar2 + -1;
                  UNLOCK();
                  if (*piVar2 == 0) {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                  }
                }
              }
            }
            ppppuStack_430 = ppppuStack_78;
            if (ppppuStack_80 != (ulonglong ****)0x0) {
              LOCK();
              piVar2 = (int *)((longlong)ppppuStack_80 + 0xc);
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (*piVar2 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
              }
            }
            if (ppppuStack_88 != (ulonglong ****)0x0) {
              LOCK();
              piVar2 = (int *)((longlong)ppppuStack_88 + 0xc);
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (*piVar2 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
              }
            }
            pppuVar17 = pppuStack_330;
            if (pppuStack_330 != (ulonglong ***)0x0) {
              LOCK();
              pppuVar25 = pppuStack_330 + 1;
              *(int *)pppuVar25 = *(int *)pppuVar25 + -1;
              UNLOCK();
              if (*(int *)pppuVar25 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppuStack_330);
                LOCK();
                piVar2 = (int *)((longlong)pppuVar17 + 0xc);
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (*piVar2 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppuVar17);
                }
              }
            }
            ppppuVar14 = ppppuStack_310;
            ppppuStack_318 = (ulonglong ****)0x0;
            ppppuStack_310 = (ulonglong ****)0x0;
            if (ppppuVar14 != (ulonglong ****)0x0) {
              LOCK();
              ppppuVar26 = ppppuVar14 + 1;
              *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
              UNLOCK();
              if (*(int *)ppppuVar26 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                LOCK();
                piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (*piVar2 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                }
              }
              ppppuVar14 = ppppuStack_310;
              ppppuStack_308 = (ulonglong ****)0x0;
              if (ppppuStack_310 != (ulonglong ****)0x0) {
                LOCK();
                ppppuVar26 = ppppuStack_310 + 1;
                *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
                UNLOCK();
                if (*(int *)ppppuVar26 == 0) {
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_310);
                  LOCK();
                  piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
                  *piVar2 = *piVar2 + -1;
                  UNLOCK();
                  if (*piVar2 == 0) {
                    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
                  }
                }
              }
            }
            ppppuStack_2a8 = (ulonglong ****)0x0;
            ppppuStack_2a0 = (ulonglong ****)0x0;
            pppuVar17 = ppppuStack_78[5];
            if (pppuVar17 != (ulonglong ***)0x0) {
              iVar11 = *(int *)(pppuVar17 + 1);
              do {
                if (iVar11 == 0) goto LAB_141cdf22a;
                LOCK();
                iVar4 = *(int *)(pppuVar17 + 1);
                bVar29 = iVar11 == iVar4;
                if (bVar29) {
                  *(int *)(pppuVar17 + 1) = iVar11 + 1;
                }
                else {
                  iVar11 = iVar4;
                }
                UNLOCK();
              } while (!bVar29);
              ppppuStack_2a8 = (ulonglong ****)ppppuStack_78[4];
              ppppuStack_2a0 = (ulonglong ****)ppppuStack_78[5];
            }
LAB_141cdf22a:
            pppuStack_348 = (ulonglong ***)0x0;
            pppuStack_340 = (ulonglong ***)0x0;
            pppuVar17 = ppppuStack_78[7];
            if (pppuVar17 != (ulonglong ***)0x0) {
              iVar11 = *(int *)(pppuVar17 + 1);
              do {
                if (iVar11 == 0) goto LAB_141cdf27a;
                LOCK();
                iVar4 = *(int *)(pppuVar17 + 1);
                bVar29 = iVar11 == iVar4;
                if (bVar29) {
                  *(int *)(pppuVar17 + 1) = iVar11 + 1;
                }
                else {
                  iVar11 = iVar4;
                }
                UNLOCK();
              } while (!bVar29);
              pppuStack_348 = ppppuStack_78[6];
              pppuStack_340 = ppppuStack_78[7];
            }
LAB_141cdf27a:
            if (ppppuStack_2a8 == (ulonglong ****)0x0) {
              uStack_298 = (ulonglong ****)((ulonglong)uStack_298 & 0xffffffffffff0000);
              uStack_290 = (ulonglong ****)0x0;
              ppppuStack_288 = (ulonglong ****)0x0;
              ppppuStack_280 = (ulonglong ****)0x0;
              pppuStack_278 = (ulonglong ***)0xf;
              uStack_270 = 0;
              uStack_268 = 0;
              uStack_260 = (undefined8 *)0x0;
              uStack_258 = 0xf;
              pppuStack_250 = (ulonglong ***)0x0;
              uStack_248 = 0;
              uStack_240 = 0;
              auStack_238[0] = 0xf;
              auStack_238[1] = 0;
              ppppuStack_228 = (undefined8 ****)0x0;
              uStack_220 = 0;
              ppppuStack_218 = (ulonglong ****)0x0;
              ppppuStack_210 = (ulonglong ****)0x0;
              uStack_208 = 0xf;
              uStack_200 = 0;
              uStack_1f8 = 0;
              uStack_1f0 = 0;
              uStack_1e8 = 0xf;
              uStack_1e0 = 0;
              uStack_1d8 = 0;
              uStack_1d0 = 0;
              uStack_1c8 = 0xf;
              uStack_1c0 = 0;
              uStack_1b8 = 0;
              uStack_1b0 = 0;
              uStack_1a8 = 0xf;
              uStack_1a0 = 0x401;
              uStack_168 = 0;
              FUN_141cf49a0(&ppppuStack_158,&uStack_298);
            }
            else if ((((*(byte *)((longlong)ppppuStack_2a8 + 0x211) & 1) == 0) &&
                     (ppppuStack_2a8[0x3c][0xf] != (ulonglong **)0x0)) ||
                    (cVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(), cVar10 != '\0')) {
              if (((int)unaff_R14 - 7U < 0xfffffffe) || (pppuStack_348 != (ulonglong ***)0x0)) {
                if (ppppuStack_2a0 == (ulonglong ****)0x0) {
                  ppppuVar26 = (ulonglong ****)0x0;
                }
                else {
                  LOCK();
                  *(int *)(ppppuStack_2a0 + 1) = *(int *)(ppppuStack_2a0 + 1) + 1;
                  UNLOCK();
                  ppppuVar26 = ppppuStack_2a0;
                }
                ppppuStack_3f8 = ppppuStack_2a8;
                ppppuVar14 = ppppuStack_2a8;
                ppppuStack_3f0 = ppppuVar26;
                ppppuStack_88 = ppppuVar27;
                if (*(int *)(*(longlong *)
                              ((longlong)ThreadLocalStoragePointer + (ulonglong)__tls_index * 8) + 4
                            ) < _DAT_1528d1418) goto LAB_141ce0d35;
                goto LAB_141cdfdc4;
              }
              uStack_298 = (ulonglong ****)((ulonglong)uStack_298 & 0xffffffffffff0000);
              uStack_290 = (ulonglong ****)0x0;
              ppppuStack_288 = (ulonglong ****)0x0;
              ppppuStack_280 = (ulonglong ****)0x0;
              pppuStack_278 = (ulonglong ***)0xf;
              uStack_270 = 0;
              uStack_268 = 0;
              uStack_260 = (undefined8 *)0x0;
              uStack_258 = 0xf;
              pppuStack_250 = (ulonglong ***)0x0;
              uStack_248 = 0;
              uStack_240 = 0;
              auStack_238[0] = 0xf;
              auStack_238[1] = 0;
              ppppuStack_228 = (undefined8 ****)0x0;
              uStack_220 = 0;
              ppppuStack_218 = (ulonglong ****)0x0;
              ppppuStack_210 = (ulonglong ****)0x0;
              uStack_208 = 0xf;
              uStack_200 = 0;
              uStack_1f8 = 0;
              uStack_1f0 = 0;
              uStack_1e8 = 0xf;
              uStack_1e0 = 0;
              uStack_1d8 = 0;
              uStack_1d0 = 0;
              uStack_1c8 = 0xf;
              uStack_1c0 = 0;
              uStack_1b8 = 0;
              uStack_1b0 = 0;
              uStack_1a8 = 0xf;
              uStack_1a0 = 0x401;
              uStack_168 = 0;
              FUN_141cf49a0(&ppppuStack_158,&uStack_298);
            }
            else {
              uStack_298 = (ulonglong ****)((ulonglong)uStack_298 & 0xffffffffffff0000);
              uStack_290 = (ulonglong ****)0x0;
              ppppuStack_288 = (ulonglong ****)0x0;
              ppppuStack_280 = (ulonglong ****)0x0;
              pppuStack_278 = (ulonglong ***)0xf;
              uStack_270 = 0;
              uStack_268 = 0;
              uStack_260 = (undefined8 *)0x0;
              uStack_258 = 0xf;
              pppuStack_250 = (ulonglong ***)0x0;
              uStack_248 = 0;
              uStack_240 = 0;
              auStack_238[0] = 0xf;
              auStack_238[1] = 0;
              ppppuStack_228 = (undefined8 ****)0x0;
              uStack_220 = 0;
              ppppuStack_218 = (ulonglong ****)0x0;
              ppppuStack_210 = (ulonglong ****)0x0;
              uStack_208 = 0xf;
              uStack_200 = 0;
              uStack_1f8 = 0;
              uStack_1f0 = 0;
              uStack_1e8 = 0xf;
              uStack_1e0 = 0;
              uStack_1d8 = 0;
              uStack_1d0 = 0;
              uStack_1c8 = 0xf;
              uStack_1c0 = 0;
              uStack_1b8 = 0;
              uStack_1b0 = 0;
              uStack_1a8 = 0xf;
              uStack_1a0 = 0x404;
              uStack_168 = 0;
              FUN_141cf49a0(&ppppuStack_158,&uStack_298);
            }
            ppppuStack_328 = ppppuStack_158;
            ppppuStack_320 = ppppuStack_150;
            FUN_141cbbec0(&uStack_298);
            goto LAB_141cdf609;
          }
          goto LAB_141ce0c0f;
        }
        uStack_298 = (ulonglong ****)((ulonglong)uStack_298 & 0xffffffffffff0000);
        uStack_290 = (ulonglong ****)0x0;
        ppppuStack_288 = (ulonglong ****)0x0;
        ppppuStack_280 = (ulonglong ****)0x0;
        pppuStack_278 = (ulonglong ***)0xf;
        uStack_270 = 0;
        uStack_268 = 0;
        uStack_260 = (undefined8 *)0x0;
        uStack_258 = 0xf;
        pppuStack_250 = (ulonglong ***)0x0;
        uStack_248 = 0;
        uStack_240 = 0;
        auStack_238[0] = 0xf;
        auStack_238[1] = 0;
        ppppuStack_228 = (undefined8 ****)0x0;
        uStack_220 = 0;
        ppppuStack_218 = (ulonglong ****)0x0;
        ppppuStack_210 = (ulonglong ****)0x0;
        uStack_208 = 0xf;
        uStack_200 = 0;
        uStack_1f8 = 0;
        uStack_1f0 = 0;
        uStack_1e8 = 0xf;
        uStack_1e0 = 0;
        uStack_1d8 = 0;
        uStack_1d0 = 0;
        uStack_1c8 = 0xf;
        uStack_1c0 = 0;
        uStack_1b8 = 0;
        uStack_1b0 = 0;
        uStack_1a8 = 0xf;
        uStack_1a0 = 0;
        uStack_168 = 0;
        FUN_141cbb980(ppppuVar21,param_1,puVar1,&uStack_298);
        if (ppppuStack_140 < &DAT_00000010) goto LAB_141cde9d3;
        ppppuVar14 = (ulonglong ****)((longlong)ppppuStack_140 + 1);
        ppppuVar21 = ppppuStack_158;
        if ((ulonglong ****)0xfff < ppppuVar14) {
          ppppuVar21 = (ulonglong ****)ppppuStack_158[-1];
          if ((char *)0x1f < (char *)((longlong)ppppuStack_158 + (-8 - (longlong)ppppuVar21)))
          goto LAB_141ce0cf5;
          ppppuVar14 = ppppuStack_140 + 5;
        }
        thunk_FUN_140392840(ppppuVar21,ppppuVar14);
        goto LAB_141cde9d3;
      }
    }
    else {
      __Throw_Cpp_error_std__YAXH_Z(5);
    }
    pcVar3 = (char *)((longlong)ppppuVar21 + 0x3ac);
    pcVar3[0] = -2;
    pcVar3[1] = -1;
    pcVar3[2] = -1;
    pcVar3[3] = '\x7f';
    __Throw_Cpp_error_std__YAXH_Z(6);
    goto LAB_141ce0cf5;
  }
  uStack_298 = (ulonglong ****)0x0;
  uStack_290 = (ulonglong ****)0x0;
  ppppuStack_288 = (ulonglong ****)0x0;
  ppppuStack_280 = (ulonglong ****)0xf;
  ppppuStack_158 = (ulonglong ****)((ulonglong)ppppuStack_158 & 0xffffffff00000000);
  ppppuStack_150 = (ulonglong ****)&UNK_14f112f10;
  FUN_140cdfab0(ppppuVar21,param_1,uVar12,puVar19 + 1,&ppppuStack_158,ppppuVar14,1);
  goto LAB_141cde9d3;
LAB_141ce09a1:
  ppppuVar14 = ppppuStack_2f0;
  if (ppppuStack_2f0 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar27 = ppppuStack_2f0 + 1;
    *(int *)ppppuVar27 = *(int *)ppppuVar27 + -1;
    UNLOCK();
    if (*(int *)ppppuVar27 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_2f0);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
  if (pppuStack_3a0 != (ulonglong ***)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(&pppuStack_3a0);
  }
  ppppuVar27 = ppppuStack_a8;
  if (ppppuStack_a0 == (ulonglong ****)0x0) {
    ppppuVar14 = (ulonglong ****)0x0;
  }
  else {
    LOCK();
    *(int *)(ppppuStack_a0 + 1) = *(int *)(ppppuStack_a0 + 1) + 1;
    UNLOCK();
    ppppuVar14 = ppppuStack_a0;
  }
  uStack_298 = ppppuStack_a8;
  uStack_290 = ppppuVar14;
  FUN_140773200(ppppuStack_88,&uStack_298);
  ppppuStack_a8 = (ulonglong ****)0x0;
  ppppuStack_a0 = (ulonglong ****)0x0;
  ppppuStack_b8 = ppppuVar27 + 0x12;
  if (ppppuVar27 == (ulonglong ****)0x0) {
    ppppuStack_b8 = (ulonglong ****)0x0;
  }
  ppppuStack_b0 = ppppuVar14;
  FUN_141ce5d80(&ppppuStack_158,&ppppuStack_b8);
  ppppuVar26 = ppppuStack_150;
  ppppuVar14 = ppppuStack_158;
  lVar24 = lStack_400;
  ppppuStack_158 = (ulonglong ****)0x0;
  ppppuStack_150 = (ulonglong ****)0x0;
  if (lStack_400 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_400 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_400);
      LOCK();
      piVar2 = (int *)(lVar24 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar24);
      }
    }
  }
  lVar24 = lStack_410;
  if (lStack_410 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_410 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_410);
      LOCK();
      piVar2 = (int *)(lVar24 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar24);
      }
    }
  }
  ppppuVar22 = uStack_350;
  if (uStack_350 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar16 = uStack_350 + 1;
    *(int *)ppppuVar16 = *(int *)ppppuVar16 + -1;
    UNLOCK();
    if (*(int *)ppppuVar16 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_350);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar22 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar22);
      }
    }
  }
  lVar24 = lStack_3c0;
  ppppuStack_328 = ppppuVar14;
  ppppuStack_320 = ppppuVar26;
  if (lStack_3c0 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_3c0 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_3c0);
      LOCK();
      piVar2 = (int *)(lVar24 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar24);
      }
    }
  }
  lVar24 = lStack_3d0;
  if (lStack_3d0 != 0) {
    LOCK();
    piVar2 = (int *)(lStack_3d0 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_3d0);
      LOCK();
      piVar2 = (int *)(lVar24 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar24);
      }
    }
  }
  ppppuVar14 = ppppuStack_450;
  if (ppppuStack_450 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar26 = ppppuStack_450 + 1;
    *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
    UNLOCK();
    if (*(int *)ppppuVar26 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_450);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
LAB_141cdf609:
  pppuVar17 = pppuStack_340;
  if (pppuStack_340 != (ulonglong ***)0x0) {
    LOCK();
    pppuVar25 = pppuStack_340 + 1;
    *(int *)pppuVar25 = *(int *)pppuVar25 + -1;
    UNLOCK();
    if (*(int *)pppuVar25 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppuStack_340);
      LOCK();
      piVar2 = (int *)((longlong)pppuVar17 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pppuVar17);
      }
    }
  }
  ppppuVar14 = ppppuStack_2a0;
  if (ppppuStack_2a0 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar26 = ppppuStack_2a0 + 1;
    *(int *)ppppuVar26 = *(int *)ppppuVar26 + -1;
    UNLOCK();
    if (*(int *)ppppuVar26 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_2a0);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
  ppppuVar26 = ppppuStack_78;
  ppppuStack_150 = (ulonglong ****)CONCAT44(ppppuStack_150._4_4_,(int)unaff_R14);
  if (puVar19[2] == 0) {
    ppppuStack_140 = (ulonglong ****)0x0;
  }
  else {
    LOCK();
    piVar2 = (int *)(puVar19[2] + 8);
    *piVar2 = *piVar2 + 1;
    UNLOCK();
    ppppuStack_140 = (ulonglong ****)puVar19[2];
  }
  ppppuStack_148 = (ulonglong ****)puVar19[1];
  ppppuStack_158 = ppppuVar21;
  if (ppppuStack_148 == (ulonglong ****)0x0) goto LAB_141ce0c0f;
  pppuStack_138 = (ulonglong ***)puVar19[3];
  uStack_130 = *(uint *)(puVar19 + 4);
  uStack_12c = *(undefined4 *)((longlong)puVar19 + 0x24);
  uStack_128 = *(undefined4 *)(puVar19 + 5);
  uStack_124 = *(undefined4 *)((longlong)puVar19 + 0x2c);
  puStack_120 = (undefined8 *)puVar19[6];
  uStack_118 = puVar19[7];
  puVar19[6] = 0;
  puVar19[7] = 0xf;
  *(undefined1 *)(puVar19 + 4) = 0;
  ppppuVar27 = apppuStack_110;
  ppppuStack_d8 = (ulonglong ****)0x0;
  ppppuVar14 = (ulonglong ****)puVar19[0xf];
  if (ppppuVar14 != (ulonglong ****)0x0) {
    unaff_R14 = (ulonglong ****)(puVar19 + 8);
    if (ppppuVar14 == unaff_R14) {
      ppppuStack_d8 =
           (ulonglong ****)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14,ppppuVar27);
      ppppuVar14 = (ulonglong ****)puVar19[0xf];
      if (ppppuVar14 == (ulonglong ****)0x0) goto LAB_141cdf767;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14,ppppuVar14 != unaff_R14);
    }
    else {
      ppppuStack_d8 = ppppuVar14;
    }
    puVar19[0xf] = 0;
  }
LAB_141cdf767:
  ppppuStack_430 = (ulonglong ****)0x0;
  ppppuStack_d0 = ppppuVar26;
  pppuStack_2e8 = (ulonglong ***)0x14f824809;
  pppuStack_2e0 = (ulonglong ***)0x74;
  ppuStack_2d8 = (ulonglong **)0x14f57421b;
  uStack_2d0 = 0x4d;
  uStack_2c8 = _DAT_14f10f560;
  uStack_2c0 = _UNK_14f10f568;
  uStack_2b8 = 0;
  uStack_2b0 = 0;
  ppppuStack_358 = ppppuStack_328;
  uStack_350 = ppppuStack_320;
  ppppuStack_328 = (ulonglong ****)0x0;
  ppppuStack_320 = (ulonglong ****)0x0;
  uStack_290 = (ulonglong ****)CONCAT44(uStack_290._4_4_,ppppuStack_150._0_4_);
  uStack_298 = ppppuStack_158;
  if (ppppuStack_140 == (ulonglong ****)0x0) {
    ppppuStack_280 = (ulonglong ****)0x0;
  }
  else {
    LOCK();
    *(int *)(ppppuStack_140 + 1) = *(int *)(ppppuStack_140 + 1) + 1;
    UNLOCK();
    ppppuStack_280 = ppppuStack_140;
  }
  ppppuStack_288 = ppppuStack_148;
  ppppuVar14 = ppppuVar26;
  if (ppppuStack_148 == (ulonglong ****)0x0) goto LAB_141ce0c0f;
  pppuStack_278 = pppuStack_138;
  uStack_270 = CONCAT44(uStack_12c,uStack_130);
  uStack_268 = CONCAT44(uStack_124,uStack_128);
  uStack_260 = puStack_120;
  uStack_258 = uStack_118;
  puStack_120 = (undefined8 *)0x0;
  uStack_118 = 0xf;
  uStack_130 = uStack_130 & 0xffffff00;
  unaff_R14 = &pppuStack_250;
  ppppuStack_218 = (ulonglong ****)0x0;
  if (ppppuStack_d8 != (ulonglong ****)0x0) {
    if (ppppuStack_d8 == ppppuVar27) {
      ppppuStack_218 =
           (ulonglong ****)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_d8,unaff_R14);
      if (ppppuStack_d8 == (ulonglong ****)0x0) goto LAB_141cdf8ee;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_d8,ppppuStack_d8 != ppppuVar27);
    }
    else {
      ppppuStack_218 = ppppuStack_d8;
    }
    ppppuStack_d8 = (ulonglong ****)0x0;
  }
LAB_141cdf8ee:
  ppppuStack_210 = ppppuStack_d0;
  ppppuStack_d0 = (ulonglong ****)0x0;
  ppppuStack_398 = (ulonglong ****)0x0;
  pppuStack_3a0 = (ulonglong ***)&UNK_14f110400;
  ppppuVar14 = (ulonglong ****)
               (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x90);
  if (ppppuVar14 == (ulonglong ****)0x0) {
    FUN_1409bc760(0x90);
  }
  *(undefined4 *)(ppppuVar14 + 1) = (undefined4)uStack_290;
  *ppppuVar14 = (ulonglong ***)uStack_298;
  ppppuVar14[2] = (ulonglong ***)0x0;
  ppppuVar14[3] = (ulonglong ***)0x0;
  if (ppppuStack_280 == (ulonglong ****)0x0) {
    ppppuVar26 = (ulonglong ****)0x0;
  }
  else {
    LOCK();
    *(int *)(ppppuStack_280 + 1) = *(int *)(ppppuStack_280 + 1) + 1;
    UNLOCK();
    ppppuVar26 = ppppuStack_280;
  }
  ppppuVar14[2] = (ulonglong ***)ppppuStack_288;
  ppppuVar14[3] = (ulonglong ***)ppppuVar26;
  if (ppppuStack_288 != (ulonglong ****)0x0) goto code_r0x000141cdf992;
LAB_141ce0c0f:
  FUN_140078ed0();
LAB_141ce0c15:
  FUN_1409bc760(0x1b8);
  goto LAB_141cdeb66;
code_r0x000141cdf992:
  ppppuVar14[4] = pppuStack_278;
  *(undefined4 *)(ppppuVar14 + 5) = (undefined4)uStack_270;
  *(undefined4 *)((longlong)ppppuVar14 + 0x2c) = uStack_270._4_4_;
  *(undefined4 *)(ppppuVar14 + 6) = (undefined4)uStack_268;
  *(undefined4 *)((longlong)ppppuVar14 + 0x34) = uStack_268._4_4_;
  *(undefined4 *)(ppppuVar14 + 7) = (undefined4)uStack_260;
  *(undefined4 *)((longlong)ppppuVar14 + 0x3c) = uStack_260._4_4_;
  *(undefined4 *)(ppppuVar14 + 8) = (undefined4)uStack_258;
  *(undefined4 *)((longlong)ppppuVar14 + 0x44) = uStack_258._4_4_;
  uStack_260 = (undefined8 *)0x0;
  uStack_258 = 0xf;
  uStack_270 = uStack_270 & 0xffffffffffffff00;
  ppppuVar14[0x10] = (ulonglong ***)0x0;
  if (ppppuStack_218 != (ulonglong ****)0x0) {
    if (ppppuStack_218 == unaff_R14) {
      pppuVar17 = (ulonglong ***)
                  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_218,ppppuVar14 + 9);
      ppppuVar14[0x10] = pppuVar17;
      if (ppppuStack_218 == (ulonglong ****)0x0) goto LAB_141cdfa43;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_218,ppppuStack_218 != unaff_R14);
    }
    else {
      ppppuVar14[0x10] = (ulonglong ***)ppppuStack_218;
    }
    ppppuStack_218 = (ulonglong ****)0x0;
  }
LAB_141cdfa43:
  ppppuVar26 = ppppuStack_210;
  ppppuStack_210 = (ulonglong ****)0x0;
  ppppuVar14[0x11] = (ulonglong ***)ppppuVar26;
  ppppuStack_3e8 = ppppuStack_358;
  uStack_3e0 = (undefined4)uStack_350;
  uStack_3dc = uStack_350._4_4_;
  ppppuStack_358 = (ulonglong ****)0x0;
  uStack_350 = (ulonglong ****)0x0;
  ppppuStack_398 = ppppuVar14;
  FUN_141cd5020(&ppppuStack_428,ppppuVar21 + 0x18,&pppuStack_2e8,&ppppuStack_3e8,&pppuStack_3a0);
  ppppuVar14 = ppppuStack_428;
  if (ppppuStack_420 == (ulonglong ****)0x0) {
    ppppuVar26 = (ulonglong ****)0x0;
  }
  else {
    LOCK();
    *(int *)(ppppuStack_420 + 1) = *(int *)(ppppuStack_420 + 1) + 1;
    UNLOCK();
    ppppuVar26 = ppppuStack_420;
  }
  ppppuStack_b8 = ppppuStack_428;
  ppppuStack_b0 = ppppuVar26;
  FUN_140773200(ppppuVar21 + 0x18,&ppppuStack_b8);
  ppppuStack_428 = (ulonglong ****)0x0;
  ppppuStack_420 = (ulonglong ****)0x0;
  ppppuStack_2f8 = ppppuVar14 + 0x12;
  if (ppppuVar14 == (ulonglong ****)0x0) {
    ppppuStack_2f8 = (ulonglong ****)0x0;
  }
  ppppuStack_2f0 = ppppuVar26;
  FUN_140cf5be0(&ppppuStack_a8,&ppppuStack_2f8);
  ppppuVar26 = ppppuStack_a0;
  ppppuVar21 = ppppuStack_a8;
  ppppuVar14 = ppppuStack_210;
  ppppuStack_a8 = (ulonglong ****)0x0;
  ppppuStack_a0 = (ulonglong ****)0x0;
  if (ppppuStack_210 != (ulonglong ****)0x0) {
    FUN_141cbcff0(ppppuStack_210);
    thunk_FUN_140392840(ppppuVar14,0x1b8);
  }
  if (ppppuStack_218 != (ulonglong ****)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_218,ppppuStack_218 != unaff_R14);
    ppppuStack_218 = (ulonglong ****)0x0;
  }
  if (0xf < uStack_258) {
    uVar18 = uStack_258 + 1;
    uVar23 = uStack_270;
    if (0xfff < uVar18) {
      uVar23 = *(ulonglong *)(uStack_270 - 8);
      if (0x1f < (uStack_270 - 8) - uVar23) goto LAB_141ce0cf5;
      uVar18 = uStack_258 + 0x28;
    }
    thunk_FUN_140392840(uVar23,uVar18);
  }
  ppppuVar14 = ppppuStack_280;
  uStack_260 = (undefined8 *)0x0;
  uStack_258 = 0xf;
  uStack_270 = uStack_270 & 0xffffffffffffff00;
  if (ppppuStack_280 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar22 = ppppuStack_280 + 1;
    *(int *)ppppuVar22 = *(int *)ppppuVar22 + -1;
    UNLOCK();
    if (*(int *)ppppuVar22 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_280);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
  ppppuVar14 = uStack_350;
  if (uStack_350 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar22 = uStack_350 + 1;
    *(int *)ppppuVar22 = *(int *)ppppuVar22 + -1;
    UNLOCK();
    if (*(int *)ppppuVar22 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_350);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
  ppppuVar14 = ppppuStack_d0;
  *param_1 = ppppuVar21;
  param_1[1] = ppppuVar26;
  if (ppppuStack_d0 != (ulonglong ****)0x0) {
    FUN_141cbcff0(ppppuStack_d0);
    thunk_FUN_140392840(ppppuVar14,0x1b8);
  }
  if (ppppuStack_d8 != (ulonglong ****)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_d8,ppppuStack_d8 != ppppuVar27);
    ppppuStack_d8 = (ulonglong ****)0x0;
  }
  if (0xf < uStack_118) {
    lVar7 = CONCAT44(uStack_12c,uStack_130);
    uVar18 = uStack_118 + 1;
    lVar24 = lVar7;
    if (0xfff < uVar18) {
      lVar24 = *(longlong *)(lVar7 + -8);
      if (0x1f < (ulonglong)((lVar7 + -8) - lVar24)) {
LAB_141ce0cf5:
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar18 = uStack_118 + 0x28;
    }
    thunk_FUN_140392840(lVar24,uVar18);
  }
  ppppuVar14 = ppppuStack_140;
  puStack_120 = (undefined8 *)0x0;
  uStack_118 = 0xf;
  uStack_130 = uStack_130 & 0xffffff00;
  if (ppppuStack_140 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar21 = ppppuStack_140 + 1;
    *(int *)ppppuVar21 = *(int *)ppppuVar21 + -1;
    UNLOCK();
    if (*(int *)ppppuVar21 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_140);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
  ppppuVar14 = ppppuStack_320;
  if (ppppuStack_320 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar21 = ppppuStack_320 + 1;
    *(int *)ppppuVar21 = *(int *)ppppuVar21 + -1;
    UNLOCK();
    if (*(int *)ppppuVar21 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_320);
      LOCK();
      piVar2 = (int *)((longlong)ppppuVar14 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuVar14);
      }
    }
  }
LAB_141cde9d3:
  lVar24 = CONCAT44(uStack_3ac,uStack_3b0);
  if (lVar24 != 0) {
    LOCK();
    piVar2 = (int *)(lVar24 + 8);
    *piVar2 = *piVar2 + -1;
    UNLOCK();
    if (*piVar2 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar24);
      LOCK();
      piVar2 = (int *)(lVar24 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar24);
      }
    }
  }
  if (ppppuStack_438 != (ulonglong ****)0x0) {
    LOCK();
    ppppuVar14 = ppppuStack_438 + 1;
    *(int *)ppppuVar14 = *(int *)ppppuVar14 + -1;
    UNLOCK();
    if (*(int *)ppppuVar14 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_438);
      LOCK();
      piVar2 = (int *)((longlong)ppppuStack_438 + 0xc);
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (*piVar2 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppppuStack_438);
      }
    }
  }
  return param_1;
}



// =========================================================
// request: 141ce4370
// function: FUN_141ce4370 @ 141ce4370 (body 141ce4370..141ce5406)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_141ce4370(longlong param_1,undefined2 *param_2)

{
  int *piVar1;
  longlong *plVar2;
  uint *puVar3;
  undefined4 uVar4;
  longlong lVar5;
  code *pcVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined8 uVar9;
  longlong lVar10;
  char cVar11;
  int iVar12;
  int iVar13;
  ulonglong uVar14;
  longlong lVar15;
  char *pcVar16;
  ulonglong uVar17;
  undefined *puVar18;
  longlong lVar19;
  longlong lVar20;
  undefined *puVar21;
  longlong lVar22;
  undefined **ppuVar23;
  ulonglong in_stack_fffffffffffffcb8;
  undefined8 in_stack_fffffffffffffcc0;
  undefined4 uVar24;
  undefined1 auStack_310 [64];
  undefined2 uStack_2d0;
  undefined8 uStack_2c8;
  undefined8 uStack_2c0;
  undefined8 uStack_2b8;
  undefined8 uStack_2b0;
  undefined8 uStack_2a8;
  undefined8 uStack_2a0;
  undefined8 uStack_298;
  undefined8 uStack_290;
  undefined8 uStack_288;
  undefined8 uStack_280;
  undefined8 uStack_278;
  undefined8 uStack_270;
  longlong lStack_268;
  longlong lStack_260;
  undefined8 uStack_258;
  undefined8 uStack_250;
  undefined8 uStack_248;
  undefined8 uStack_240;
  undefined8 uStack_238;
  undefined8 uStack_230;
  undefined8 uStack_228;
  undefined8 uStack_220;
  undefined8 uStack_218;
  undefined8 uStack_210;
  undefined8 uStack_208;
  undefined8 uStack_200;
  uint uStack_1f8;
  undefined4 uStack_1f4;
  undefined4 uStack_1f0;
  undefined4 uStack_1ec;
  undefined8 uStack_1e8;
  undefined8 uStack_1e0;
  int iStack_1d8;
  undefined8 uStack_1d0;
  undefined8 uStack_1c8;
  undefined4 uStack_1c0;
  undefined4 uStack_1bc;
  undefined4 uStack_1b8;
  undefined4 uStack_1b4;
  undefined4 uStack_1b0;
  undefined4 uStack_1ac;
  undefined4 uStack_1a8;
  undefined4 uStack_1a4;
  undefined1 uStack_1a0;
  char *pcStack_198;
  longlong lStack_190;
  undefined8 uStack_188;
  longlong lStack_180;
  undefined4 uStack_178;
  undefined4 uStack_174;
  undefined4 uStack_170;
  undefined4 uStack_16c;
  undefined8 uStack_168;
  undefined8 uStack_160;
  longlong lStack_150;
  undefined8 uStack_148;
  longlong lStack_140;
  undefined8 uStack_138;
  undefined8 uStack_130;
  longlong lStack_128;
  ulonglong uStack_120;
  char *pcStack_118;
  longlong lStack_110;
  char *pcStack_108;
  longlong lStack_100;
  undefined8 uStack_f8;
  undefined8 uStack_f0;
  undefined1 uStack_e8;
  undefined8 uStack_e0;
  undefined *puStack_d8;
  longlong lStack_d0;
  undefined *puStack_c8;
  ulonglong uStack_c0;
  ulonglong uStack_b8;
  undefined8 uStack_b0;
  undefined8 uStack_a8;
  ulonglong uStack_a0;
  char *pcStack_98;
  longlong lStack_90;
  char *pcStack_88;
  longlong lStack_80;
  undefined8 uStack_78;
  ulonglong uStack_70;
  undefined1 uStack_62;
  undefined1 uStack_61;
  undefined8 uStack_60;
  
  uVar24 = (undefined4)((ulonglong)in_stack_fffffffffffffcc0 >> 0x20);
  uStack_60 = 0xfffffffffffffffe;
  uStack_2d0 = *param_2;
  uStack_2c8 = *(undefined **)(param_2 + 4);
  uStack_2c0 = *(undefined8 *)(param_2 + 8);
  uStack_2b8 = *(undefined8 *)(param_2 + 0xc);
  uStack_2b0 = *(undefined8 *)(param_2 + 0x10);
  *(undefined8 *)(param_2 + 0xc) = 0;
  *(undefined8 *)(param_2 + 0x10) = 0xf;
  *(undefined1 *)(param_2 + 4) = 0;
  uStack_2a8 = *(ulonglong *)(param_2 + 0x14);
  uStack_2a0 = *(undefined8 *)(param_2 + 0x18);
  uStack_298 = *(undefined8 *)(param_2 + 0x1c);
  uStack_290 = *(undefined8 *)(param_2 + 0x20);
  *(undefined8 *)(param_2 + 0x1c) = 0;
  *(undefined8 *)(param_2 + 0x20) = 0xf;
  *(undefined1 *)(param_2 + 0x14) = 0;
  uStack_288 = *(ulonglong *)(param_2 + 0x24);
  uStack_280 = *(undefined8 *)(param_2 + 0x28);
  uStack_278 = *(undefined8 *)(param_2 + 0x2c);
  uStack_270 = *(undefined8 *)(param_2 + 0x30);
  *(undefined8 *)(param_2 + 0x2c) = 0;
  *(undefined8 *)(param_2 + 0x30) = 0xf;
  *(undefined1 *)(param_2 + 0x24) = 0;
  lStack_268 = *(longlong *)(param_2 + 0x34);
  lStack_260 = *(longlong *)(param_2 + 0x38);
  uStack_258 = *(ulonglong *)(param_2 + 0x3c);
  uStack_250 = *(undefined8 *)(param_2 + 0x40);
  uStack_248 = *(undefined8 *)(param_2 + 0x44);
  uStack_240 = *(undefined8 *)(param_2 + 0x48);
  *(undefined8 *)(param_2 + 0x44) = 0;
  *(undefined8 *)(param_2 + 0x48) = 0xf;
  *(undefined1 *)(param_2 + 0x3c) = 0;
  uStack_238 = *(ulonglong *)(param_2 + 0x4c);
  uStack_230 = *(undefined8 *)(param_2 + 0x50);
  uStack_228 = *(undefined8 *)(param_2 + 0x54);
  uStack_220 = *(undefined8 *)(param_2 + 0x58);
  *(undefined8 *)(param_2 + 0x54) = 0;
  *(undefined8 *)(param_2 + 0x58) = 0xf;
  *(undefined1 *)(param_2 + 0x4c) = 0;
  uStack_218 = *(ulonglong *)(param_2 + 0x5c);
  uStack_210 = *(undefined8 *)(param_2 + 0x60);
  uStack_208 = *(undefined8 *)(param_2 + 100);
  uStack_200 = *(undefined8 *)(param_2 + 0x68);
  *(undefined8 *)(param_2 + 100) = 0;
  *(undefined8 *)(param_2 + 0x68) = 0xf;
  *(undefined1 *)(param_2 + 0x5c) = 0;
  uStack_1f8 = *(uint *)(param_2 + 0x6c);
  uStack_1f4 = *(undefined4 *)(param_2 + 0x6e);
  uStack_1f0 = *(undefined4 *)(param_2 + 0x70);
  uStack_1ec = *(undefined4 *)(param_2 + 0x72);
  uStack_1e8 = *(undefined8 *)(param_2 + 0x74);
  uStack_1e0 = *(undefined8 *)(param_2 + 0x78);
  *(undefined8 *)(param_2 + 0x74) = 0;
  *(undefined8 *)(param_2 + 0x78) = 0xf;
  *(undefined1 *)(param_2 + 0x6c) = 0;
  iStack_1d8 = *(int *)(param_2 + 0x7c);
  uStack_1a0 = *(char *)(param_2 + 0x98) == '\x01';
  if ((bool)uStack_1a0) {
    uStack_1d0 = *(undefined8 *)(param_2 + 0x80);
    uStack_1c8 = *(undefined8 *)(param_2 + 0x84);
    uStack_1c0 = *(undefined4 *)(param_2 + 0x88);
    uStack_1bc = *(undefined4 *)(param_2 + 0x8a);
    uStack_1b8 = *(undefined4 *)(param_2 + 0x8c);
    uStack_1b4 = *(undefined4 *)(param_2 + 0x8e);
    *(undefined8 *)(param_2 + 0x88) = 0;
    *(undefined8 *)(param_2 + 0x8c) = 0xf;
    *(undefined1 *)(param_2 + 0x80) = 0;
    uStack_1b0 = *(undefined4 *)(param_2 + 0x90);
    uStack_1ac = *(undefined4 *)(param_2 + 0x92);
    uStack_1a8 = *(undefined4 *)(param_2 + 0x94);
    uStack_1a4 = *(undefined4 *)(param_2 + 0x96);
  }
  lVar5 = *(longlong *)(param_1 + 8);
  cVar11 = FUN_141cb9100(lVar5,iStack_1d8,&uStack_1d0,lStack_260);
  iVar12 = iStack_1d8;
  if (cVar11 != '\0') {
    func_0x00014e943620(lVar5 + 0x4e8);
    *(undefined2 *)(lVar5 + 0x510) = 0;
    *(undefined4 *)(lVar5 + 0x50c) = 0x80000000;
    func_0x00014e943644(lVar5 + 0x4e8);
    if (*(longlong *)(lVar5 + 0x558) != 0) {
      puStack_d8 = (undefined *)CONCAT44(puStack_d8._4_4_,1000);
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(*(longlong *)(lVar5 + 0x558),&puStack_d8);
    }
    goto LAB_141ce4f19;
  }
  if (iStack_1d8 != 0) {
    func_0x00014e943620(lVar5 + 0x4e8);
    if (iVar12 < 1000) {
      *(undefined1 *)(lVar5 + 0x512) = 0;
      *(undefined2 *)(lVar5 + 0x510) = 0x100;
      if (SBORROW4(0,*(int *)(lVar5 + 0x50c))) {
        FUN_14072bef0(&puStack_d8);
        *(int *)(lVar5 + 0x50c) =
             (int)(SUB168(SEXT816(0x431bde82d7b634db) * SEXT816((longlong)puStack_d8),8) >> 0x12) -
             (SUB164(SEXT816(0x431bde82d7b634db) * SEXT816((longlong)puStack_d8),0xc) >> 0x1f);
      }
      *(int *)(lVar5 + 0x508) = *(int *)(lVar5 + 0x508) + 1;
    }
    else {
      *(undefined2 *)(lVar5 + 0x510) = 0;
      *(undefined4 *)(lVar5 + 0x50c) = 0x80000000;
    }
    func_0x00014e943644(lVar5 + 0x4e8);
    goto LAB_141ce4f19;
  }
  lStack_150 = lVar5 + 0x360;
  iVar12 = _Mtx_lock();
  if (iVar12 == 0) {
    if (*(int *)(lVar5 + 0x3ac) == 0x7fffffff) goto LAB_141ce53a3;
    ppuVar23 = (undefined **)(lVar5 + 0x30);
    if (ppuVar23 != (undefined **)&uStack_2c8) {
      uVar17 = *(ulonglong *)(lVar5 + 0x48);
      if (0xf < uVar17) {
        puVar21 = *ppuVar23;
        uVar14 = uVar17 + 1;
        puVar18 = puVar21;
        if (0xfff < uVar14) {
          puVar18 = *(undefined **)(puVar21 + -8);
          if ((undefined *)0x1f < puVar21 + (-8 - (longlong)puVar18)) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
        }
        thunk_FUN_140392840(puVar18,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x40) = uStack_2b8;
      *(undefined8 *)(lVar5 + 0x48) = uStack_2b0;
      *(undefined4 *)ppuVar23 = (undefined4)uStack_2c8;
      *(undefined4 *)(lVar5 + 0x34) = uStack_2c8._4_4_;
      *(undefined4 *)(lVar5 + 0x38) = (undefined4)uStack_2c0;
      *(undefined4 *)(lVar5 + 0x3c) = uStack_2c0._4_4_;
      uStack_2b8 = 0;
      uStack_2b0 = 0xf;
      uStack_2c8 = (undefined *)((ulonglong)uStack_2c8 & 0xffffffffffffff00);
    }
    plVar2 = (longlong *)(lVar5 + 0x3d0);
    if (plVar2 != &uStack_2a8) {
      uVar17 = *(ulonglong *)(lVar5 + 1000);
      if (0xf < uVar17) {
        lVar22 = *plVar2;
        uVar14 = uVar17 + 1;
        lVar15 = lVar22;
        if (0xfff < uVar14) {
          lVar15 = *(longlong *)(lVar22 + -8);
          if (0x1f < (ulonglong)((lVar22 + -8) - lVar15)) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
        }
        thunk_FUN_140392840(lVar15,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x3e0) = uStack_298;
      *(undefined8 *)(lVar5 + 1000) = uStack_290;
      *(undefined4 *)plVar2 = (undefined4)uStack_2a8;
      *(undefined4 *)(lVar5 + 0x3d4) = uStack_2a8._4_4_;
      *(undefined4 *)(lVar5 + 0x3d8) = (undefined4)uStack_2a0;
      *(undefined4 *)(lVar5 + 0x3dc) = uStack_2a0._4_4_;
      uStack_298 = 0;
      uStack_290 = 0xf;
      uStack_2a8 = uStack_2a8 & 0xffffffffffffff00;
    }
    plVar2 = (longlong *)(lVar5 + 0x4c8);
    if (plVar2 != &uStack_288) {
      uVar17 = *(ulonglong *)(lVar5 + 0x4e0);
      if (0xf < uVar17) {
        lVar22 = *plVar2;
        uVar14 = uVar17 + 1;
        lVar15 = lVar22;
        if (0xfff < uVar14) {
          lVar15 = *(longlong *)(lVar22 + -8);
          if (0x1f < (ulonglong)((lVar22 + -8) - lVar15)) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
        }
        thunk_FUN_140392840(lVar15,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x4d8) = uStack_278;
      *(undefined8 *)(lVar5 + 0x4e0) = uStack_270;
      *(undefined4 *)plVar2 = (undefined4)uStack_288;
      *(undefined4 *)(lVar5 + 0x4cc) = uStack_288._4_4_;
      *(undefined4 *)(lVar5 + 0x4d0) = (undefined4)uStack_280;
      *(undefined4 *)(lVar5 + 0x4d4) = uStack_280._4_4_;
      uStack_278 = 0;
      uStack_270 = 0xf;
      uStack_288 = uStack_288 & 0xffffffffffffff00;
    }
    lVar10 = lStack_260;
    lVar20 = lStack_268;
    lVar22 = lVar5 + 0x4e8;
    func_0x00014e943620(lVar22);
    lVar15 = *(longlong *)(lVar5 + 0x4f0);
    lVar19 = lVar20;
    if (lVar15 < lVar20) {
      lVar19 = lVar15;
    }
    if (lVar15 == 0) {
      lVar19 = lVar20;
    }
    *(longlong *)(lVar5 + 0x4f0) = lVar19;
    if (0x5e0be0ff < lVar10) {
      lVar15 = _time64(0);
      uVar17 = lVar10 - lVar15;
      if (lVar10 <= lVar15) {
        uVar17 = lVar15 - lVar10;
      }
      lVar15 = -(lVar15 - lVar10);
      if (uVar17 < 0x3d) {
        lVar15 = 0;
      }
      *(longlong *)(lVar5 + 0x4f8) = lVar15;
    }
    func_0x00014e943644(lVar22);
    plVar2 = (longlong *)(lVar5 + 0x4a8);
    if (plVar2 != &uStack_258) {
      uVar17 = *(ulonglong *)(lVar5 + 0x4c0);
      if (0xf < uVar17) {
        lVar15 = *plVar2;
        uVar14 = uVar17 + 1;
        lVar20 = lVar15;
        if (0xfff < uVar14) {
          lVar20 = *(longlong *)(lVar15 + -8);
          if (0x1f < (ulonglong)((lVar15 + -8) - lVar20)) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
        }
        thunk_FUN_140392840(lVar20,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x4b8) = uStack_248;
      *(undefined8 *)(lVar5 + 0x4c0) = uStack_240;
      *(undefined4 *)plVar2 = (undefined4)uStack_258;
      *(undefined4 *)(lVar5 + 0x4ac) = uStack_258._4_4_;
      *(undefined4 *)(lVar5 + 0x4b0) = (undefined4)uStack_250;
      *(undefined4 *)(lVar5 + 0x4b4) = uStack_250._4_4_;
      uStack_248 = 0;
      uStack_240 = 0xf;
      uStack_258 = uStack_258 & 0xffffffffffffff00;
    }
    *(undefined1 *)(lVar5 + 0xd1d) = uStack_2d0._1_1_;
    plVar2 = (longlong *)(lVar5 + 0x448);
    if (plVar2 != &uStack_218) {
      uVar17 = *(ulonglong *)(lVar5 + 0x460);
      if (0xf < uVar17) {
        lVar15 = *plVar2;
        uVar14 = uVar17 + 1;
        lVar20 = lVar15;
        if (0xfff < uVar14) {
          lVar20 = *(longlong *)(lVar15 + -8);
          if (0x1f < (ulonglong)((lVar15 + -8) - lVar20)) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
        }
        thunk_FUN_140392840(lVar20,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x458) = uStack_208;
      *(undefined8 *)(lVar5 + 0x460) = uStack_200;
      *(undefined4 *)plVar2 = (undefined4)uStack_218;
      *(undefined4 *)(lVar5 + 0x44c) = uStack_218._4_4_;
      *(undefined4 *)(lVar5 + 0x450) = (undefined4)uStack_210;
      *(undefined4 *)(lVar5 + 0x454) = uStack_210._4_4_;
      uStack_208 = 0;
      uStack_200 = 0xf;
      uStack_218 = uStack_218 & 0xffffffffffffff00;
    }
    puVar3 = (uint *)(lVar5 + 0x468);
    if (puVar3 != &uStack_1f8) {
      uVar17 = *(ulonglong *)(lVar5 + 0x480);
      if (0xf < uVar17) {
        lVar15 = *(longlong *)puVar3;
        uVar14 = uVar17 + 1;
        lVar20 = lVar15;
        if (0xfff < uVar14) {
          lVar20 = *(longlong *)(lVar15 + -8);
          if (0x1f < (ulonglong)((lVar15 + -8) - lVar20)) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
        }
        thunk_FUN_140392840(lVar20,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x478) = uStack_1e8;
      *(undefined8 *)(lVar5 + 0x480) = uStack_1e0;
      *puVar3 = uStack_1f8;
      *(undefined4 *)(lVar5 + 0x46c) = uStack_1f4;
      *(undefined4 *)(lVar5 + 0x470) = uStack_1f0;
      *(undefined4 *)(lVar5 + 0x474) = uStack_1ec;
      uStack_1e8 = 0;
      uStack_1e0 = 0xf;
      uStack_1f8 = uStack_1f8 & 0xffffff00;
    }
    plVar2 = (longlong *)(lVar5 + 0x428);
    if (plVar2 != &uStack_238) {
      uVar17 = *(ulonglong *)(lVar5 + 0x440);
      if (0xf < uVar17) {
        lVar15 = *plVar2;
        uVar14 = uVar17 + 1;
        if (0xfff < uVar14) {
          if (0x1f < (ulonglong)((lVar15 + -8) - *(longlong *)(lVar15 + -8))) goto LAB_141ce537e;
          uVar14 = uVar17 + 0x28;
          lVar15 = *(longlong *)(lVar15 + -8);
        }
        thunk_FUN_140392840(lVar15,uVar14);
      }
      *(undefined8 *)(lVar5 + 0x438) = uStack_228;
      *(undefined8 *)(lVar5 + 0x440) = uStack_220;
      *(undefined4 *)plVar2 = (undefined4)uStack_238;
      *(undefined4 *)(lVar5 + 0x42c) = uStack_238._4_4_;
      *(undefined4 *)(lVar5 + 0x430) = (undefined4)uStack_230;
      *(undefined4 *)(lVar5 + 0x434) = uStack_230._4_4_;
      uStack_228 = 0;
      uStack_220 = 0xf;
      uStack_238 = uStack_238 & 0xffffffffffffff00;
    }
    *(bool *)(lVar5 + 0xd1c) = *(longlong *)(lVar5 + 0x438) != 0;
    FUN_140f86270(lVar5 + 0x880,ppuVar23);
    FUN_141cb8ea0(lVar5);
    func_0x00014e943628(lVar22);
    iVar12 = *(int *)(lVar5 + 0x560);
    func_0x00014e94364c(lVar22);
    if (iVar12 < 1) {
LAB_141ce4b6f:
      FUN_141cb9820(lVar5,&uStack_168);
      lVar22 = lVar5 + 0x210;
      pcStack_118 = "refreshUserDataObjects";
      lStack_110 = 0x16;
      pcStack_108 = (char *)0x0;
      lStack_100 = 0;
      uStack_f8 = 0;
      uStack_f0 = 0xffffffff00000001;
      uStack_e8 = 0;
      uStack_e0 = 0;
      uStack_178 = (undefined4)uStack_168;
      uStack_174 = uStack_168._4_4_;
      uStack_170 = (undefined4)uStack_160;
      uStack_16c = uStack_160._4_4_;
      uStack_168 = 0;
      uStack_160 = 0;
      puStack_d8 = &UNK_14f1104e8;
      uStack_188 = 0;
      lStack_180 = 0;
      uVar17 = CONCAT71((int7)(in_stack_fffffffffffffcb8 >> 8),1);
      lStack_d0 = lVar5;
      FUN_14034fb50(&pcStack_88,lVar22,&pcStack_118,&uStack_178,uVar17,&puStack_d8);
      if (lStack_80 == 0) {
        lStack_90 = 0;
      }
      else {
        LOCK();
        *(int *)(lStack_80 + 8) = *(int *)(lStack_80 + 8) + 1;
        UNLOCK();
        lStack_90 = lStack_80;
      }
      pcStack_98 = pcStack_88;
      FUN_140773200(lVar22,&pcStack_98);
      lStack_190 = lStack_80;
      pcVar16 = pcStack_88;
      pcStack_88 = (char *)0x0;
      lStack_80 = 0;
      pcStack_198 = pcVar16 + 0x90;
      if (pcVar16 == (char *)0x0) {
        pcStack_198 = (char *)0x0;
      }
      FUN_1402869b0(&uStack_148,&pcStack_198);
      lVar15 = lStack_80;
      uStack_138 = uStack_148;
      uStack_130 = lStack_140;
      uStack_148 = 0;
      lStack_140 = 0;
      lStack_128 = lVar22;
      if (lStack_80 != 0) {
        LOCK();
        piVar1 = (int *)(lStack_80 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_80);
          LOCK();
          piVar1 = (int *)(lVar15 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar15);
          }
        }
      }
      lVar15 = lStack_180;
      if (lStack_180 != 0) {
        LOCK();
        piVar1 = (int *)(lStack_180 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_180);
          LOCK();
          piVar1 = (int *)(lVar15 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar15);
          }
        }
      }
      pcStack_118 = "refreshUserData";
      lStack_110 = 0xf;
      pcStack_108 = (char *)0x0;
      lStack_100 = 0;
      uStack_f8 = 0;
      uStack_f0 = 0xffffffff00000001;
      uStack_e8 = 0;
      uStack_e0 = 0;
      uStack_178 = (undefined4)uStack_138;
      uStack_174 = uStack_138._4_4_;
      uStack_170 = (undefined4)uStack_130;
      uStack_16c = uStack_130._4_4_;
      uStack_138 = 0;
      uStack_130 = 0;
      puStack_d8 = &UNK_14f110500;
      uStack_148 = 0;
      lStack_140 = 0;
      lStack_d0 = lVar5;
      FUN_140271420(&pcStack_88,lVar22,&pcStack_118,&uStack_178,uVar17 & 0xffffffffffffff00,
                    &puStack_d8);
      if (lStack_80 == 0) {
        lStack_90 = 0;
      }
      else {
        LOCK();
        *(int *)(lStack_80 + 8) = *(int *)(lStack_80 + 8) + 1;
        UNLOCK();
        lStack_90 = lStack_80;
      }
      pcStack_98 = pcStack_88;
      FUN_140773200(lVar22,&pcStack_98);
      lVar22 = lStack_80;
      lVar5 = lStack_140;
      if (lStack_140 != 0) {
        LOCK();
        piVar1 = (int *)(lStack_140 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_140);
          LOCK();
          piVar1 = (int *)(lVar5 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar5);
          }
        }
      }
      if (lVar22 != 0) {
        LOCK();
        piVar1 = (int *)(lVar22 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar22);
          LOCK();
          piVar1 = (int *)(lVar22 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar22);
          }
        }
      }
      lVar5 = uStack_130;
      if (uStack_130 != 0) {
        LOCK();
        piVar1 = (int *)(uStack_130 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_130);
          LOCK();
          piVar1 = (int *)(lVar5 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar5);
          }
        }
      }
      lVar5 = uStack_160;
      if (uStack_160 != 0) {
        LOCK();
        piVar1 = (int *)(uStack_160 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_160);
          LOCK();
          piVar1 = (int *)(lVar5 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar5);
          }
        }
      }
      _Mtx_unlock(lStack_150);
LAB_141ce4f19:
      FUN_141cbbec0(&uStack_2d0);
      return;
    }
    func_0x00014e943628(&DAT_1528c1488);
    LOCK();
    _DAT_1528c14e8 = _DAT_1528c14e8 + 1;
    UNLOCK();
    func_0x00014e94364c(&DAT_1528c1488);
    if ((_DAT_1528c14f0 == (char *)0x0) || (*_DAT_1528c14f0 != '\x01')) {
      pcStack_118 = (char *)0x0;
      lStack_110 = (ulonglong)lStack_110._1_7_ << 8;
      FUN_1403b1f00(&DAT_1528c1488);
LAB_141ce4b59:
      if ((char)lStack_110 == '\x01') {
        FUN_1403b1f00(pcStack_118);
      }
      goto LAB_141ce4b6f;
    }
    if (_DAT_1528c14f8 == 0) {
      lVar22 = 0;
    }
    else {
      LOCK();
      *(int *)(_DAT_1528c14f8 + 8) = *(int *)(_DAT_1528c14f8 + 8) + 1;
      UNLOCK();
      lVar22 = _DAT_1528c14f8;
    }
    uVar9 = _DAT_1528c1500;
    pcVar16 = _DAT_1528c14f0;
    pcStack_118 = &DAT_1528c1488;
    lStack_110 = CONCAT71(lStack_110._1_7_,1);
    uStack_f8 = _DAT_1528c1500;
    if ((_DAT_1528c14f0 == (char *)0x0) || (*_DAT_1528c14f0 != '\x01')) {
LAB_141ce52ce:
      pcStack_108 = (char *)0x0;
      lStack_100 = 0;
      if (lVar22 != 0) {
        LOCK();
        piVar1 = (int *)(lVar22 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar22);
          LOCK();
          piVar1 = (int *)(lVar22 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar22);
          }
        }
        lVar22 = lStack_100;
        uStack_f8 = 0;
        if (lStack_100 != 0) {
          LOCK();
          piVar1 = (int *)(lStack_100 + 8);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_100);
            LOCK();
            piVar1 = (int *)(lVar22 + 0xc);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar22);
            }
          }
        }
      }
      goto LAB_141ce4b59;
    }
    puStack_d8 = (undefined *)0x0;
    lStack_d0 = 0;
    puStack_c8 = (undefined *)0x0;
    uStack_c0 = 0xf;
    uStack_b8 = 0;
    uStack_b0 = 0;
    uStack_a8 = 0;
    uStack_a0 = 0xf;
    pcStack_108 = _DAT_1528c14f0;
    lStack_100 = lVar22;
    iVar13 = _Mtx_lock(lVar5 + 0x360);
    if (iVar13 != 0) goto LAB_141ce53b8;
    if (*(int *)(lVar5 + 0x3ac) == 0x7fffffff) goto LAB_141ce53c3;
    if (*(longlong *)(lVar5 + 0x40) == 0) {
      ppuVar23 = (undefined **)(lVar5 + 0x3b0);
    }
    _Mtx_unlock(lVar5 + 0x360);
    if (&puStack_d8 != ppuVar23) {
      puVar21 = ppuVar23[2];
      if ((undefined *)0xf < ppuVar23[3]) {
        ppuVar23 = (undefined **)*ppuVar23;
      }
      if (puVar21 < (undefined *)0x10) {
        puStack_c8 = puVar21;
        memmove(&puStack_d8,ppuVar23,puVar21);
        *(undefined1 *)((longlong)&puStack_d8 + (longlong)puVar21) = 0;
      }
      else {
        FUN_14009d6d0(&puStack_d8,puVar21);
      }
    }
    if (*pcVar16 == '\0') {
      _DAT_00000000 = 0xdeadc0de;
    }
    uStack_138 = 0;
    uStack_130 = 0;
    lStack_128 = 0;
    uStack_120 = 0xf;
    FUN_1400aad30(auStack_310,&puStack_d8);
    uStack_78 = 0;
    uStack_70 = 0;
    pcStack_88 = (char *)0x0;
    lStack_80 = 0;
    uStack_62 = 1;
    pcVar16 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
    if (pcVar16 == (char *)0x0) {
      uStack_62 = 1;
      FUN_1409bc760(0x20);
    }
    uVar8 = s_PlayFabIdentity___Retry_14f5180fb._12_4_;
    uVar7 = s_PlayFabIdentity___Retry_14f5180fb._8_4_;
    uVar4 = s_PlayFabIdentity___Retry_14f5180fb._4_4_;
    uStack_78 = 0x17;
    uStack_70 = 0x1f;
    *(undefined4 *)pcVar16 = s_PlayFabIdentity___Retry_14f5180fb._0_4_;
    *(undefined4 *)(pcVar16 + 4) = uVar4;
    *(undefined4 *)(pcVar16 + 8) = uVar7;
    *(undefined4 *)(pcVar16 + 0xc) = uVar8;
    pcVar16[0xf] = ' ';
    pcVar16[0x10] = '-';
    pcVar16[0x11] = ' ';
    pcVar16[0x12] = 'R';
    pcVar16[0x13] = 'e';
    pcVar16[0x14] = 't';
    pcVar16[0x15] = 'r';
    pcVar16[0x16] = 'y';
    pcVar16[0x17] = '\0';
    pcStack_88 = pcVar16;
    iVar13 = _Mtx_lock(lVar5 + 0x360);
    if (iVar13 == 0) {
      if (*(int *)(lVar5 + 0x3ac) == 0x7fffffff) goto LAB_141ce53ea;
      uVar4 = *(undefined4 *)(lVar5 + 0xd18);
      _Mtx_unlock(lVar5 + 0x360);
      uStack_61 = 0;
      in_stack_fffffffffffffcb8 = in_stack_fffffffffffffcb8 & 0xffffffffffffff00;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                (uVar9,uVar4,0xffffffff,&pcStack_88,in_stack_fffffffffffffcb8,CONCAT44(uVar24,4),0,
                 iVar12,auStack_310,&uStack_138);
      if (0xf < uStack_70) {
        uVar17 = uStack_70 + 1;
        pcVar16 = pcStack_88;
        if (0xfff < uVar17) {
          pcVar16 = *(char **)(pcStack_88 + -8);
          if ((char *)0x1f < pcStack_88 + (-8 - (longlong)pcVar16)) goto LAB_141ce537e;
          uVar17 = uStack_70 + 0x28;
        }
        thunk_FUN_140392840(pcVar16,uVar17);
      }
      if (0xf < uStack_120) {
        uVar17 = uStack_120 + 1;
        lVar15 = uStack_138;
        if (0xfff < uVar17) {
          lVar15 = *(longlong *)(uStack_138 + -8);
          if (0x1f < (ulonglong)((uStack_138 + -8) - lVar15)) goto LAB_141ce537e;
          uVar17 = uStack_120 + 0x28;
        }
        thunk_FUN_140392840(lVar15,uVar17);
      }
      if (0xf < uStack_a0) {
        uVar17 = uStack_a0 + 1;
        uVar14 = uStack_b8;
        if (0xfff < uVar17) {
          uVar14 = *(ulonglong *)(uStack_b8 - 8);
          if (0x1f < (uStack_b8 - 8) - uVar14) goto LAB_141ce537e;
          uVar17 = uStack_a0 + 0x28;
        }
        thunk_FUN_140392840(uVar14,uVar17);
      }
      uStack_a8 = 0;
      uStack_a0 = 0xf;
      uStack_b8 = uStack_b8 & 0xffffffffffffff00;
      if (0xf < uStack_c0) {
        uVar17 = uStack_c0 + 1;
        puVar21 = puStack_d8;
        if (0xfff < uVar17) {
          puVar21 = *(undefined **)(puStack_d8 + -8);
          if ((undefined *)0x1f < puStack_d8 + (-8 - (longlong)puVar21)) {
LAB_141ce537e:
                    /* WARNING: Subroutine does not return */
            _invoke_watson(0,0,0,0,0);
          }
          uVar17 = uStack_c0 + 0x28;
        }
        thunk_FUN_140392840(puVar21,uVar17);
      }
      goto LAB_141ce52ce;
    }
  }
  else {
    __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141ce53a3:
    *(undefined4 *)(lVar5 + 0x3ac) = 0x7ffffffe;
    __Throw_Cpp_error_std__YAXH_Z(6);
LAB_141ce53b8:
    __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141ce53c3:
    *(undefined4 *)(lVar5 + 0x3ac) = 0x7ffffffe;
    __Throw_Cpp_error_std__YAXH_Z(6);
  }
  uStack_61 = 1;
  __Throw_Cpp_error_std__YAXH_Z(5);
LAB_141ce53ea:
  *(undefined4 *)(lVar5 + 0x3ac) = 0x7ffffffe;
  uStack_61 = 1;
  __Throw_Cpp_error_std__YAXH_Z(6);
  pcVar6 = (code *)swi(3);
  (*pcVar6)();
  return;
}



// =========================================================
// request: 141cf4f80
// function: FUN_141cf4f80 @ 141cf4f80 (body 141cf4f80..141cf5e2e)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WARNING: Restarted to delay deadcode elimination for space: ram */

void FUN_141cf4f80(undefined8 *param_1,longlong *param_2,longlong *param_3,undefined8 *param_4)

{
  int *piVar1;
  longlong lVar2;
  bool bVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  undefined8 *puVar8;
  undefined8 *puVar9;
  char *pcVar10;
  longlong lVar11;
  ulonglong uVar12;
  int *piVar13;
  undefined8 *unaff_RSI;
  char *pcStack_1e8;
  undefined8 uStack_1e0;
  undefined8 uStack_1d8;
  undefined8 uStack_1d0;
  char *pcStack_1c8;
  undefined8 uStack_1c0;
  undefined8 uStack_1b8;
  undefined8 uStack_1b0;
  undefined8 *puStack_1a0;
  undefined8 *puStack_198;
  undefined8 *puStack_190;
  undefined8 *puStack_188;
  undefined8 *puStack_180;
  undefined8 *puStack_178;
  undefined8 *puStack_170;
  undefined8 *puStack_168;
  undefined8 *puStack_160;
  undefined8 *puStack_158;
  undefined8 *puStack_150;
  undefined8 *puStack_148;
  undefined8 *puStack_140;
  undefined8 *puStack_138;
  undefined8 *puStack_130;
  undefined8 *puStack_128;
  undefined8 *puStack_120;
  undefined8 *puStack_118;
  undefined8 *puStack_110;
  undefined8 *puStack_108;
  undefined8 *puStack_100;
  char *pcStack_f8;
  undefined8 uStack_f0;
  ulonglong uStack_e0;
  undefined8 uStack_d8;
  undefined8 uStack_d0;
  char *pcStack_c8;
  longlong lStack_c0;
  undefined8 uStack_b8;
  undefined8 *puStack_b0;
  undefined8 *puStack_a8;
  undefined8 *puStack_a0;
  char *pcStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  longlong lStack_78;
  longlong lStack_70;
  undefined1 uStack_59;
  undefined8 *puStack_58;
  undefined8 uStack_50;
  
  uStack_50 = 0xfffffffffffffffe;
  if (param_4[1] == 0) {
    lStack_c0 = 0;
  }
  else {
    LOCK();
    piVar13 = (int *)(param_4[1] + 8);
    *piVar13 = *piVar13 + 1;
    UNLOCK();
    lStack_c0 = param_4[1];
  }
  pcStack_c8 = (char *)*param_4;
  uStack_b8 = param_4[2];
  if ((pcStack_c8 != (char *)0x0) && (*pcStack_c8 != '\0')) {
    if (param_3[1] == 0) {
      lStack_70 = 0;
    }
    else {
      LOCK();
      piVar13 = (int *)(param_3[1] + 8);
      *piVar13 = *piVar13 + 1;
      UNLOCK();
      lStack_70 = param_3[1];
    }
    lStack_78 = *param_3;
    if (lStack_78 != 0) {
      if (param_2[1] == 0) {
        lVar11 = 0;
      }
      else {
        LOCK();
        piVar13 = (int *)(param_2[1] + 8);
        *piVar13 = *piVar13 + 1;
        UNLOCK();
        lVar11 = param_2[1];
      }
      lVar2 = *param_2;
      uStack_d8 = lVar2;
      uStack_d0 = lVar11;
      if (lVar2 != 0) {
        param_1[6] = 0;
        param_1[7] = 0;
        param_1[8] = 0;
        param_1[1] = 0;
        param_1[2] = 0;
        param_1[3] = 0;
        param_1[4] = 0;
        *(undefined1 *)(param_1 + 5) = 0;
        param_1[9] = 0xf;
        param_1[10] = 0;
        param_1[0xb] = 0;
        param_1[0xc] = 0;
        param_1[0xd] = 0xf;
        *(undefined4 *)(param_1 + 0xe) = 0;
        *param_1 = &UNK_14f10f690;
        param_1[0xf] = 0;
        param_1[0x10] = 0;
        if (lVar11 == 0) {
          param_1[0xf] = lVar2;
          param_1[0x10] = 0;
        }
        else {
          LOCK();
          *(int *)(lVar11 + 8) = *(int *)(lVar11 + 8) + 1;
          UNLOCK();
          uStack_d8._0_4_ = (undefined4)lVar2;
          uStack_d8._4_4_ = (undefined4)((ulonglong)lVar2 >> 0x20);
          uStack_d0._0_4_ = (undefined4)lVar11;
          uStack_d0._4_4_ = (undefined4)((ulonglong)lVar11 >> 0x20);
          *(undefined4 *)(param_1 + 0xf) = (undefined4)uStack_d8;
          *(undefined4 *)((longlong)param_1 + 0x7c) = uStack_d8._4_4_;
          *(undefined4 *)(param_1 + 0x10) = (undefined4)uStack_d0;
          *(undefined4 *)((longlong)param_1 + 0x84) = uStack_d0._4_4_;
          if (lVar2 == 0) goto LAB_141cf5d6f;
        }
        param_1[0x11] = 0;
        param_1[0x12] = 0;
        if (lStack_70 == 0) {
          lVar11 = 0;
        }
        else {
          LOCK();
          *(int *)(lStack_70 + 8) = *(int *)(lStack_70 + 8) + 1;
          UNLOCK();
          lVar11 = lStack_70;
        }
        param_1[0x11] = lStack_78;
        param_1[0x12] = lVar11;
        if (lStack_78 != 0) {
          param_1[0x13] = 0;
          param_1[0x14] = 0;
          if (lStack_c0 == 0) {
            lVar11 = 0;
          }
          else {
            LOCK();
            *(int *)(lStack_c0 + 8) = *(int *)(lStack_c0 + 8) + 1;
            UNLOCK();
            lVar11 = lStack_c0;
          }
          param_1[0x13] = pcStack_c8;
          param_1[0x14] = lVar11;
          param_1[0x15] = uStack_b8;
          if ((pcStack_c8 != (char *)0x0) && (*pcStack_c8 != '\0')) {
            puStack_198 = param_1 + 0x11;
            puStack_190 = param_1 + 0x13;
            puStack_1a0 = param_1 + 0xf;
            puStack_58 = param_1;
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_b8,&pcStack_98);
            unaff_RSI = (undefined8 *)
                        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x80);
            if (unaff_RSI == (undefined8 *)0x0) goto LAB_141cf5d75;
            goto LAB_141cf51e8;
          }
        }
      }
    }
  }
LAB_141cf5d6f:
  do {
    while( true ) {
      do {
        FUN_140078ed0();
LAB_141cf5d75:
        FUN_1409bc760(0x80);
LAB_141cf51e8:
        pcVar10 = pcStack_98;
        unaff_RSI[1] = 0x100000001;
        *unaff_RSI = &UNK_14f110db0;
      } while (pcStack_98 == (char *)0x0);
      puVar9 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x18);
      if (puVar9 == (undefined8 *)0x0) {
        FUN_1409bc760();
      }
      puVar9[1] = 0x100000001;
      *puVar9 = &UNK_14f110dd0;
      puVar9[2] = pcVar10;
      pcStack_98 = (char *)0x0;
      if (lStack_70 == 0) break;
      LOCK();
      *(int *)(lStack_70 + 8) = *(int *)(lStack_70 + 8) + 1;
      UNLOCK();
      if (lStack_78 != 0) {
        unaff_RSI[2] = 0;
        unaff_RSI[3] = 0;
        if (lStack_70 == 0) {
LAB_141cf52a6:
          bVar3 = true;
          lVar11 = 0;
        }
        else {
          LOCK();
          *(int *)(lStack_70 + 8) = *(int *)(lStack_70 + 8) + 1;
          UNLOCK();
          bVar3 = false;
          lVar11 = lStack_70;
        }
        piVar13 = (int *)(puVar9 + 1);
        unaff_RSI[2] = lStack_78;
        unaff_RSI[3] = lVar11;
        unaff_RSI[4] = 0;
        unaff_RSI[5] = 0;
        LOCK();
        *(int *)(puVar9 + 1) = *(int *)(puVar9 + 1) + 1;
        UNLOCK();
        unaff_RSI[4] = pcVar10;
        unaff_RSI[5] = puVar9;
        *(undefined1 *)(unaff_RSI + 0xf) = 0;
        if (!bVar3) {
          LOCK();
          piVar1 = (int *)(lVar11 + 8);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
            LOCK();
            piVar1 = (int *)(lVar11 + 0xc);
            *piVar1 = *piVar1 + -1;
            UNLOCK();
            if (*piVar1 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
            }
          }
        }
        LOCK();
        *piVar13 = *piVar13 + -1;
        UNLOCK();
        if (*piVar13 == 0) {
          piVar13 = (int *)((longlong)puVar9 + 0xc);
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar9);
          LOCK();
          *piVar13 = *piVar13 + -1;
          UNLOCK();
          if (*piVar13 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar9);
          }
        }
        puVar9 = puStack_58;
        puStack_58[0x16] = unaff_RSI + 2;
        puStack_58[0x17] = unaff_RSI;
        if (pcStack_98 != (char *)0x0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_98,1);
        }
        puStack_188 = puVar9 + 0x16;
        pcStack_1e8 = (char *)0x0;
        uStack_1e0 = 0;
        uStack_1d8 = 0;
        uStack_1d0 = 0;
        pcVar10 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
        if (pcVar10 == (char *)0x0) {
          FUN_1409bc760(0x20);
        }
        uVar6 = s_PlayFabIdentityTaskGroup_14f572569._12_4_;
        uVar5 = s_PlayFabIdentityTaskGroup_14f572569._8_4_;
        uVar4 = s_PlayFabIdentityTaskGroup_14f572569._4_4_;
        uStack_1d8 = 0x18;
        uStack_1d0 = 0x1f;
        *(undefined4 *)pcVar10 = s_PlayFabIdentityTaskGroup_14f572569._0_4_;
        *(undefined4 *)(pcVar10 + 4) = uVar4;
        *(undefined4 *)(pcVar10 + 8) = uVar5;
        *(undefined4 *)(pcVar10 + 0xc) = uVar6;
        pcVar10[0x10] = 'a';
        pcVar10[0x11] = 's';
        pcVar10[0x12] = 'k';
        pcVar10[0x13] = 'G';
        pcVar10[0x14] = 'r';
        pcVar10[0x15] = 'o';
        pcVar10[0x16] = 'u';
        pcVar10[0x17] = 'p';
        pcVar10[0x18] = '\0';
        pcStack_1e8 = pcVar10;
        if (_DAT_1528d3d68 == 0) {
          puStack_b0 = (undefined8 *)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
          if (puStack_b0 == (undefined8 *)0x0) {
            FUN_1409bc760(0x70);
          }
          pcStack_98 = "Main Thread";
          uStack_90 = 0xb;
          FUN_1407708a0(puStack_b0,&pcStack_98,0x3c);
          lVar11 = _DAT_1528d3d68;
          _DAT_1528d3d68 = (longlong)puStack_b0;
          if (lVar11 != 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11,1);
          }
        }
        if (_DAT_1528d3d70 == (char *)0x0) {
          _DAT_00000000 = 0xdeadc0de;
        }
        puStack_b0 = puStack_58 + 0x18;
        if (*_DAT_1528d3d70 == '\0') {
          _DAT_00000000 = 0xdeadc0de;
        }
        FUN_140772400(puStack_b0,_DAT_1528d3d80,_DAT_1528d3d68,&pcStack_1e8);
        uStack_1b8 = 0;
        uStack_1b0 = 0;
        pcStack_1c8 = (char *)0x0;
        uStack_1c0 = 0;
        pcVar10 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
        if (pcVar10 == (char *)0x0) {
          FUN_1409bc760(0x20);
        }
        uVar7 = s_PlayFabIdentityRefreshTaskGroup_14f572906._23_8_;
        uStack_1b8 = 0x1f;
        uStack_1b0 = 0x1f;
        *(ulonglong *)(pcVar10 + 0xf) =
             CONCAT71(s_PlayFabIdentityRefreshTaskGroup_14f572906._16_7_,
                      s_PlayFabIdentityRefreshTaskGroup_14f572906[0xf]);
        *(undefined8 *)(pcVar10 + 0x17) = uVar7;
        uVar6 = s_PlayFabIdentityRefreshTaskGroup_14f572906._12_4_;
        uVar5 = s_PlayFabIdentityRefreshTaskGroup_14f572906._8_4_;
        uVar4 = s_PlayFabIdentityRefreshTaskGroup_14f572906._4_4_;
        *(undefined4 *)pcVar10 = s_PlayFabIdentityRefreshTaskGroup_14f572906._0_4_;
        *(undefined4 *)(pcVar10 + 4) = uVar4;
        *(undefined4 *)(pcVar10 + 8) = uVar5;
        *(undefined4 *)(pcVar10 + 0xc) = uVar6;
        pcVar10[0x1f] = '\0';
        pcStack_1c8 = pcVar10;
        if (_DAT_1528d3d68 == 0) {
          puStack_a8 = (undefined8 *)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
          if (puStack_a8 == (undefined8 *)0x0) {
            FUN_1409bc760(0x70);
          }
          pcStack_98 = "Main Thread";
          uStack_90 = 0xb;
          FUN_1407708a0(puStack_a8,&pcStack_98,0x3c);
          lVar11 = _DAT_1528d3d68;
          _DAT_1528d3d68 = (longlong)puStack_a8;
          if (lVar11 != 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11,1);
          }
        }
        if (_DAT_1528d3d70 == (char *)0x0) {
          _DAT_00000000 = 0xdeadc0de;
        }
        puStack_a8 = puStack_58 + 0x42;
        if (*_DAT_1528d3d70 == '\0') {
          _DAT_00000000 = 0xdeadc0de;
        }
        FUN_140772400(puStack_a8,_DAT_1528d3d80,_DAT_1528d3d68,&pcStack_1c8);
        puVar9 = puStack_58;
        *(undefined4 *)(puStack_58 + 0x6c) = 0;
        puStack_58[0x6d] = 0;
        puStack_58[0x6e] = 0;
        puStack_58[0x6f] = 0;
        puStack_58[0x70] = 0;
        puStack_58[0x71] = 0;
        puStack_58[0x72] = 0;
        puStack_58[0x73] = 0;
        puStack_58[0x74] = 0;
        puStack_58[0x75] = 0;
        _Mtx_init_in_situ(puStack_58 + 0x6c,0x102);
        puStack_180 = puVar9 + 0x76;
        puVar9[0x76] = 0;
        puVar9[0x77] = 0;
        puVar9[0x78] = 0;
        puVar9[0x79] = 0xf;
        puStack_178 = puVar9 + 0x7a;
        puVar9[0x7a] = 0;
        puVar9[0x7b] = 0;
        puVar9[0x7c] = 0;
        puVar9[0x7d] = 0xf;
        puStack_170 = puVar9 + 0x7e;
        *(undefined1 *)(puVar9 + 0x84) = 0;
        puStack_168 = puVar9 + 0x85;
        puVar9[0x85] = 0;
        puVar9[0x86] = 0;
        puVar9[0x87] = 0;
        puVar9[0x88] = 0xf;
        puStack_160 = puVar9 + 0x89;
        puVar9[0x89] = 0;
        puVar9[0x8a] = 0;
        puVar9[0x8b] = 0;
        puVar9[0x8c] = 0xf;
        puStack_158 = puVar9 + 0x8d;
        puVar9[0x8d] = 0;
        puVar9[0x8e] = 0;
        puVar9[0x8f] = 0;
        puVar9[0x90] = 0xf;
        puStack_150 = puVar9 + 0x91;
        puVar9[0x91] = 0;
        puVar9[0x92] = 0;
        puVar9[0x93] = 0;
        puVar9[0x94] = 0xf;
        puStack_148 = puVar9 + 0x95;
        puVar9[0x95] = 0;
        puVar9[0x96] = 0;
        puVar9[0x97] = 0;
        puVar9[0x98] = 0xf;
        puStack_140 = puVar9 + 0x99;
        puVar9[0x99] = 0;
        puVar9[0x9a] = 0;
        puVar9[0x9b] = 0;
        puVar9[0x9c] = 0xf;
        puVar9[0x9d] = 0;
        puVar9[0x9e] = 0;
        puVar9[0x9f] = 0;
        uVar6 = _UNK_14f10f58c;
        uVar5 = _UNK_14f10f588;
        uVar4 = _UNK_14f10f584;
        *(undefined4 *)(puVar9 + 0xa0) = _DAT_14f10f580;
        *(undefined4 *)((longlong)puVar9 + 0x504) = uVar4;
        *(undefined4 *)(puVar9 + 0xa1) = uVar5;
        *(undefined4 *)((longlong)puVar9 + 0x50c) = uVar6;
        *(undefined2 *)(puVar9 + 0xa2) = 0;
        *(undefined1 *)((longlong)puVar9 + 0x512) = 0;
        *(undefined1 *)((longlong)puVar9 + 0x514) = 0;
        *(undefined4 *)(puVar9 + 0xa3) = 4;
        puStack_120 = puVar9 + 0xa4;
        puVar9[0xab] = 0;
        *(undefined4 *)(puVar9 + 0xac) = 0;
        puStack_138 = puVar9 + 0xad;
        puVar9[0xad] = 0;
        puVar9[0xae] = 0;
        *(undefined1 *)(puVar9 + 0xaf) = 0;
        *(undefined4 *)((longlong)puVar9 + 0x57c) = 5000;
        puVar9[0xb4] = 0;
        puVar9[0xb5] = 0;
        puVar9[0xb2] = 0;
        puVar9[0xb3] = 0;
        puVar9[0xb0] = 0;
        puVar9[0xb1] = 0;
        puStack_130 = puVar9 + 0xb1;
        lVar11 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x68);
        if (lVar11 == 0) {
          FUN_1409bc760(0x68);
        }
        *(longlong *)lVar11 = lVar11;
        *(longlong *)(lVar11 + 8) = lVar11;
        *(longlong *)(lVar11 + 0x10) = lVar11;
        *(undefined2 *)(lVar11 + 0x18) = 0x101;
        puStack_58[0xb4] = lVar11;
        *(undefined4 *)(puStack_58 + 0xb6) = 0;
        if ((char *)puStack_58[0x13] == (char *)0x0) {
          _DAT_00000000 = 0xdeadc0de;
        }
        else if (*(char *)puStack_58[0x13] == '\0') {
          _DAT_00000000 = 0xdeadc0de;
        }
        puStack_128 = puStack_58 + 0xb3;
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_58[0x15],&pcStack_f8);
        FUN_140f8b240(&pcStack_98,&pcStack_f8);
        puVar9 = puStack_58 + 0xb7;
        FUN_140f86f70(puVar9,&pcStack_98);
        puVar8 = puStack_58;
        *puVar9 = &UNK_14f0c1638;
        if (0xf < uStack_e0) {
          uVar12 = uStack_e0 + 1;
          pcVar10 = pcStack_f8;
          if (0xfff < uVar12) {
            pcVar10 = *(char **)(pcStack_f8 + -8);
            if ((char *)0x1f < pcStack_f8 + (-8 - (longlong)pcVar10)) {
                    /* WARNING: Subroutine does not return */
              _invoke_watson(0,0,0,0,0);
            }
            uVar12 = uStack_e0 + 0x28;
          }
          thunk_FUN_140392840(pcVar10,uVar12);
        }
        puStack_110 = puVar8 + 0x110;
        puStack_118 = puVar9;
        FUN_140f83200(puStack_110,puVar9);
        puVar8[0x164] = 0;
        *(undefined4 *)(puVar8 + 0x165) = 0xffffffff;
        puStack_108 = puVar8 + 0x166;
        pcStack_98 = (char *)((ulonglong)pcStack_98 & 0xffffffff00000000);
        FUN_1401281e0(puStack_108,&pcStack_98,&pcStack_f8);
        puVar9 = (undefined8 *)
                 (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x38);
        if (puVar9 == (undefined8 *)0x0) {
          FUN_1409bc760(0x38);
        }
        piVar13 = (int *)(puVar9 + 1);
        puVar9[1] = 0x100000001;
        *puVar9 = &UNK_14efcb970;
        puVar9[3] = 0;
        puVar9[4] = 0;
        puVar9[2] = &UNK_14efcb990;
        puVar9[5] = &UNK_14f090810;
        *(undefined1 *)((longlong)puVar9 + 0x31) = 1;
        LOCK();
        *(int *)(puVar9 + 1) = *(int *)(puVar9 + 1) + 1;
        UNLOCK();
        LOCK();
        *(int *)((longlong)puVar9 + 0xc) = *(int *)((longlong)puVar9 + 0xc) + 1;
        UNLOCK();
        puVar9[3] = puVar9 + 2;
        lVar11 = puVar9[4];
        puVar9[4] = puVar9;
        if (lVar11 != 0) {
          LOCK();
          piVar1 = (int *)(lVar11 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
          }
        }
        LOCK();
        *piVar13 = *piVar13 + -1;
        UNLOCK();
        if (*piVar13 == 0) {
          piVar13 = (int *)((longlong)puVar9 + 0xc);
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar9);
          LOCK();
          *piVar13 = *piVar13 + -1;
          UNLOCK();
          if (*piVar13 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar9);
          }
        }
        puStack_100 = puStack_58 + 0x16e;
        puStack_58[0x16e] = puVar9 + 2;
        puStack_58[0x16f] = puVar9;
        uStack_88 = 0;
        uStack_80 = 0;
        pcStack_98 = (char *)0x0;
        uStack_90 = 0;
        pcVar10 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
        if (pcVar10 == (char *)0x0) {
          FUN_1409bc760(0x20);
        }
        uVar7 = s_PlayFabIdentityCacheTaskGroup_14f57293d._21_8_;
        uStack_88 = 0x1d;
        uStack_80 = 0x1f;
        *(ulonglong *)(pcVar10 + 0xd) =
             CONCAT53(s_PlayFabIdentityCacheTaskGroup_14f57293d._16_5_,
                      s_PlayFabIdentityCacheTaskGroup_14f57293d._13_3_);
        *(undefined8 *)(pcVar10 + 0x15) = uVar7;
        uVar6 = s_PlayFabIdentityCacheTaskGroup_14f57293d._12_4_;
        uVar5 = s_PlayFabIdentityCacheTaskGroup_14f57293d._8_4_;
        uVar4 = s_PlayFabIdentityCacheTaskGroup_14f57293d._4_4_;
        *(undefined4 *)pcVar10 = s_PlayFabIdentityCacheTaskGroup_14f57293d._0_4_;
        *(undefined4 *)(pcVar10 + 4) = uVar4;
        *(undefined4 *)(pcVar10 + 8) = uVar5;
        *(undefined4 *)(pcVar10 + 0xc) = uVar6;
        pcVar10[0x1d] = '\0';
        pcStack_98 = pcVar10;
        if (_DAT_1528d3d68 == 0) {
          puStack_a0 = (undefined8 *)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
          if (puStack_a0 == (undefined8 *)0x0) {
            FUN_1409bc760(0x70);
          }
          pcStack_f8 = "Main Thread";
          uStack_f0 = 0xb;
          FUN_1407708a0(puStack_a0,&pcStack_f8,0x3c);
          lVar11 = _DAT_1528d3d68;
          _DAT_1528d3d68 = (longlong)puStack_a0;
          if (lVar11 != 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11,1);
          }
        }
        if (_DAT_1528d3d90 == (char *)0x0) {
          _DAT_00000000 = 0xdeadc0de;
        }
        puStack_a0 = puStack_58 + 0x170;
        if (*_DAT_1528d3d90 == '\0') {
          _DAT_00000000 = 0xdeadc0de;
        }
        FUN_140772400(puStack_a0,_DAT_1528d3da0,_DAT_1528d3d68,&pcStack_98);
        puVar9 = puStack_58;
        *(undefined1 *)(puStack_58 + 0x19a) = 0;
        pcStack_f8 = (char *)((ulonglong)pcStack_f8 & 0xffffffff00000000);
        FUN_14009b020(puStack_58 + 0x19b,&pcStack_f8,&uStack_59);
        lVar11 = uStack_d0;
        *(undefined4 *)((longlong)puVar9 + 0xd24) = 0;
        puVar9[0x1a3] = 0;
        *(undefined1 *)(puVar9 + 0x1a4) = 0;
        if (uStack_d0 != 0) {
          LOCK();
          piVar13 = (int *)(uStack_d0 + 8);
          *piVar13 = *piVar13 + -1;
          UNLOCK();
          if (*piVar13 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_d0);
            LOCK();
            piVar13 = (int *)(lVar11 + 0xc);
            *piVar13 = *piVar13 + -1;
            UNLOCK();
            if (*piVar13 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
            }
          }
        }
        lVar11 = lStack_70;
        if (lStack_70 != 0) {
          LOCK();
          piVar13 = (int *)(lStack_70 + 8);
          *piVar13 = *piVar13 + -1;
          UNLOCK();
          if (*piVar13 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_70);
            LOCK();
            piVar13 = (int *)(lVar11 + 0xc);
            *piVar13 = *piVar13 + -1;
            UNLOCK();
            if (*piVar13 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
            }
          }
        }
        lVar11 = lStack_c0;
        pcStack_c8 = (char *)0x0;
        lStack_c0 = 0;
        if (lVar11 != 0) {
          LOCK();
          piVar13 = (int *)(lVar11 + 8);
          *piVar13 = *piVar13 + -1;
          UNLOCK();
          if (*piVar13 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
            LOCK();
            piVar13 = (int *)(lVar11 + 0xc);
            *piVar13 = *piVar13 + -1;
            UNLOCK();
            if (*piVar13 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
            }
          }
          lVar11 = lStack_c0;
          uStack_b8 = 0;
          if (lStack_c0 != 0) {
            LOCK();
            piVar13 = (int *)(lStack_c0 + 8);
            *piVar13 = *piVar13 + -1;
            UNLOCK();
            if (*piVar13 == 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_c0);
              LOCK();
              piVar13 = (int *)(lVar11 + 0xc);
              *piVar13 = *piVar13 + -1;
              UNLOCK();
              if (*piVar13 == 0) {
                (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar11);
              }
            }
          }
        }
        return;
      }
    }
  } while (lStack_78 == 0);
  unaff_RSI[2] = 0;
  goto LAB_141cf52a6;
}



// =========================================================
// request: 1422a3a20
// function: FUN_1422a3a20 @ 1422a3a20 (body 1422a3a20..1422a3bc5)
// =========================================================

undefined8 FUN_1422a3a20(longlong param_1,undefined8 param_2)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  ulonglong uVar4;
  longlong lVar5;
  char *pcVar6;
  char *pcStack_88;
  undefined8 uStack_80;
  undefined8 uStack_78;
  ulonglong uStack_70;
  undefined1 auStack_68 [16];
  longlong alStack_58 [5];
  char cStack_29;
  undefined8 uStack_28;
  
  uStack_28 = 0xfffffffffffffffe;
  uStack_80 = 0;
  pcStack_88 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcStack_88 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar3 = s_PrimaryPlayFabId_14f604b6c._12_4_;
  uVar2 = s_PrimaryPlayFabId_14f604b6c._8_4_;
  uVar1 = s_PrimaryPlayFabId_14f604b6c._4_4_;
  uStack_78 = 0x10;
  uStack_70 = 0x1f;
  *(undefined4 *)pcStack_88 = s_PrimaryPlayFabId_14f604b6c._0_4_;
  *(undefined4 *)(pcStack_88 + 4) = uVar1;
  *(undefined4 *)(pcStack_88 + 8) = uVar2;
  *(undefined4 *)(pcStack_88 + 0xc) = uVar3;
  pcStack_88[0x10] = '\0';
  cStack_29 = *(char *)(param_1 + 0x88);
  if (cStack_29 == '\x01') {
    FUN_14e931a80(alStack_58,&DAT_14f8479d6);
    FUN_14e933490(param_1 + 0x58,auStack_68,&pcStack_88,alStack_58);
    FUN_14e931e50(alStack_58);
  }
  else {
    FUN_14e931a80(auStack_68,&DAT_14f8479d6);
  }
  alStack_58[0] = 0;
  alStack_58[1] = 0;
  alStack_58[2] = 0;
  alStack_58[3] = 0xf;
  FUN_14e9325f0(auStack_68,param_2,alStack_58);
  if (0xf < (ulonglong)alStack_58[3]) {
    uVar4 = alStack_58[3] + 1;
    lVar5 = alStack_58[0];
    if (0xfff < uVar4) {
      lVar5 = *(longlong *)(alStack_58[0] + -8);
      if (0x1f < (ulonglong)((alStack_58[0] + -8) - lVar5)) goto LAB_1422a3bac;
      uVar4 = alStack_58[3] + 0x28;
    }
    thunk_FUN_140392840(lVar5,uVar4);
  }
  FUN_14e931e50(auStack_68);
  if (0xf < uStack_70) {
    uVar4 = uStack_70 + 1;
    pcVar6 = pcStack_88;
    if (0xfff < uVar4) {
      pcVar6 = *(char **)(pcStack_88 + -8);
      if ((char *)0x1f < pcStack_88 + (-8 - (longlong)pcVar6)) {
LAB_1422a3bac:
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      uVar4 = uStack_70 + 0x28;
    }
    thunk_FUN_140392840(pcVar6,uVar4);
  }
  return param_2;
}



// =========================================================
// request: 1429174d0
// function: FUN_1429174d0 @ 1429174d0 (body 1429174d0..142918043)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

ulonglong * FUN_1429174d0(ulonglong *param_1,longlong param_2)

{
  int *piVar1;
  undefined8 uVar2;
  code *pcVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  char cVar8;
  char cVar9;
  int iVar10;
  char *pcVar11;
  undefined8 *puVar12;
  ulonglong uVar13;
  longlong lVar14;
  ulonglong *puVar15;
  undefined8 *******pppppppuVar16;
  ulonglong uVar17;
  longlong lVar18;
  char *pcStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  ulonglong uStack_110;
  char *pcStack_108;
  undefined8 uStack_100;
  undefined8 uStack_f8;
  ulonglong uStack_f0;
  char *pcStack_e8;
  undefined8 uStack_e0;
  undefined8 uStack_d8;
  ulonglong uStack_d0;
  char *pcStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  ulonglong uStack_b0;
  char *pcStack_a8;
  undefined8 uStack_a0;
  undefined8 uStack_98;
  ulonglong uStack_90;
  undefined8 *******pppppppuStack_80;
  char cStack_78;
  char *pcStack_70;
  ulonglong uStack_68;
  undefined8 uStack_60;
  int iStack_54;
  undefined8 uStack_50;
  
  uStack_50 = 0xfffffffffffffffe;
  lVar14 = *(longlong *)(param_2 + 8);
  cVar8 = FUN_144d4ef90(*(undefined8 *)(lVar14 + 0xd60));
  if (cVar8 == '\0') {
    param_1[1] = 0;
    pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
    if (pcVar11 == (char *)0x0) {
      FUN_1409bc760(0x20);
    }
    *param_1 = (ulonglong)pcVar11;
    param_1[2] = 0x1a;
    param_1[3] = 0x1f;
    uVar2 = s_thirdPartyWorld_comingSoon_14f584cef._18_8_;
    *(ulonglong *)(pcVar11 + 10) =
         CONCAT26(s_thirdPartyWorld_comingSoon_14f584cef._16_2_,
                  s_thirdPartyWorld_comingSoon_14f584cef._10_6_);
    *(undefined8 *)(pcVar11 + 0x12) = uVar2;
    uVar2 = CONCAT62(s_thirdPartyWorld_comingSoon_14f584cef._10_6_,
                     s_thirdPartyWorld_comingSoon_14f584cef._8_2_);
    *(undefined8 *)pcVar11 = s_thirdPartyWorld_comingSoon_14f584cef._0_8_;
    *(undefined8 *)(pcVar11 + 8) = uVar2;
    pcVar11[0x1a] = '\0';
    return param_1;
  }
  cVar8 = FUN_140cfcec0(*(undefined8 *)(lVar14 + 0xbf0));
  if (cVar8 != '\0') {
    func_0x00014e943628(&DAT_1528c1250);
    LOCK();
    _DAT_1528c12b0 = _DAT_1528c12b0 + 1;
    UNLOCK();
    func_0x00014e94364c(&DAT_1528c1250);
    if ((_DAT_1528c12b8 == (char *)0x0) || (*_DAT_1528c12b8 != '\x01')) goto LAB_142918037;
    if (_DAT_1528c12c0 == 0) {
      lVar18 = 0;
    }
    else {
      LOCK();
      *(int *)(_DAT_1528c12c0 + 8) = *(int *)(_DAT_1528c12c0 + 8) + 1;
      UNLOCK();
      lVar18 = _DAT_1528c12c0;
    }
    pppppppuStack_80 = (undefined8 *******)&DAT_1528c1250;
    cStack_78 = '\x01';
    uStack_60 = _DAT_1528c12c8;
    if ((_DAT_1528c12b8 != (char *)0x0) && (*_DAT_1528c12b8 == '\0')) {
      _DAT_00000000 = 0xdeadc0de;
    }
    pcStack_70 = _DAT_1528c12b8;
    uStack_68 = lVar18;
    iVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    pcStack_70 = (char *)0x0;
    uStack_68 = 0;
    if (lVar18 != 0) {
      LOCK();
      piVar1 = (int *)(lVar18 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar18);
        LOCK();
        piVar1 = (int *)(lVar18 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar18);
        }
      }
      uVar13 = uStack_68;
      uStack_60 = 0;
      if (uStack_68 != 0) {
        LOCK();
        piVar1 = (int *)(uStack_68 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uStack_68);
          LOCK();
          piVar1 = (int *)(uVar13 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(uVar13);
          }
        }
      }
    }
    if (cStack_78 == '\x01') {
      FUN_1403b1f00(pppppppuStack_80);
    }
    cVar8 = FUN_144d2dfb0(*(undefined8 *)(lVar14 + 0xd60),iVar10);
    if (cVar8 == '\0') {
      param_1[1] = 0;
      if (iVar10 == 0) {
        pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
        if (pcVar11 == (char *)0x0) {
          FUN_1409bc760(0x30);
        }
        *param_1 = (ulonglong)pcVar11;
        param_1[2] = 0x2a;
        param_1[3] = 0x2f;
        uVar2 = s_thirdPartyConsole_notsignedin_ne_14f592ded._34_8_;
        *(ulonglong *)(pcVar11 + 0x1a) =
             CONCAT26(s_thirdPartyConsole_notsignedin_ne_14f592ded._32_2_,
                      s_thirdPartyConsole_notsignedin_ne_14f592ded._26_6_);
        *(undefined8 *)(pcVar11 + 0x22) = uVar2;
        uVar2 = CONCAT62(s_thirdPartyConsole_notsignedin_ne_14f592ded._26_6_,
                         s_thirdPartyConsole_notsignedin_ne_14f592ded._24_2_);
        *(undefined8 *)(pcVar11 + 0x10) = s_thirdPartyConsole_notsignedin_ne_14f592ded._16_8_;
        *(undefined8 *)(pcVar11 + 0x18) = uVar2;
        uVar2 = s_thirdPartyConsole_notsignedin_ne_14f592ded._8_8_;
        *(undefined8 *)pcVar11 = s_thirdPartyConsole_notsignedin_ne_14f592ded._0_8_;
        *(undefined8 *)(pcVar11 + 8) = uVar2;
        pcVar11[0x2a] = '\0';
        return param_1;
      }
      pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
      if (pcVar11 == (char *)0x0) {
        FUN_1409bc760(0x40);
      }
      *param_1 = (ulonglong)pcVar11;
      param_1[2] = 0x36;
      param_1[3] = 0x3f;
      uVar2 = s_thirdPartyConsole_notsignedin_ne_14f592e18._40_8_;
      *(undefined8 *)(pcVar11 + 0x20) = s_thirdPartyConsole_notsignedin_ne_14f592e18._32_8_;
      *(undefined8 *)(pcVar11 + 0x28) = uVar2;
      uVar2 = s_thirdPartyConsole_notsignedin_ne_14f592e18._24_8_;
      *(undefined8 *)(pcVar11 + 0x10) = s_thirdPartyConsole_notsignedin_ne_14f592e18._16_8_;
      *(undefined8 *)(pcVar11 + 0x18) = uVar2;
      uVar2 = s_thirdPartyConsole_notsignedin_ne_14f592e18._8_8_;
      *(undefined8 *)pcVar11 = s_thirdPartyConsole_notsignedin_ne_14f592e18._0_8_;
      *(undefined8 *)(pcVar11 + 8) = uVar2;
      pcVar11[0x2e] = 'o';
      pcVar11[0x2f] = 'r';
      pcVar11[0x30] = 'k';
      pcVar11[0x31] = 'L';
      pcVar11[0x32] = 'o';
      pcVar11[0x33] = 'g';
      pcVar11[0x34] = 'i';
      pcVar11[0x35] = 'n';
      pcVar11[0x36] = '\0';
      return param_1;
    }
    cVar8 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    cVar9 = FUN_144d2dfb0(*(undefined8 *)(lVar14 + 0xd60),0);
    if (cVar8 != '\0') {
      param_1[1] = 0;
      pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
      if (pcVar11 == (char *)0x0) {
        FUN_1409bc760(0x30);
      }
      *param_1 = (ulonglong)pcVar11;
      param_1[2] = 0x28;
      param_1[3] = 0x2f;
      uVar2 = s_thirdPartyConsole_notsignedin_se_14f6096ba._24_8_;
      *(undefined8 *)(pcVar11 + 0x10) = s_thirdPartyConsole_notsignedin_se_14f6096ba._16_8_;
      *(undefined8 *)(pcVar11 + 0x18) = uVar2;
      uVar2 = s_thirdPartyConsole_notsignedin_se_14f6096ba._8_8_;
      *(undefined8 *)pcVar11 = s_thirdPartyConsole_notsignedin_se_14f6096ba._0_8_;
      *(undefined8 *)(pcVar11 + 8) = uVar2;
      pcVar11[0x20] = 'r';
      pcVar11[0x21] = 'v';
      pcVar11[0x22] = 'e';
      pcVar11[0x23] = 'r';
      pcVar11[0x24] = 's';
      pcVar11[0x25] = 'T';
      pcVar11[0x26] = 'a';
      pcVar11[0x27] = 'b';
      pcVar11[0x28] = '\0';
      return param_1;
    }
    if (cVar9 == '\0') {
      param_1[1] = 0;
      pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
      if (pcVar11 == (char *)0x0) {
        FUN_1409bc760(0x20);
      }
      *param_1 = (ulonglong)pcVar11;
      param_1[2] = 0x19;
      param_1[3] = 0x1f;
      uVar2 = s_networkWorld_no_xbl_label_14f5a4140._17_8_;
      *(ulonglong *)(pcVar11 + 9) =
           CONCAT17(s_networkWorld_no_xbl_label_14f5a4140[0x10],
                    s_networkWorld_no_xbl_label_14f5a4140._9_7_);
      *(undefined8 *)(pcVar11 + 0x11) = uVar2;
      uVar2 = CONCAT71(s_networkWorld_no_xbl_label_14f5a4140._9_7_,
                       s_networkWorld_no_xbl_label_14f5a4140[8]);
      *(undefined8 *)pcVar11 = s_networkWorld_no_xbl_label_14f5a4140._0_8_;
      *(undefined8 *)(pcVar11 + 8) = uVar2;
      pcVar11[0x19] = '\0';
      return param_1;
    }
  }
  pcVar11 = *(char **)(*(longlong *)(lVar14 + 0xd60) + 0x48);
  if (pcVar11 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  if (*pcVar11 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  puVar12 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(*puVar12,&iStack_54);
  if (iStack_54 == 0) {
    cVar8 = FUN_144d59230(*(undefined8 *)(lVar14 + 0xd48));
    if (cVar8 == '\0') {
      param_1[1] = 0;
      pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
      if (pcVar11 == (char *)0x0) {
        FUN_1409bc760(0x20);
      }
      *param_1 = (ulonglong)pcVar11;
      param_1[2] = 0x1c;
      param_1[3] = 0x1f;
      uVar2 = s_thirdPartyWorld_notConnected_14f5f3397._20_8_;
      *(ulonglong *)(pcVar11 + 0xc) =
           CONCAT44(s_thirdPartyWorld_notConnected_14f5f3397._16_4_,
                    s_thirdPartyWorld_notConnected_14f5f3397._12_4_);
      *(undefined8 *)(pcVar11 + 0x14) = uVar2;
      uVar2 = CONCAT44(s_thirdPartyWorld_notConnected_14f5f3397._12_4_,
                       s_thirdPartyWorld_notConnected_14f5f3397._8_4_);
      *(undefined8 *)pcVar11 = s_thirdPartyWorld_notConnected_14f5f3397._0_8_;
      *(undefined8 *)(pcVar11 + 8) = uVar2;
      pcVar11[0x1c] = '\0';
    }
    else {
      cVar8 = FUN_144d480c0(*(undefined8 *)(lVar14 + 0xd48));
      param_1[1] = 0;
      if (cVar8 == '\0') {
        pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
        if (pcVar11 == (char *)0x0) {
          FUN_1409bc760(0x20);
        }
        *param_1 = (ulonglong)pcVar11;
        param_1[2] = 0x1e;
        param_1[3] = 0x1f;
        uVar2 = s_disconnectionScreen_noInternet_14f53d0c9._22_8_;
        *(ulonglong *)(pcVar11 + 0xe) =
             CONCAT62(s_disconnectionScreen_noInternet_14f53d0c9._16_6_,
                      s_disconnectionScreen_noInternet_14f53d0c9._14_2_);
        *(undefined8 *)(pcVar11 + 0x16) = uVar2;
        uVar2 = CONCAT26(s_disconnectionScreen_noInternet_14f53d0c9._14_2_,
                         s_disconnectionScreen_noInternet_14f53d0c9._8_6_);
        *(undefined8 *)pcVar11 = s_disconnectionScreen_noInternet_14f53d0c9._0_8_;
        *(undefined8 *)(pcVar11 + 8) = uVar2;
        pcVar11[0x1e] = '\0';
      }
      else {
        pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
        if (pcVar11 == (char *)0x0) {
          FUN_1409bc760(0x30);
        }
        *param_1 = (ulonglong)pcVar11;
        param_1[2] = 0x22;
        param_1[3] = 0x2f;
        uVar2 = s_thirdPartyWorld_featuredComingSo_14f584d0a._24_8_;
        *(undefined8 *)(pcVar11 + 0x10) = s_thirdPartyWorld_featuredComingSo_14f584d0a._16_8_;
        *(undefined8 *)(pcVar11 + 0x18) = uVar2;
        uVar2 = s_thirdPartyWorld_featuredComingSo_14f584d0a._8_8_;
        *(undefined8 *)pcVar11 = s_thirdPartyWorld_featuredComingSo_14f584d0a._0_8_;
        *(undefined8 *)(pcVar11 + 8) = uVar2;
        pcVar11[0x20] = 'o';
        pcVar11[0x21] = 'n';
        pcVar11[0x22] = '\0';
      }
    }
  }
  else {
    uStack_118 = 0;
    uStack_110 = 0;
    pcStack_128 = (char *)0x0;
    uStack_120 = 0;
    pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
    if (pcVar11 == (char *)0x0) {
      FUN_1409bc760(0x40);
    }
    uVar2 = s_networkWorld_multiplayerPrivileg_14f5c99f4._50_8_;
    uStack_118 = 0x3a;
    uStack_110 = 0x3f;
    *(ulonglong *)(pcVar11 + 0x2a) =
         CONCAT26(s_networkWorld_multiplayerPrivileg_14f5c99f4._48_2_,
                  s_networkWorld_multiplayerPrivileg_14f5c99f4._42_6_);
    *(undefined8 *)(pcVar11 + 0x32) = uVar2;
    uVar2 = CONCAT62(s_networkWorld_multiplayerPrivileg_14f5c99f4._42_6_,
                     s_networkWorld_multiplayerPrivileg_14f5c99f4._40_2_);
    *(undefined8 *)(pcVar11 + 0x20) = s_networkWorld_multiplayerPrivileg_14f5c99f4._32_8_;
    *(undefined8 *)(pcVar11 + 0x28) = uVar2;
    uVar2 = s_networkWorld_multiplayerPrivileg_14f5c99f4._24_8_;
    *(undefined8 *)(pcVar11 + 0x10) = s_networkWorld_multiplayerPrivileg_14f5c99f4._16_8_;
    *(undefined8 *)(pcVar11 + 0x18) = uVar2;
    uVar6 = s_networkWorld_multiplayerPrivileg_14f5c99f4._12_4_;
    uVar5 = s_networkWorld_multiplayerPrivileg_14f5c99f4._8_4_;
    uVar4 = s_networkWorld_multiplayerPrivileg_14f5c99f4._4_4_;
    *(undefined4 *)pcVar11 = s_networkWorld_multiplayerPrivileg_14f5c99f4._0_4_;
    *(undefined4 *)(pcVar11 + 4) = uVar4;
    *(undefined4 *)(pcVar11 + 8) = uVar5;
    *(undefined4 *)(pcVar11 + 0xc) = uVar6;
    pcVar11[0x3a] = '\0';
    uVar2 = *(undefined8 *)(lVar14 + 0xd60);
    uStack_f8 = 0;
    uStack_f0 = 0;
    pcStack_108 = (char *)0x0;
    uStack_100 = 0;
    pcStack_128 = pcVar11;
    pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
    if (pcVar11 == (char *)0x0) {
      FUN_1409bc760(0x30);
    }
    uVar7 = s_networkWorld_multiplayerPrivileg_14f5801e3._33_8_;
    uStack_f8 = 0x29;
    uStack_f0 = 0x2f;
    *(ulonglong *)(pcVar11 + 0x19) =
         CONCAT17(s_networkWorld_multiplayerPrivileg_14f5801e3[0x20],
                  s_networkWorld_multiplayerPrivileg_14f5801e3._25_7_);
    *(undefined8 *)(pcVar11 + 0x21) = uVar7;
    uVar7 = CONCAT71(s_networkWorld_multiplayerPrivileg_14f5801e3._25_7_,
                     s_networkWorld_multiplayerPrivileg_14f5801e3[0x18]);
    *(undefined8 *)(pcVar11 + 0x10) = s_networkWorld_multiplayerPrivileg_14f5801e3._16_8_;
    *(undefined8 *)(pcVar11 + 0x18) = uVar7;
    uVar7 = s_networkWorld_multiplayerPrivileg_14f5801e3._8_8_;
    *(undefined8 *)pcVar11 = s_networkWorld_multiplayerPrivileg_14f5801e3._0_8_;
    *(undefined8 *)(pcVar11 + 8) = uVar7;
    pcVar11[0x29] = '\0';
    uStack_d8 = 0;
    uStack_d0 = 0;
    pcStack_e8 = (char *)0x0;
    uStack_e0 = 0;
    pcStack_108 = pcVar11;
    pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
    if (pcVar11 == (char *)0x0) {
      FUN_1409bc760(0x20);
    }
    uVar7 = s_disconnectionScreen_noInternet_14f53d0c9._22_8_;
    uStack_d8 = 0x1e;
    uStack_d0 = 0x1f;
    *(ulonglong *)(pcVar11 + 0xe) =
         CONCAT62(s_disconnectionScreen_noInternet_14f53d0c9._16_6_,
                  s_disconnectionScreen_noInternet_14f53d0c9._14_2_);
    *(undefined8 *)(pcVar11 + 0x16) = uVar7;
    uVar7 = CONCAT26(s_disconnectionScreen_noInternet_14f53d0c9._14_2_,
                     s_disconnectionScreen_noInternet_14f53d0c9._8_6_);
    *(undefined8 *)pcVar11 = s_disconnectionScreen_noInternet_14f53d0c9._0_8_;
    *(undefined8 *)(pcVar11 + 8) = uVar7;
    pcVar11[0x1e] = '\0';
    uStack_b8 = 0;
    uStack_b0 = 0;
    pcStack_c8 = (char *)0x0;
    uStack_c0 = 0;
    pcStack_e8 = pcVar11;
    pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x40);
    if (pcVar11 == (char *)0x0) {
      FUN_1409bc760(0x40);
    }
    uStack_b8 = 0x33;
    uStack_b0 = 0x3f;
    *(undefined4 *)(pcVar11 + 0x2f) = s_networkWorld_multiplayerPrivileg_14f514b4e._47_4_;
    uVar7 = CONCAT17(s_networkWorld_multiplayerPrivileg_14f514b4e[0x2f],
                     s_networkWorld_multiplayerPrivileg_14f514b4e._40_7_);
    *(undefined8 *)(pcVar11 + 0x20) = s_networkWorld_multiplayerPrivileg_14f514b4e._32_8_;
    *(undefined8 *)(pcVar11 + 0x28) = uVar7;
    uVar7 = s_networkWorld_multiplayerPrivileg_14f514b4e._24_8_;
    *(undefined8 *)(pcVar11 + 0x10) = s_networkWorld_multiplayerPrivileg_14f514b4e._16_8_;
    *(undefined8 *)(pcVar11 + 0x18) = uVar7;
    uVar7 = s_networkWorld_multiplayerPrivileg_14f514b4e._8_8_;
    *(undefined8 *)pcVar11 = s_networkWorld_multiplayerPrivileg_14f514b4e._0_8_;
    *(undefined8 *)(pcVar11 + 8) = uVar7;
    pcVar11[0x33] = '\0';
    uStack_98 = 0;
    uStack_90 = 0;
    pcStack_a8 = (char *)0x0;
    uStack_a0 = 0;
    pcStack_c8 = pcVar11;
    pcVar11 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
    if (pcVar11 == (char *)0x0) {
      FUN_1409bc760(0x30);
    }
    uVar7 = s_networkWorld_multiplayerPrivileg_14f5fab5e._33_8_;
    uStack_98 = 0x29;
    uStack_90 = 0x2f;
    *(ulonglong *)(pcVar11 + 0x19) =
         CONCAT17(s_networkWorld_multiplayerPrivileg_14f5fab5e[0x20],
                  s_networkWorld_multiplayerPrivileg_14f5fab5e._25_7_);
    *(undefined8 *)(pcVar11 + 0x21) = uVar7;
    uVar7 = CONCAT71(s_networkWorld_multiplayerPrivileg_14f5fab5e._25_7_,
                     s_networkWorld_multiplayerPrivileg_14f5fab5e[0x18]);
    *(undefined8 *)(pcVar11 + 0x10) = s_networkWorld_multiplayerPrivileg_14f5fab5e._16_8_;
    *(undefined8 *)(pcVar11 + 0x18) = uVar7;
    uVar6 = s_networkWorld_multiplayerPrivileg_14f5fab5e._12_4_;
    uVar5 = s_networkWorld_multiplayerPrivileg_14f5fab5e._8_4_;
    uVar4 = s_networkWorld_multiplayerPrivileg_14f5fab5e._4_4_;
    *(undefined4 *)pcVar11 = s_networkWorld_multiplayerPrivileg_14f5fab5e._0_4_;
    *(undefined4 *)(pcVar11 + 4) = uVar4;
    *(undefined4 *)(pcVar11 + 8) = uVar5;
    *(undefined4 *)(pcVar11 + 0xc) = uVar6;
    pcVar11[0x29] = '\0';
    pcStack_a8 = pcVar11;
    FUN_144d4e2d0(uVar2,&pppppppuStack_80,&iStack_54,&pcStack_128,&pcStack_a8,&pcStack_c8,
                  &pcStack_e8,&pcStack_108);
    if (0xf < uStack_90) {
      uVar13 = uStack_90 + 1;
      pcVar11 = pcStack_a8;
      if (0xfff < uVar13) {
        pcVar11 = *(char **)(pcStack_a8 + -8);
        if ((char *)0x1f < pcStack_a8 + (-8 - (longlong)pcVar11)) goto LAB_142918017;
        uVar13 = uStack_90 + 0x28;
      }
      thunk_FUN_140392840(pcVar11,uVar13);
    }
    if (0xf < uStack_b0) {
      uVar13 = uStack_b0 + 1;
      pcVar11 = pcStack_c8;
      if (0xfff < uVar13) {
        pcVar11 = *(char **)(pcStack_c8 + -8);
        if ((char *)0x1f < pcStack_c8 + (-8 - (longlong)pcVar11)) goto LAB_142918017;
        uVar13 = uStack_b0 + 0x28;
      }
      thunk_FUN_140392840(pcVar11,uVar13);
    }
    if (0xf < uStack_d0) {
      uVar13 = uStack_d0 + 1;
      pcVar11 = pcStack_e8;
      if (0xfff < uVar13) {
        pcVar11 = *(char **)(pcStack_e8 + -8);
        if ((char *)0x1f < pcStack_e8 + (-8 - (longlong)pcVar11)) goto LAB_142918017;
        uVar13 = uStack_d0 + 0x28;
      }
      thunk_FUN_140392840(pcVar11,uVar13);
    }
    if (0xf < uStack_f0) {
      uVar13 = uStack_f0 + 1;
      pcVar11 = pcStack_108;
      if (0xfff < uVar13) {
        pcVar11 = *(char **)(pcStack_108 + -8);
        if ((char *)0x1f < pcStack_108 + (-8 - (longlong)pcVar11)) goto LAB_142918017;
        uVar13 = uStack_f0 + 0x28;
      }
      thunk_FUN_140392840(pcVar11,uVar13);
    }
    pcVar11 = pcStack_70;
    param_1[2] = 0;
    param_1[3] = 0;
    *param_1 = 0;
    param_1[1] = 0;
    pppppppuVar16 = &pppppppuStack_80;
    if (0xf < uStack_68) {
      pppppppuVar16 = pppppppuStack_80;
    }
    if ((longlong)pcStack_70 < 0) {
      FUN_140075720();
LAB_142918037:
      FUN_1403b1f00(&DAT_1528c1250);
      pcVar3 = (code *)swi(3);
      puVar15 = (ulonglong *)(*pcVar3)();
      return puVar15;
    }
    if (pcStack_70 < 0x10) {
      param_1[2] = (ulonglong)pcStack_70;
      param_1[3] = 0xf;
      uVar4 = *(undefined4 *)((longlong)pppppppuVar16 + 4);
      uVar5 = *(undefined4 *)(pppppppuVar16 + 1);
      uVar6 = *(undefined4 *)((longlong)pppppppuVar16 + 0xc);
      *(undefined4 *)param_1 = *(undefined4 *)pppppppuVar16;
      *(undefined4 *)((longlong)param_1 + 4) = uVar4;
      *(undefined4 *)(param_1 + 1) = uVar5;
      *(undefined4 *)((longlong)param_1 + 0xc) = uVar6;
    }
    else {
      uVar17 = (ulonglong)pcStack_70 | 0xf;
      uVar13 = 0x16;
      if (0x16 < uVar17) {
        uVar13 = uVar17;
      }
      if (uVar17 < 0xfff) {
        uVar17 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar13 + 1);
        if (uVar17 == 0) {
          FUN_1409bc760(uVar13 + 1);
          uVar17 = 0;
        }
      }
      else {
        lVar14 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar13 + 0x28);
        if (lVar14 == 0) {
          FUN_1409bc760(uVar13 + 0x28);
        }
        uVar17 = lVar14 + 0x27U & 0xffffffffffffffe0;
        *(longlong *)(uVar17 - 8) = lVar14;
      }
      *param_1 = uVar17;
      param_1[2] = (ulonglong)pcVar11;
      param_1[3] = uVar13;
      memcpy(uVar17,pppppppuVar16,(longlong)pcVar11 + 1);
    }
    if (0xf < uStack_68) {
      uVar13 = uStack_68 + 1;
      pppppppuVar16 = pppppppuStack_80;
      if (0xfff < uVar13) {
        pppppppuVar16 = (undefined8 *******)pppppppuStack_80[-1];
        if ((undefined *)0x1f <
            (undefined *)((longlong)pppppppuStack_80 + (-8 - (longlong)pppppppuVar16)))
        goto LAB_142918017;
        uVar13 = uStack_68 + 0x28;
      }
      thunk_FUN_140392840(pppppppuVar16,uVar13);
    }
    if (0xf < uStack_110) {
      uVar13 = uStack_110 + 1;
      pcVar11 = pcStack_128;
      if (0xfff < uVar13) {
        pcVar11 = *(char **)(pcStack_128 + -8);
        if ((char *)0x1f < pcStack_128 + (-8 - (longlong)pcVar11)) {
LAB_142918017:
                    /* WARNING: Subroutine does not return */
          _invoke_watson(0,0,0,0,0);
        }
        uVar13 = uStack_110 + 0x28;
      }
      thunk_FUN_140392840(pcVar11,uVar13);
    }
  }
  return param_1;
}



// =========================================================
// request: 1454de630
// function: FUN_1454de630 @ 1454de630 (body 1454de630..1454df405)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_1454de630(undefined8 *param_1,undefined8 param_2,longlong param_3)

{
  int *piVar1;
  char cVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  longlong lVar6;
  ulonglong uVar7;
  undefined1 *puVar8;
  char *pcVar9;
  longlong lVar10;
  ulonglong uVar11;
  ulonglong uVar12;
  ulonglong uVar13;
  longlong lVar14;
  undefined1 *puVar15;
  longlong *plVar16;
  code *pcVar17;
  ulonglong uVar18;
  int *piVar19;
  undefined8 *puVar20;
  undefined8 uStack_208;
  undefined8 uStack_200;
  undefined8 uStack_1f8;
  int aiStack_1e8 [2];
  undefined *puStack_1e0;
  undefined8 *puStack_1d8;
  undefined8 *puStack_1d0;
  undefined8 *puStack_1c8;
  undefined8 *puStack_1c0;
  undefined8 *puStack_1b8;
  undefined8 *puStack_1b0;
  undefined8 *puStack_1a8;
  undefined8 *puStack_1a0;
  undefined8 *puStack_198;
  undefined8 *puStack_190;
  longlong *plStack_188;
  undefined8 *puStack_180;
  undefined *puStack_178;
  char *pcStack_170;
  char *pcStack_168;
  longlong lStack_160;
  undefined8 uStack_158;
  longlong lStack_138;
  longlong *plStack_130;
  undefined8 uStack_128;
  undefined8 uStack_120;
  undefined8 uStack_118;
  undefined8 uStack_110;
  char *pcStack_108;
  longlong lStack_100;
  longlong lStack_f8;
  ulonglong uStack_f0;
  byte bStack_e8;
  undefined1 uStack_e7;
  undefined1 uStack_e6;
  undefined1 uStack_e5;
  undefined4 uStack_e4;
  undefined4 uStack_e0;
  undefined4 uStack_dc;
  undefined8 uStack_d8;
  undefined8 uStack_d0;
  undefined8 uStack_c8;
  undefined8 uStack_c0;
  undefined8 uStack_b8;
  undefined8 uStack_b0;
  longlong *plStack_a8;
  undefined8 *puStack_a0;
  undefined8 uStack_98;
  undefined8 uStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined8 *puStack_70;
  undefined8 *puStack_68;
  undefined8 uStack_60;
  
  uStack_60 = 0xfffffffffffffffe;
  lStack_138 = param_3;
  func_0x00014e943628(&DAT_1528c1508);
  LOCK();
  _DAT_1528c1568 = _DAT_1528c1568 + 1;
  UNLOCK();
  func_0x00014e94364c(&DAT_1528c1508);
  if ((_DAT_1528c1570 == (char *)0x0) || (*_DAT_1528c1570 != '\x01')) goto LAB_1454df3f9;
  if (_DAT_1528c1578 == 0) {
    lVar14 = 0;
  }
  else {
    LOCK();
    *(int *)(_DAT_1528c1578 + 8) = *(int *)(_DAT_1528c1578 + 8) + 1;
    UNLOCK();
    lVar14 = _DAT_1528c1578;
  }
  puStack_178 = &DAT_1528c1508;
  pcStack_170 = (char *)CONCAT71(pcStack_170._1_7_,1);
  uStack_158 = _DAT_1528c1580;
  if ((_DAT_1528c1570 != (char *)0x0) && (*_DAT_1528c1570 == '\0')) {
    _DAT_00000000 = 0xdeadc0de;
  }
  pcStack_168 = _DAT_1528c1570;
  lStack_160 = lVar14;
  uVar4 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  puVar5 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x368);
  if (puVar5 == (undefined8 *)0x0) {
    FUN_1409bc760(0x368);
  }
  puVar5[1] = 0x100000001;
  *puVar5 = &UNK_14f0ea970;
  puVar5[2] = &UNK_14f252db0;
  puStack_1c8 = puVar5 + 3;
  puVar5[3] = &UNK_14effbe40;
  puStack_70 = puVar5 + 4;
  puVar5[4] = 0;
  puVar5[5] = 0;
  *(undefined1 *)(puVar5 + 6) = 0;
  puStack_68 = puVar5;
  FUN_140331cd0(puStack_1c8,_DAT_14eec8060);
  puVar5[7] = 0;
  puVar5[8] = 0;
  puVar5[2] = &UNK_14f251cc0;
  puVar5[3] = &UNK_14f251e40;
  puVar5[9] = param_2;
  puVar5[10] = uVar4;
  puStack_70 = puVar5 + 0xb;
  puVar5[0xb] = 0;
  puVar5[0xc] = 0;
  puVar5[0xd] = 0;
  puVar5[0xe] = 0xf;
  plStack_a8 = puVar5 + 0xf;
  puVar5[0xf] = 0;
  puVar5[0x10] = 0;
  puVar5[0x11] = 0;
  puVar5[0x12] = 0xf;
  plStack_130 = puVar5 + 0x13;
  puVar5[0x13] = 0;
  puVar5[0x14] = 0;
  puVar5[0x15] = 0;
  puVar5[0x16] = 0xf;
  *(undefined4 *)(puVar5 + 0x17) = 0;
  *(undefined4 *)(puVar5 + 0x18) = 0;
  puVar5[0x1f] = 0;
  puVar5[0x20] = 0;
  puVar5[0x1d] = 0;
  puVar5[0x1e] = 0;
  puVar5[0x1b] = 0;
  puVar5[0x1c] = 0;
  puVar5[0x19] = 0;
  puVar5[0x1a] = 0;
  puVar5[0x21] = 0;
  _Mtx_init_in_situ(puVar5 + 0x18,2);
  puVar5[0x22] = 0;
  puVar5[0x23] = 0;
  lVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x50);
  if (lVar6 == 0) {
    FUN_1409bc760(0x50);
  }
  puVar5 = puStack_68;
  puStack_1c0 = puStack_68 + 0x22;
  *(longlong *)lVar6 = lVar6;
  *(longlong *)(lVar6 + 8) = lVar6;
  *(longlong *)(lVar6 + 0x10) = lVar6;
  *(undefined2 *)(lVar6 + 0x18) = 0x101;
  puStack_68[0x22] = lVar6;
  puStack_68[0x24] = 0;
  *(undefined4 *)(puStack_68 + 0x25) = 0;
  puStack_68[0x26] = 0;
  puStack_68[0x27] = 0;
  puStack_68[0x28] = 0;
  puStack_68[0x29] = 0;
  puStack_68[0x2a] = 0;
  puStack_68[0x2b] = 0;
  puStack_68[0x2c] = 0;
  puStack_68[0x2d] = 0;
  puStack_68[0x2e] = 0;
  _Mtx_init_in_situ(puStack_68 + 0x25,2);
  puStack_1a8 = puVar5 + 0x2f;
  puVar5[0x36] = 0;
  *(undefined4 *)(puVar5 + 0x37) = 0;
  puVar5[0x38] = 0;
  puVar5[0x39] = 0;
  puVar5[0x3a] = 0;
  puVar5[0x3b] = 0;
  puVar5[0x3c] = 0;
  puVar5[0x3d] = 0;
  puVar5[0x3e] = 0;
  puVar5[0x3f] = 0;
  puVar5[0x40] = 0;
  _Mtx_init_in_situ(puVar5 + 0x37,2);
  puStack_1b8 = puVar5 + 0x41;
  uStack_128 = (ulonglong)uStack_128._4_4_ << 0x20;
  FUN_14551d240(puStack_1b8,&uStack_128);
  puStack_1b0 = puStack_68 + 0x49;
  puStack_68[0x49] = 0;
  puStack_68[0x4a] = 0;
  puStack_68[0x4b] = 0;
  puStack_1a0 = puStack_68 + 0x4c;
  uStack_128 = uStack_128 & 0xffffffff00000000;
  FUN_14009b020(puStack_1a0,&uStack_128,&uStack_98);
  puStack_198 = puStack_68 + 0x54;
  uStack_128 = uStack_128 & 0xffffffff00000000;
  FUN_14552df90(puStack_198,&uStack_128);
  puStack_190 = puStack_68 + 0x5c;
  uStack_128 = uStack_128 & 0xffffffff00000000;
  FUN_14551eff0(puStack_190,&uStack_128);
  puVar5 = puStack_68 + 100;
  uStack_128 = uStack_128 & 0xffffffff00000000;
  pcVar17 = (code *)&uStack_98;
  FUN_14009b020(puVar5,&uStack_128,pcVar17);
  puVar20 = puStack_68;
  puStack_68[0x6c] = 0;
  cVar2 = FUN_14e937378(0xf);
  if ((cVar2 != '\0') && (iVar3 = FUN_14e937170(), iVar3 == 1)) {
    *(undefined4 *)(puVar20 + 0x17) = 1;
  }
  plVar16 = puVar20 + 0x24;
  cVar2 = FUN_14e937378(2);
  if (cVar2 != '\0') {
    uStack_128 = 0;
    FUN_14e935e38(1,1,&uStack_128);
    uVar7 = uStack_128;
    if (*plVar16 != 0) {
      FUN_14e935fc4();
    }
    *plVar16 = 0;
    if (uVar7 != 0) {
      FUN_14e935ec4(uVar7,plVar16);
    }
    FUN_14e935fc4(uStack_128);
  }
  cVar2 = FUN_14e937378(0xb);
  if (cVar2 != '\0') {
    uStack_b8 = 0;
    uStack_b0 = 0;
    uStack_c8 = 0;
    uStack_c0 = 0;
    uStack_d8 = 0;
    uStack_d0 = 0;
    bStack_e8 = 0;
    uStack_e7 = 0;
    uStack_e6 = 0;
    uStack_e5 = 0;
    uStack_e4 = 0;
    uStack_e0 = 0;
    uStack_dc = 0;
    lStack_f8 = 0;
    uStack_f0 = 0;
    pcStack_108 = (char *)0x0;
    lStack_100 = 0;
    uStack_118 = 0;
    uStack_110 = 0;
    uStack_128 = 0;
    uStack_120 = 0;
    plStack_188 = plVar16;
    puStack_180 = puVar5;
    iVar3 = FUN_14e937a20(0x80,&uStack_128);
    if (-1 < iVar3) {
      uVar7 = strlen(&uStack_128);
      if ((ulonglong)puStack_68[0xe] < uVar7) {
        FUN_14009d6d0(puStack_70,uVar7);
      }
      else {
        puVar5 = puStack_70;
        if (0xf < (ulonglong)puStack_68[0xe]) {
          puVar5 = (undefined8 *)puStack_68[0xb];
        }
        puStack_68[0xd] = uVar7;
        memmove(puVar5,&uStack_128,uVar7);
        *(undefined1 *)((longlong)puVar5 + uVar7) = 0;
      }
      if (puStack_68[0xd] != 0) {
        puVar5 = puStack_70;
        if (0xf < (ulonglong)puStack_68[0xe]) {
          puVar5 = (undefined8 *)puStack_68[0xb];
        }
        puVar15 = (undefined1 *)(puStack_68[0xd] + (longlong)puVar5);
        puVar8 = (undefined1 *)thunk_FUN_14e93b830(puVar5,puVar15,0x2d);
        if ((puVar8 != puVar15) &&
           (uVar7 = (longlong)puVar8 - (longlong)puVar5, uVar7 != 0xffffffffffffffff)) {
          uStack_98 = (code *)0x0;
          uStack_90 = (code *)0x0;
          uVar18 = uVar7 - 1;
          if ((ulonglong)puStack_68[0xd] < uVar7 - 1) {
            uVar18 = puStack_68[0xd];
          }
          if ((longlong)uVar18 < 0) {
            FUN_140075720();
LAB_1454df3ed:
            FUN_1400a9820();
          }
          else {
            puVar5 = (undefined8 *)puStack_68[0xb];
            puStack_a0 = (undefined8 *)puStack_68[0xe];
            uVar13 = 0xf;
            if (0xf < uVar18) {
              uVar11 = uVar18 | 0xf;
              uVar13 = 0x16;
              if (0x16 < uVar11) {
                uVar13 = uVar11;
              }
              if (uVar11 < 0xfff) {
                pcVar17 = (code *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                            (PTR_DAT_15233e1a8,uVar13 + 1);
                if (pcVar17 == (code *)0x0) {
                  FUN_1409bc760(uVar13 + 1);
                  pcVar17 = (code *)0x0;
                }
              }
              else {
                lVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                  (PTR_DAT_15233e1a8,uVar13 + 0x28);
                if (lVar6 == 0) {
                  FUN_1409bc760(uVar13 + 0x28);
                }
                pcVar17 = (code *)(lVar6 + 0x27U & 0xffffffffffffffe0);
                *(longlong *)(pcVar17 + -8) = lVar6;
              }
              uStack_98 = pcVar17;
            }
            if (puStack_a0 < &DAT_00000010) {
              puVar5 = puStack_70;
            }
            uStack_88 = uVar18;
            uStack_80 = uVar13;
            memcpy(pcVar17,puVar5,uVar18);
            pcVar17[uVar18] = (code)0x0;
            puVar5 = puStack_68;
            uVar18 = puStack_68[0x12];
            if (0xf < uVar18) {
              lVar6 = *plStack_a8;
              uVar13 = uVar18 + 1;
              lVar10 = lVar6;
              if (0xfff < uVar13) {
                lVar10 = *(longlong *)(lVar6 + -8);
                if (0x1f < (ulonglong)((lVar6 + -8) - lVar10)) goto LAB_1454df3cd;
                uVar13 = uVar18 + 0x28;
              }
              thunk_FUN_140392840(lVar10,uVar13);
            }
            *(undefined4 *)(plStack_a8 + 2) = (undefined4)uStack_88;
            *(undefined4 *)((longlong)plStack_a8 + 0x14) = uStack_88._4_4_;
            *(undefined4 *)(plStack_a8 + 3) = (undefined4)uStack_80;
            *(undefined4 *)((longlong)plStack_a8 + 0x1c) = uStack_80._4_4_;
            *plStack_a8 = (longlong)uStack_98;
            plStack_a8[1] = (longlong)uStack_90;
            uStack_98 = (code *)0x0;
            uStack_90 = (code *)0x0;
            if ((ulonglong)puVar5[0xd] <= uVar7) goto LAB_1454df3ed;
            uVar18 = puVar5[0xd] - (uVar7 + 1);
            if (-1 < (longlong)uVar18) {
              puStack_a0 = (undefined8 *)puStack_68[0xb];
              uVar13 = puStack_68[0xe];
              if (uVar18 < 0x10) {
                pcVar17 = (code *)&uStack_98;
                uVar11 = 0xf;
              }
              else {
                uVar12 = uVar18 | 0xf;
                uVar11 = 0x16;
                if (0x16 < uVar12) {
                  uVar11 = uVar12;
                }
                if (uVar12 < 0xfff) {
                  pcVar17 = (code *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                              (PTR_DAT_15233e1a8,uVar11 + 1);
                  if (pcVar17 == (code *)0x0) {
                    FUN_1409bc760(uVar11 + 1);
                    pcVar17 = (code *)0x0;
                  }
                }
                else {
                  lVar6 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                    (PTR_DAT_15233e1a8,uVar11 + 0x28);
                  if (lVar6 == 0) {
                    FUN_1409bc760(uVar11 + 0x28);
                  }
                  pcVar17 = (code *)(lVar6 + 0x27U & 0xffffffffffffffe0);
                  *(longlong *)(pcVar17 + -8) = lVar6;
                }
                uStack_98 = pcVar17;
              }
              puVar5 = puStack_70;
              if (0xf < uVar13) {
                puVar5 = puStack_a0;
              }
              uStack_88 = uVar18;
              uStack_80 = uVar11;
              memcpy(pcVar17,(undefined1 *)((longlong)puVar5 + uVar7 + 1),uVar18);
              plVar16 = plStack_130;
              pcVar17[uVar18] = (code)0x0;
              uVar7 = puStack_68[0x16];
              if (0xf < uVar7) {
                lVar6 = *plStack_130;
                uVar18 = uVar7 + 1;
                lVar10 = lVar6;
                if (0xfff < uVar18) {
                  lVar10 = *(longlong *)(lVar6 + -8);
                  if (0x1f < (ulonglong)((lVar6 + -8) - lVar10)) goto LAB_1454df3cd;
                  uVar18 = uVar7 + 0x28;
                }
                thunk_FUN_140392840(lVar10,uVar18);
              }
              plVar16[2] = uStack_88;
              plVar16[3] = uStack_80;
              *(undefined4 *)plVar16 = (undefined4)uStack_98;
              *(undefined4 *)((longlong)plVar16 + 4) = uStack_98._4_4_;
              *(undefined4 *)(plVar16 + 1) = (undefined4)uStack_90;
              *(undefined4 *)((longlong)plVar16 + 0xc) = uStack_90._4_4_;
              goto LAB_1454deefb;
            }
          }
          FUN_140075720();
LAB_1454df3f9:
          FUN_1403b1f00(&DAT_1528c1508);
          pcVar17 = (code *)swi(3);
          puVar5 = (undefined8 *)(*pcVar17)();
          return puVar5;
        }
      }
    }
LAB_1454deefb:
    plVar16 = plStack_188;
  }
  puVar20 = puStack_68;
  puVar5 = puStack_68 + 2;
  cVar2 = FUN_14e937378(0x12);
  if (cVar2 != '\0') {
    FUN_14e936ecc(*plVar16,puVar5,FUN_1454e1b30,puVar20 + 0x6c);
  }
  puStack_1d0 = puVar20;
  puStack_1d8 = puVar5;
  if ((puVar20[8] == 0) || (*(int *)(puVar20[8] + 8) == 0)) {
    LOCK();
    *(int *)(puVar20 + 1) = *(int *)(puVar20 + 1) + 1;
    UNLOCK();
    piVar19 = (int *)(puVar20 + 1);
    LOCK();
    *(int *)((longlong)puVar20 + 0xc) = *(int *)((longlong)puVar20 + 0xc) + 1;
    UNLOCK();
    puVar20[7] = puVar5;
    lVar6 = puVar20[8];
    puVar20[8] = puVar20;
    if (lVar6 != 0) {
      LOCK();
      piVar1 = (int *)(lVar6 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
    LOCK();
    *piVar19 = *piVar19 + -1;
    UNLOCK();
    puVar20 = puStack_68;
    if (*piVar19 == 0) {
      piVar19 = (int *)((longlong)puStack_68 + 0xc);
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_68);
      puVar20 = puStack_68;
      LOCK();
      *piVar19 = *piVar19 + -1;
      UNLOCK();
      if (*piVar19 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puStack_68);
      }
    }
  }
  pcStack_168 = (char *)0x0;
  lStack_160 = 0;
  if (lVar14 != 0) {
    LOCK();
    piVar19 = (int *)(lVar14 + 8);
    *piVar19 = *piVar19 + -1;
    UNLOCK();
    if (*piVar19 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar14);
      LOCK();
      piVar19 = (int *)(lVar14 + 0xc);
      *piVar19 = *piVar19 + -1;
      UNLOCK();
      if (*piVar19 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar14);
      }
    }
    lVar14 = lStack_160;
    uStack_158 = 0;
    if (lStack_160 != 0) {
      LOCK();
      piVar19 = (int *)(lStack_160 + 8);
      *piVar19 = *piVar19 + -1;
      UNLOCK();
      if (*piVar19 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_160);
        LOCK();
        piVar19 = (int *)(lVar14 + 0xc);
        *piVar19 = *piVar19 + -1;
        UNLOCK();
        if (*piVar19 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar14);
        }
      }
    }
  }
  if ((char)pcStack_170 == '\x01') {
    FUN_1403b1f00(puStack_178);
  }
  if (*plVar16 != 0) {
    iVar3 = FUN_14e9360c8(*plVar16,0,puVar5,FUN_145500330);
    if (iVar3 < 0) {
      puStack_1e0 = &UNK_14efcc3e0;
      aiStack_1e8[0] = iVar3;
      pcVar9 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x30);
      if (pcVar9 == (char *)0x0) {
        FUN_1409bc760(0x30);
      }
      uVar4 = s_Failed_to_submit_callback_to_XTa_14f83e784._24_8_;
      *(undefined8 *)(pcVar9 + 0x10) = s_Failed_to_submit_callback_to_XTa_14f83e784._16_8_;
      *(undefined8 *)(pcVar9 + 0x18) = uVar4;
      uVar4 = s_Failed_to_submit_callback_to_XTa_14f83e784._8_8_;
      *(undefined8 *)pcVar9 = s_Failed_to_submit_callback_to_XTa_14f83e784._0_8_;
      *(undefined8 *)(pcVar9 + 8) = uVar4;
      pcVar9[0x20] = 's';
      pcVar9[0x21] = 'k';
      pcVar9[0x22] = 'Q';
      pcVar9[0x23] = 'u';
      pcVar9[0x24] = 'e';
      pcVar9[0x25] = 'u';
      pcVar9[0x26] = 'e';
      pcVar9[0x27] = '!';
      pcVar9[0x28] = '\0';
      uStack_118 = _DAT_14f256380;
      uStack_110 = _UNK_14f256388;
      uStack_128 = CONCAT44(_UNK_14f256374,_DAT_14f256370);
      uStack_120 = CONCAT44(_UNK_14f25637c,_UNK_14f256378);
      lStack_100 = 0;
      lStack_f8 = 0x28;
      uStack_f0 = 0x2f;
      uStack_e6 = 0;
      uStack_e4 = 0;
      uStack_e0 = 0;
      uStack_d8 = CONCAT71(uStack_d8._1_7_,1);
      pcStack_108 = pcVar9;
      FUN_1403ad450(&uStack_98,&uStack_128);
      uStack_208 = 0;
      uStack_200 = 0;
      uStack_1f8 = 0;
      FUN_1403ad610(&puStack_178,aiStack_1e8,&uStack_98,&uStack_208);
      if (((char)uStack_d8 == '\x01') && (0xf < uStack_f0)) {
        uVar7 = uStack_f0 + 1;
        pcVar9 = pcStack_108;
        if (0xfff < uVar7) {
          pcVar9 = *(char **)(pcStack_108 + -8);
          if ((char *)0x1f < pcStack_108 + (-8 - (longlong)pcVar9)) goto LAB_1454df3cd;
          uVar7 = uStack_f0 + 0x28;
        }
        thunk_FUN_140392840(pcVar9,uVar7);
      }
      FUN_140079950(&uStack_128,&puStack_178);
    }
    else {
      lStack_f8 = 0;
      uStack_f0 = 0;
      pcStack_108 = (char *)0x0;
      lStack_100 = 0;
      uStack_118 = 0;
      uStack_110 = 0;
      uStack_128 = 0;
      uStack_120 = 0;
      uStack_e7 = 0;
      uStack_e6 = 0;
      uStack_e5 = 0;
      uStack_e4 = 0;
      bStack_e8 = 1;
    }
    puStack_178 = (undefined *)0x2cbf3de1556c06fb;
    pcStack_170 = "-";
    pcStack_168 = &DAT_00000001;
    lStack_160 = CONCAT44(lStack_160._4_4_,0x24e);
    uStack_98 = FUN_1400aa6d0;
    uStack_90 = FUN_1403afb90;
    FUN_1403afac0(&uStack_128,2,0x2d,&uStack_98,&puStack_178);
    lVar14 = lStack_f8;
    if ((bStack_e8 & 1) == 0) {
      if (lStack_100 != 0) {
        puVar20 = puStack_68;
        for (lVar6 = lStack_100; puStack_68 = puVar20, lVar6 != lVar14; lVar6 = lVar6 + 0x40) {
          FUN_14009c590(&lStack_100,lVar6);
          puVar20 = puStack_68;
        }
        uVar7 = uStack_f0 - lStack_100;
        lVar14 = lStack_100;
        if (0xfff < uVar7) {
          lVar14 = *(longlong *)(lStack_100 + -8);
          if (0x1f < (ulonglong)((lStack_100 + -8) - lVar14)) {
LAB_1454df3cd:
                    /* WARNING: Subroutine does not return */
            _invoke_watson(0,0,0,0,0);
          }
          uVar7 = uVar7 | 0x27;
        }
        thunk_FUN_140392840(lVar14,uVar7);
        lStack_100 = 0;
        lStack_f8 = 0;
        uStack_f0 = 0;
      }
      FUN_14009c650(&uStack_118);
    }
  }
  *param_1 = puVar5;
  param_1[1] = puVar20;
  if (*(longlong *)(lStack_138 + 8) != 0) {
    LOCK();
    piVar19 = (int *)(*(longlong *)(lStack_138 + 8) + 0xc);
    *piVar19 = *piVar19 + -1;
    UNLOCK();
    if (*piVar19 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  return param_1;
}



// =========================================================
// request: 146c426a0
// function: FUN_146c426a0 @ 146c426a0 (body 146c426a0..146c42971)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WARNING: Restarted to delay deadcode elimination for space: ram */

longlong FUN_146c426a0(longlong param_1)

{
  undefined4 uVar1;
  undefined4 uVar2;
  undefined4 uVar3;
  undefined8 uVar4;
  longlong lVar5;
  char *pcVar6;
  char *pcStack_88;
  undefined8 uStack_80;
  undefined8 uStack_78;
  undefined8 uStack_70;
  char *pcStack_68;
  undefined8 uStack_60;
  undefined8 uStack_58;
  undefined8 uStack_50;
  char *pcStack_40;
  undefined8 uStack_38;
  longlong lStack_30;
  longlong lStack_28;
  undefined8 uStack_20;
  
  uStack_20 = 0xfffffffffffffffe;
  uStack_80 = 0;
  pcStack_88 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcStack_88 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar4 = s_DiskPlayFabInventoryCache_14f5df45a._17_8_;
  uStack_78 = 0x19;
  uStack_70 = 0x1f;
  *(ulonglong *)(pcStack_88 + 9) =
       CONCAT17(s_DiskPlayFabInventoryCache_14f5df45a[0x10],
                CONCAT43(s_DiskPlayFabInventoryCache_14f5df45a._12_4_,
                         s_DiskPlayFabInventoryCache_14f5df45a._9_3_));
  *(undefined8 *)(pcStack_88 + 0x11) = uVar4;
  uVar3 = s_DiskPlayFabInventoryCache_14f5df45a._12_4_;
  uVar2 = s_DiskPlayFabInventoryCache_14f5df45a._8_4_;
  uVar1 = s_DiskPlayFabInventoryCache_14f5df45a._4_4_;
  *(undefined4 *)pcStack_88 = s_DiskPlayFabInventoryCache_14f5df45a._0_4_;
  *(undefined4 *)(pcStack_88 + 4) = uVar1;
  *(undefined4 *)(pcStack_88 + 8) = uVar2;
  *(undefined4 *)(pcStack_88 + 0xc) = uVar3;
  pcStack_88[0x19] = '\0';
  if (_DAT_1528d3d68 == 0) {
    lStack_28 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
    if (lStack_28 == 0) {
      FUN_1409bc760(0x70);
    }
    pcStack_40 = "Main Thread";
    uStack_38 = 0xb;
    FUN_1407708a0(lStack_28,&pcStack_40,0x3c);
    lVar5 = _DAT_1528d3d68;
    _DAT_1528d3d68 = lStack_28;
    if (lVar5 != 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar5,1);
    }
  }
  if (_DAT_1528d3d90 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*_DAT_1528d3d90 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  lStack_28 = param_1;
  FUN_140772400(param_1,_DAT_1528d3da0,_DAT_1528d3d68,&pcStack_88);
  pcStack_68 = (char *)0x0;
  uStack_60 = 0;
  uStack_58 = 0;
  uStack_50 = 0;
  pcVar6 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar6 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar4 = s_AsyncPlayFabInventoryCache_14f5df474._18_8_;
  uStack_58 = 0x1a;
  uStack_50 = 0x1f;
  *(ulonglong *)(pcVar6 + 10) =
       CONCAT26(s_AsyncPlayFabInventoryCache_14f5df474._16_2_,
                CONCAT42(s_AsyncPlayFabInventoryCache_14f5df474._12_4_,
                         s_AsyncPlayFabInventoryCache_14f5df474._10_2_));
  *(undefined8 *)(pcVar6 + 0x12) = uVar4;
  uVar3 = s_AsyncPlayFabInventoryCache_14f5df474._12_4_;
  uVar2 = s_AsyncPlayFabInventoryCache_14f5df474._4_4_;
  uVar1 = CONCAT22(s_AsyncPlayFabInventoryCache_14f5df474._10_2_,
                   s_AsyncPlayFabInventoryCache_14f5df474._8_2_);
  *(undefined4 *)pcVar6 = s_AsyncPlayFabInventoryCache_14f5df474._0_4_;
  *(undefined4 *)(pcVar6 + 4) = uVar2;
  *(undefined4 *)(pcVar6 + 8) = uVar1;
  *(undefined4 *)(pcVar6 + 0xc) = uVar3;
  pcVar6[0x1a] = '\0';
  pcStack_68 = pcVar6;
  if (_DAT_1528d3d68 == 0) {
    lStack_30 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x70);
    if (lStack_30 == 0) {
      FUN_1409bc760(0x70);
    }
    pcStack_40 = "Main Thread";
    uStack_38 = 0xb;
    FUN_1407708a0(lStack_30,&pcStack_40,0x3c);
    lVar5 = _DAT_1528d3d68;
    _DAT_1528d3d68 = lStack_30;
    if (lVar5 != 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar5,1);
    }
  }
  lVar5 = lStack_28;
  if (_DAT_1528d3d70 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*_DAT_1528d3d70 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  FUN_140772400(lStack_28 + 0x150,_DAT_1528d3d80,_DAT_1528d3d68,&pcStack_68);
  return lVar5;
}



// =========================================================
// request: 149c68600
// function: FUN_149c68600 @ 149c68600 (body 149c68600..149c6960d)
// =========================================================

/* WARNING: Type propagation algorithm not settling */
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8
FUN_149c68600(undefined8 param_1,undefined8 param_2,undefined8 param_3,longlong *param_4,
             undefined8 ******param_5)

{
  undefined8 *****pppppuVar1;
  undefined8 *****pppppuVar2;
  code *pcVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  int iVar8;
  undefined8 uVar9;
  undefined8 *puVar10;
  ulonglong uVar11;
  undefined8 ******ppppppuVar12;
  undefined8 *******pppppppuVar13;
  undefined8 *******pppppppuVar14;
  ulonglong uVar15;
  char *pcVar16;
  longlong lVar17;
  undefined1 *puVar18;
  longlong lVar19;
  undefined8 *****pppppuVar20;
  undefined8 ******ppppppuVar21;
  undefined8 *******pppppppuVar22;
  ulonglong uVar23;
  undefined8 *****pppppuVar24;
  ulonglong uVar25;
  undefined4 *puVar26;
  longlong *plVar27;
  undefined8 *******pppppppuVar28;
  bool bVar29;
  float fVar30;
  undefined8 *******pppppppuStack_2f8;
  undefined8 ******ppppppuStack_2f0;
  undefined8 ******ppppppuStack_2e8;
  undefined8 ******ppppppuStack_2e0;
  uint uStack_2d8;
  undefined1 auStack_218 [64];
  longlong lStack_1d8;
  undefined8 uStack_1d0;
  undefined8 *******apppppppuStack_1c8 [2];
  longlong lStack_1b8;
  ulonglong uStack_1b0;
  longlong lStack_1a8;
  ulonglong uStack_1a0;
  undefined8 uStack_198;
  ulonglong uStack_190;
  char *pcStack_188;
  undefined8 uStack_180;
  undefined8 uStack_178;
  ulonglong uStack_170;
  char *pcStack_168;
  undefined8 uStack_160;
  undefined8 uStack_158;
  ulonglong uStack_150;
  char *pcStack_148;
  undefined8 uStack_140;
  undefined8 uStack_138;
  ulonglong uStack_130;
  undefined8 uStack_128;
  undefined4 uStack_120;
  undefined4 uStack_11c;
  undefined4 uStack_118;
  undefined4 uStack_114;
  undefined4 uStack_110;
  undefined4 uStack_10c;
  undefined4 uStack_108;
  undefined1 auStack_100 [16];
  undefined8 uStack_f0;
  char *pcStack_e8;
  undefined8 uStack_e0;
  undefined8 uStack_d8;
  ulonglong uStack_d0;
  undefined1 auStack_c8 [16];
  undefined8 *******pppppppuStack_b8;
  undefined8 *****pppppuStack_b0;
  undefined8 ******ppppppuStack_a8;
  ulonglong uStack_a0;
  longlong *plStack_98;
  undefined8 ******ppppppuStack_90;
  undefined8 *******pppppppuStack_88;
  longlong lStack_80;
  ulonglong uStack_78;
  ulonglong uStack_70;
  undefined8 *******pppppppuStack_68;
  undefined8 ******ppppppuStack_60;
  undefined8 ******ppppppuStack_58;
  undefined8 ******ppppppuStack_50;
  undefined8 uStack_48;
  
  uStack_48 = 0xfffffffffffffffe;
  plStack_98 = param_4;
  FUN_14e931920(auStack_c8,0);
  FUN_14e931b60(&pppppppuStack_2f8,param_3);
  uVar9 = func_0x00014e933350(auStack_c8,"CustomId");
  pppppppuVar14 = &pppppppuStack_2f8;
  FUN_14e932030(uVar9,pppppppuVar14);
  FUN_14e931e50(pppppppuVar14);
  FUN_14e931b60(&pppppppuStack_2f8,param_2);
  uVar9 = func_0x00014e933350(auStack_c8,"TitleId");
  FUN_14e932030(uVar9,pppppppuVar14);
  FUN_14e931e50(pppppppuVar14);
  FUN_14e931c40(&pppppppuStack_2f8,0);
  uVar9 = func_0x00014e933350(auStack_c8,"CreateAccount");
  FUN_14e932030(uVar9,pppppppuVar14);
  FUN_14e931e50(pppppppuVar14);
  FUN_14e931920(auStack_100,0);
  FUN_14e931c40(&pppppppuStack_2f8,1);
  uVar9 = func_0x00014e933350(auStack_100,"GetUserAccountInfo");
  FUN_14e932030(uVar9,pppppppuVar14);
  FUN_14e931e50(pppppppuVar14);
  FUN_14e931c40(&pppppppuStack_2f8,1);
  uVar9 = func_0x00014e933350(auStack_100,"GetPlayerProfile");
  FUN_14e932030(uVar9,pppppppuVar14);
  FUN_14e931e50(pppppppuVar14);
  uVar9 = func_0x00014e933350(auStack_c8,"InfoRequestParameters");
  FUN_14e931fe0(uVar9,auStack_100);
  FUN_14e9339b0(auStack_c8,apppppppuStack_1c8);
  ppppppuVar12 = (undefined8 ******)param_5[2];
  uStack_1d0 = param_2;
  uStack_f0 = param_1;
  if (ppppppuVar12 == (undefined8 ******)0x0) {
    uStack_78 = uStack_78 & 0xffffffffffffff00;
    ppppppuStack_58 = (undefined8 ******)0xc;
    ppppppuStack_50 = (undefined8 ******)0xf;
    pppppppuStack_68 = (undefined8 *******)0x64252d6d252d5925;
    ppppppuStack_60 = (undefined8 ******)0x5a582554;
    ppppppuStack_90 = ppppppuVar12;
    pcStack_e8 = (char *)_time64(0);
    pppppppuStack_2f8 = (undefined8 *******)0x0;
    ppppppuStack_2e8 = (undefined8 ******)0x0;
    ppppppuStack_2f0 = (undefined8 ******)0x100000000;
    ppppppuStack_2e0 = (undefined8 ******)0x1;
    uStack_2d8 = 0xffffffff;
    iVar8 = _gmtime64_s(&pppppppuStack_2f8,&pcStack_e8);
    pppppppuVar13 = (undefined8 *******)&DAT_14f08cb3c;
    if (iVar8 == 0) {
      pppppppuVar13 = &pppppppuStack_2f8;
    }
    uStack_128._0_4_ = *(undefined4 *)pppppppuVar13;
    uStack_128._4_4_ = *(undefined4 *)((longlong)pppppppuVar13 + 4);
    uStack_120 = *(undefined4 *)(pppppppuVar13 + 1);
    uStack_11c = *(undefined4 *)((longlong)pppppppuVar13 + 0xc);
    uStack_118 = *(undefined4 *)(pppppppuVar13 + 2);
    uStack_114 = *(undefined4 *)((longlong)pppppppuVar13 + 0x14);
    uStack_110 = *(undefined4 *)(pppppppuVar13 + 3);
    uStack_10c = *(undefined4 *)((longlong)pppppppuVar13 + 0x1c);
    uStack_108 = *(undefined4 *)(pppppppuVar13 + 4);
    ppppppuVar21 = (undefined8 ******)&uStack_128;
    FUN_14073d550(&pppppppuStack_b8,ppppppuVar21,&pppppppuStack_68,&pppppppuStack_88);
    if ((undefined8 ******)0xf < ppppppuStack_50) {
      ppppppuVar21 = (undefined8 ******)((longlong)ppppppuStack_50 + 1);
      pppppppuVar13 = pppppppuStack_68;
      if ((undefined8 ******)0xfff < ppppppuVar21) {
        pppppppuVar13 = (undefined8 *******)pppppppuStack_68[-1];
        if ((undefined1 *)0x1f <
            (undefined1 *)((longlong)pppppppuStack_68 + (-8 - (longlong)pppppppuVar13)))
        goto LAB_149c695e0;
        ppppppuVar21 = ppppppuStack_50 + 5;
      }
      thunk_FUN_140392840(pppppppuVar13);
    }
    if ((((char)uStack_78 == '\x01') && (lStack_80 != 0)) &&
       (puVar10 = (undefined8 *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(),
       puVar10 != (undefined8 *)0x0)) {
      ppppppuVar21 = (undefined8 ******)&DAT_00000001;
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar10,1,*(undefined8 *)*puVar10);
    }
  }
  else {
    ppppppuStack_a8 = (undefined8 ******)0x0;
    uStack_a0 = 0;
    pppppppuStack_b8 = (undefined8 *******)0x0;
    pppppuStack_b0 = (undefined8 *****)0x0;
    ppppppuVar21 = param_5;
    if ((undefined8 *****)0xf < param_5[3]) {
      ppppppuVar21 = (undefined8 ******)*param_5;
    }
    if ((longlong)ppppppuVar12 < 0) goto LAB_149c69600;
    if (ppppppuVar12 < (undefined8 ******)0x10) {
      uStack_a0 = 0xf;
      pppppppuStack_b8 = (undefined8 *******)*ppppppuVar21;
      pppppuStack_b0 = ppppppuVar21[1];
      ppppppuVar21 = ppppppuVar12;
      ppppppuStack_a8 = ppppppuVar12;
    }
    else {
      uVar25 = (ulonglong)ppppppuVar12 | 0xf;
      uVar15 = 0x16;
      if (0x16 < uVar25) {
        uVar15 = uVar25;
      }
      if (uVar25 < 0xfff) {
        ppppppuStack_90 = ppppppuVar12;
        pppppppuVar13 =
             (undefined8 *******)
             (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar15 + 1);
        if (pppppppuVar13 == (undefined8 *******)0x0) {
          FUN_1409bc760(uVar15 + 1);
          pppppppuVar13 = (undefined8 *******)0x0;
        }
      }
      else {
        ppppppuStack_90 = ppppppuVar12;
        ppppppuVar12 = (undefined8 ******)
                       (*(code *)PTR__guard_dispatch_icall_14f99ff70)
                                 (PTR_DAT_15233e1a8,uVar15 + 0x28);
        if (ppppppuVar12 == (undefined8 ******)0x0) {
          FUN_1409bc760(uVar15 + 0x28);
        }
        pppppppuVar13 = (undefined8 *******)((longlong)ppppppuVar12 + 0x27U & 0xffffffffffffffe0);
        pppppppuVar13[-1] = ppppppuVar12;
      }
      ppppppuStack_a8 = ppppppuStack_90;
      pppppppuStack_b8 = pppppppuVar13;
      uStack_a0 = uVar15;
      memcpy(pppppppuVar13,ppppppuVar21,(undefined1 *)((longlong)ppppppuStack_90 + 1));
    }
  }
  uVar15 = uStack_1b0;
  pppppppuVar13 = apppppppuStack_1c8[0];
  uVar25 = 0x7fffffffffffffff;
  if (lStack_1b8 == 0x7fffffffffffffff) {
    FUN_140075720();
    ppppppuVar12 = ppppppuVar21;
LAB_149c69600:
    ppppppuStack_90 = ppppppuVar12;
    FUN_140075720();
    pcVar3 = (code *)swi(3);
    uVar9 = (*pcVar3)();
    return uVar9;
  }
  pppppppuStack_88 = (undefined8 *******)0x0;
  lStack_80 = 0;
  uVar23 = lStack_1b8 + 1;
  if (uVar23 < 0x10) {
    pppppppuVar28 = &pppppppuStack_88;
    uVar25 = 0xf;
  }
  else {
    if (lStack_1b8 < -1) {
LAB_149c68a76:
      ppppppuVar12 = (undefined8 ******)
                     (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar25 + 0x28)
      ;
      if (ppppppuVar12 == (undefined8 ******)0x0) {
        FUN_1409bc760(uVar25 + 0x28);
      }
      pppppppuVar28 = (undefined8 *******)((longlong)ppppppuVar12 + 0x27U & 0xffffffffffffffe0);
      pppppppuVar28[-1] = ppppppuVar12;
    }
    else {
      uVar11 = uVar23 | 0xf;
      uVar25 = 0x16;
      if (0x16 < uVar11) {
        uVar25 = uVar11;
      }
      if (0xffe < uVar11) goto LAB_149c68a76;
      pppppppuVar28 =
           (undefined8 *******)
           (*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,uVar25 + 1);
      if (pppppppuVar28 == (undefined8 *******)0x0) {
        FUN_1409bc760(uVar25 + 1);
        pppppppuVar28 = (undefined8 *******)0x0;
      }
    }
    pppppppuStack_88 = pppppppuVar28;
  }
  pppppppuVar22 = apppppppuStack_1c8;
  if (0xf < uVar15) {
    pppppppuVar22 = pppppppuVar13;
  }
  uStack_78 = uVar23;
  uStack_70 = uVar25;
  memcpy(pppppppuVar28,pppppppuVar22,lStack_1b8);
  uVar9 = uStack_f0;
  *(undefined2 *)((longlong)pppppppuVar28 + lStack_1b8) = 0x2e;
  if (uStack_a0 < 0x10) {
    pppppppuVar13 = &pppppppuStack_b8;
  }
  else {
    pppppppuVar13 = pppppppuStack_b8;
  }
  if ((undefined8 ******)(uStack_70 - uStack_78) < ppppppuStack_a8) {
    pppppppuVar28 =
         (undefined8 *******)
         FUN_1400a0850(&pppppppuStack_88,ppppppuStack_a8,ppppppuStack_a8,pppppppuVar13,
                       ppppppuStack_a8);
  }
  else {
    uVar15 = uStack_78 + (longlong)ppppppuStack_a8;
    pppppppuVar28 = &pppppppuStack_88;
    pppppppuVar22 = pppppppuVar28;
    if (0xf < uStack_70) {
      pppppppuVar22 = pppppppuStack_88;
    }
    lVar17 = uStack_78 + (longlong)pppppppuVar22;
    uStack_78 = uVar15;
    memmove(lVar17,pppppppuVar13);
    *(undefined1 *)((longlong)pppppppuVar22 + uVar15) = 0;
  }
  ppppppuStack_58 = pppppppuVar28[2];
  ppppppuStack_50 = pppppppuVar28[3];
  pppppppuStack_68 = (undefined8 *******)*pppppppuVar28;
  ppppppuStack_60 = pppppppuVar28[1];
  pppppppuVar28[2] = (undefined8 ******)0x0;
  pppppppuVar28[3] = (undefined8 ******)0xf;
  *(undefined1 *)pppppppuVar28 = 0;
  ppppppuVar12 = ppppppuStack_58;
  if (ppppppuStack_50 == ppppppuStack_58) {
    pppppppuVar13 = (undefined8 *******)FUN_1400a0850(&pppppppuStack_68,1);
  }
  else {
    ppppppuStack_58 = (undefined8 ******)((longlong)ppppppuStack_58 + 1);
    pppppppuVar13 = &pppppppuStack_68;
    pppppppuVar28 = pppppppuVar13;
    if ((undefined8 ******)0xf < ppppppuStack_50) {
      pppppppuVar28 = pppppppuStack_68;
    }
    *(undefined2 *)((longlong)pppppppuVar28 + (longlong)ppppppuVar12) = 0x2e;
  }
  pppppppuStack_2f8 = (undefined8 *******)*pppppppuVar13;
  ppppppuStack_2f0 = pppppppuVar13[1];
  ppppppuStack_2e8 = pppppppuVar13[2];
  ppppppuStack_2e0 = pppppppuVar13[3];
  pppppppuVar13[2] = (undefined8 ******)0x0;
  pppppppuVar13[3] = (undefined8 ******)0xf;
  *(undefined1 *)pppppppuVar13 = 0;
  uVar15 = plStack_98[2];
  plVar27 = plStack_98;
  if (0xf < (ulonglong)plStack_98[3]) {
    plVar27 = (longlong *)*plStack_98;
  }
  if ((ulonglong)((longlong)ppppppuStack_2e0 - (longlong)ppppppuStack_2e8) < uVar15) {
    pppppppuVar14 =
         (undefined8 *******)FUN_1400a0850(&pppppppuStack_2f8,uVar15,uVar15,plVar27,uVar15);
  }
  else {
    ppppppuVar12 = (undefined8 ******)((longlong)ppppppuStack_2e8 + uVar15);
    pppppppuVar13 = pppppppuVar14;
    if ((undefined8 ******)0xf < ppppppuStack_2e0) {
      pppppppuVar13 = pppppppuStack_2f8;
    }
    puVar18 = (undefined1 *)((longlong)ppppppuStack_2e8 + (longlong)pppppppuVar13);
    ppppppuStack_2e8 = ppppppuVar12;
    memmove(puVar18,plVar27);
    *(undefined1 *)((longlong)pppppppuVar13 + (longlong)ppppppuVar12) = 0;
  }
  uStack_128._0_4_ = *(undefined4 *)pppppppuVar14;
  uStack_128._4_4_ = *(undefined4 *)((longlong)pppppppuVar14 + 4);
  uStack_120 = *(undefined4 *)(pppppppuVar14 + 1);
  uStack_11c = *(undefined4 *)((longlong)pppppppuVar14 + 0xc);
  uStack_118 = *(undefined4 *)(pppppppuVar14 + 2);
  uStack_114 = *(undefined4 *)((longlong)pppppppuVar14 + 0x14);
  uStack_110 = *(undefined4 *)(pppppppuVar14 + 3);
  uStack_10c = *(undefined4 *)((longlong)pppppppuVar14 + 0x1c);
  pppppppuVar14[2] = (undefined8 ******)0x0;
  pppppppuVar14[3] = (undefined8 ******)0xf;
  *(undefined1 *)pppppppuVar14 = 0;
  if ((undefined8 ******)0xf < ppppppuStack_2e0) {
    ppppppuVar12 = (undefined8 ******)((longlong)ppppppuStack_2e0 + 1);
    pppppppuVar14 = pppppppuStack_2f8;
    if ((undefined8 ******)0xfff < ppppppuVar12) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_2f8[-1];
      if ((undefined1 *)0x1f <
          (undefined1 *)((longlong)pppppppuStack_2f8 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      ppppppuVar12 = ppppppuStack_2e0 + 5;
    }
    thunk_FUN_140392840(pppppppuVar14,ppppppuVar12);
  }
  ppppppuStack_2e8 = (undefined8 ******)0x0;
  ppppppuStack_2e0 = (undefined8 ******)0xf;
  pppppppuStack_2f8 = (undefined8 *******)((ulonglong)pppppppuStack_2f8 & 0xffffffffffffff00);
  if ((undefined8 ******)0xf < ppppppuStack_50) {
    ppppppuVar12 = (undefined8 ******)((longlong)ppppppuStack_50 + 1);
    pppppppuVar14 = pppppppuStack_68;
    if ((undefined8 ******)0xfff < ppppppuVar12) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_68[-1];
      if ((undefined1 *)0x1f <
          (undefined1 *)((longlong)pppppppuStack_68 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      ppppppuVar12 = ppppppuStack_50 + 5;
    }
    thunk_FUN_140392840(pppppppuVar14,ppppppuVar12);
  }
  ppppppuStack_58 = (undefined8 ******)0x0;
  ppppppuStack_50 = (undefined8 ******)0xf;
  pppppppuStack_68 = (undefined8 *******)((ulonglong)pppppppuStack_68 & 0xffffffffffffff00);
  if (0xf < uStack_70) {
    uVar15 = uStack_70 + 1;
    pppppppuVar14 = pppppppuStack_88;
    if (0xfff < uVar15) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_88[-1];
      if ((undefined1 *)0x1f <
          (undefined1 *)((longlong)pppppppuStack_88 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      uVar15 = uStack_70 + 0x28;
    }
    thunk_FUN_140392840(pppppppuVar14,uVar15);
  }
  if (CONCAT44(uStack_10c,uStack_110) < 0x10) {
    puVar26 = (undefined4 *)&uStack_128;
  }
  else {
    puVar26 = (undefined4 *)CONCAT44(uStack_128._4_4_,(undefined4)uStack_128);
  }
  FUN_140ae0710(&pppppppuStack_2f8,2,puVar26,uStack_118);
  pppppppuVar14 = &pppppppuStack_2f8;
  if ((undefined8 ******)0xf < ppppppuStack_2e0) {
    pppppppuVar14 = pppppppuStack_2f8;
  }
  FUN_140ade8b0(&pppppppuStack_68,pppppppuVar14,(ulonglong)ppppppuStack_2e8 & 0xffffffff,1);
  if ((undefined8 ******)0xf < ppppppuStack_2e0) {
    ppppppuVar12 = (undefined8 ******)((longlong)ppppppuStack_2e0 + 1);
    pppppppuVar14 = pppppppuStack_2f8;
    if ((undefined8 ******)0xfff < ppppppuVar12) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_2f8[-1];
      if ((undefined1 *)0x1f <
          (undefined1 *)((longlong)pppppppuStack_2f8 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      ppppppuVar12 = ppppppuStack_2e0 + 5;
    }
    thunk_FUN_140392840(pppppppuVar14,ppppppuVar12);
  }
  FUN_141f67be0(&pppppppuStack_2f8);
  pppppppuStack_88 = (undefined8 *******)((ulonglong)pppppppuStack_88 & 0xffffffff00000000);
  FUN_14009b020(auStack_218,&pppppppuStack_88,&pcStack_e8);
  uStack_d8 = 0;
  uStack_d0 = 0;
  pcStack_e8 = (char *)0x0;
  uStack_e0 = 0;
  pcVar16 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar16 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar7 = s__Client_LoginWithCustomID_14f7cd206._17_8_;
  uStack_d8 = 0x19;
  uStack_d0 = 0x1f;
  *(ulonglong *)(pcVar16 + 9) =
       CONCAT17(s__Client_LoginWithCustomID_14f7cd206[0x10],
                CONCAT43(s__Client_LoginWithCustomID_14f7cd206._12_4_,
                         s__Client_LoginWithCustomID_14f7cd206._9_3_));
  *(undefined8 *)(pcVar16 + 0x11) = uVar7;
  uVar6 = s__Client_LoginWithCustomID_14f7cd206._12_4_;
  uVar5 = s__Client_LoginWithCustomID_14f7cd206._8_4_;
  uVar4 = s__Client_LoginWithCustomID_14f7cd206._4_4_;
  *(undefined4 *)pcVar16 = s__Client_LoginWithCustomID_14f7cd206._0_4_;
  *(undefined4 *)(pcVar16 + 4) = uVar4;
  *(undefined4 *)(pcVar16 + 8) = uVar5;
  *(undefined4 *)(pcVar16 + 0xc) = uVar6;
  pcVar16[0x19] = '\0';
  pcStack_e8 = pcVar16;
  FUN_149c66f90(&pppppppuStack_88,uStack_1d0,&pcStack_e8);
  FUN_141f68520(&pppppppuStack_2f8,&pppppppuStack_88);
  uStack_178 = 0;
  uStack_170 = 0;
  pcStack_188 = (char *)0x0;
  uStack_180 = 0;
  pcVar16 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar16 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar6 = s_application_json_14f583078._12_4_;
  uVar5 = s_application_json_14f583078._8_4_;
  uVar4 = s_application_json_14f583078._4_4_;
  uStack_178 = 0x10;
  uStack_170 = 0x1f;
  *(undefined4 *)pcVar16 = s_application_json_14f583078._0_4_;
  *(undefined4 *)(pcVar16 + 4) = uVar4;
  *(undefined4 *)(pcVar16 + 8) = uVar5;
  *(undefined4 *)(pcVar16 + 0xc) = uVar6;
  pcVar16[0x10] = '\0';
  uStack_198 = 0xc;
  uStack_190 = 0xf;
  lStack_1a8._0_1_ = s_Content_Type_14f5cc968[0];
  lStack_1a8._1_1_ = s_Content_Type_14f5cc968[1];
  lStack_1a8._2_1_ = s_Content_Type_14f5cc968[2];
  lStack_1a8._3_1_ = s_Content_Type_14f5cc968[3];
  lStack_1a8._4_1_ = s_Content_Type_14f5cc968[4];
  lStack_1a8._5_1_ = s_Content_Type_14f5cc968[5];
  lStack_1a8._6_1_ = s_Content_Type_14f5cc968[6];
  lStack_1a8._7_1_ = s_Content_Type_14f5cc968[7];
  uStack_1a0 = (ulonglong)(uint)s_Content_Type_14f5cc968._8_4_;
  pcStack_188 = pcVar16;
  FUN_144b3a190(auStack_218,&lStack_1a8,&pcStack_188);
  uStack_158 = 0;
  uStack_150 = 0;
  pcStack_168 = (char *)0x0;
  uStack_160 = 0;
  pcVar16 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar16 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar6 = s_X_PlayFab_Signature_14f5c7528._12_4_;
  uVar5 = s_X_PlayFab_Signature_14f5c7528._8_4_;
  uVar4 = s_X_PlayFab_Signature_14f5c7528._4_4_;
  uStack_158 = 0x13;
  uStack_150 = 0x1f;
  *(undefined4 *)pcVar16 = s_X_PlayFab_Signature_14f5c7528._0_4_;
  *(undefined4 *)(pcVar16 + 4) = uVar4;
  *(undefined4 *)(pcVar16 + 8) = uVar5;
  *(undefined4 *)(pcVar16 + 0xc) = uVar6;
  pcVar16[0xf] = 't';
  pcVar16[0x10] = 'u';
  pcVar16[0x11] = 'r';
  pcVar16[0x12] = 'e';
  pcVar16[0x13] = '\0';
  pcStack_168 = pcVar16;
  FUN_144b3a190(auStack_218,&pcStack_168,&pppppppuStack_68);
  uStack_138 = 0;
  uStack_130 = 0;
  pcStack_148 = (char *)0x0;
  uStack_140 = 0;
  pcVar16 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar16 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar6 = s_X_PlayFab_Timestamp_14f57cb38._12_4_;
  uVar5 = s_X_PlayFab_Timestamp_14f57cb38._8_4_;
  uVar4 = s_X_PlayFab_Timestamp_14f57cb38._4_4_;
  uStack_138 = 0x13;
  uStack_130 = 0x1f;
  *(undefined4 *)pcVar16 = s_X_PlayFab_Timestamp_14f57cb38._0_4_;
  *(undefined4 *)(pcVar16 + 4) = uVar4;
  *(undefined4 *)(pcVar16 + 8) = uVar5;
  *(undefined4 *)(pcVar16 + 0xc) = uVar6;
  pcVar16[0xf] = 't';
  pcVar16[0x10] = 'a';
  pcVar16[0x11] = 'm';
  pcVar16[0x12] = 'p';
  pcVar16[0x13] = '\0';
  pcStack_148 = pcVar16;
  FUN_144b3a190(auStack_218,&pcStack_148,&pppppppuStack_b8);
  uStack_2d8 = uStack_2d8 & 0xffff0000;
  lVar17 = FUN_141f68930(&pppppppuStack_2f8,apppppppuStack_1c8);
  *(undefined4 *)(lVar17 + 0x28) = *(undefined4 *)(lVar17 + 0xe0);
  lStack_1d8 = lVar17 + 0x28;
  FUN_14034d0a0(lVar17 + 0x30,**(undefined8 **)(lVar17 + 0xe8));
  uVar15 = *(ulonglong *)(lVar17 + 0x60);
  fVar30 = (float)ceilf((float)*(ulonglong *)(lVar17 + 0x38) / *(float *)(lVar17 + 0x28));
  uVar23 = (longlong)(fVar30 - _DAT_14eee6700) & (longlong)fVar30 >> 0x3f | (longlong)fVar30;
  uVar25 = 8;
  if (8 < uVar23) {
    uVar25 = uVar23;
  }
  if (uVar15 < uVar25) {
    uVar23 = uVar15 * 8;
    if (uVar15 * 8 <= uVar25) {
      uVar23 = uVar25;
    }
    bVar29 = 0x1ff < uVar15;
    uVar15 = uVar23;
    if (bVar29) {
      uVar15 = uVar25;
    }
  }
  FUN_140077d80(lVar17 + 0x28,uVar15);
  FUN_140148b40(uVar9,lVar17);
  plVar27 = plStack_98;
  if (0xf < uStack_130) {
    uVar15 = uStack_130 + 1;
    pcVar16 = pcStack_148;
    if (0xfff < uVar15) {
      pcVar16 = *(char **)(pcStack_148 + -8);
      if ((char *)0x1f < pcStack_148 + (-8 - (longlong)pcVar16)) goto LAB_149c695e0;
      uVar15 = uStack_130 + 0x28;
    }
    thunk_FUN_140392840(pcVar16,uVar15);
  }
  if (0xf < uStack_150) {
    uVar15 = uStack_150 + 1;
    pcVar16 = pcStack_168;
    if (0xfff < uVar15) {
      pcVar16 = *(char **)(pcStack_168 + -8);
      if ((char *)0x1f < pcStack_168 + (-8 - (longlong)pcVar16)) goto LAB_149c695e0;
      uVar15 = uStack_150 + 0x28;
    }
    thunk_FUN_140392840(pcVar16,uVar15);
  }
  if (0xf < uStack_190) {
    uVar15 = uStack_190 + 1;
    lVar17 = lStack_1a8;
    if (0xfff < uVar15) {
      lVar17 = *(longlong *)(lStack_1a8 + -8);
      if (0x1f < (ulonglong)((lStack_1a8 + -8) - lVar17)) goto LAB_149c695e0;
      uVar15 = uStack_190 + 0x28;
    }
    thunk_FUN_140392840(lVar17,uVar15);
  }
  if (0xf < uStack_170) {
    uVar15 = uStack_170 + 1;
    pcVar16 = pcStack_188;
    if (0xfff < uVar15) {
      pcVar16 = *(char **)(pcStack_188 + -8);
      if ((char *)0x1f < pcStack_188 + (-8 - (longlong)pcVar16)) goto LAB_149c695e0;
      uVar15 = uStack_170 + 0x28;
    }
    thunk_FUN_140392840(pcVar16,uVar15);
  }
  if (0xf < uStack_70) {
    uVar15 = uStack_70 + 1;
    pppppppuVar14 = pppppppuStack_88;
    if (0xfff < uVar15) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_88[-1];
      if ((undefined1 *)0x1f <
          (undefined1 *)((longlong)pppppppuStack_88 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      uVar15 = uStack_70 + 0x28;
    }
    thunk_FUN_140392840(pppppppuVar14,uVar15);
  }
  if (0xf < uStack_d0) {
    uVar15 = uStack_d0 + 1;
    pcVar16 = pcStack_e8;
    if (0xfff < uVar15) {
      pcVar16 = *(char **)(pcStack_e8 + -8);
      if ((char *)0x1f < pcStack_e8 + (-8 - (longlong)pcVar16)) goto LAB_149c695e0;
      uVar15 = uStack_d0 + 0x28;
    }
    thunk_FUN_140392840(pcVar16,uVar15);
  }
  FUN_140148e00(&pppppppuStack_2f8);
  if ((undefined8 ******)0xf < ppppppuStack_50) {
    ppppppuVar12 = (undefined8 ******)((longlong)ppppppuStack_50 + 1);
    pppppppuVar14 = pppppppuStack_68;
    if ((undefined8 ******)0xfff < ppppppuVar12) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_68[-1];
      if ((undefined1 *)0x1f <
          (undefined1 *)((longlong)pppppppuStack_68 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      ppppppuVar12 = ppppppuStack_50 + 5;
    }
    thunk_FUN_140392840(pppppppuVar14,ppppppuVar12);
  }
  uVar15 = CONCAT44(uStack_10c,uStack_110);
  if (0xf < uVar15) {
    lVar19 = CONCAT44(uStack_128._4_4_,(undefined4)uStack_128);
    uVar25 = uVar15 + 1;
    lVar17 = lVar19;
    if (0xfff < uVar25) {
      lVar17 = *(longlong *)(lVar19 + -8);
      if (0x1f < (ulonglong)((lVar19 + -8) - lVar17)) goto LAB_149c695e0;
      uVar25 = uVar15 + 0x28;
    }
    thunk_FUN_140392840(lVar17,uVar25);
  }
  if (0xf < uStack_a0) {
    uVar15 = uStack_a0 + 1;
    pppppppuVar14 = pppppppuStack_b8;
    if (0xfff < uVar15) {
      pppppppuVar14 = (undefined8 *******)pppppppuStack_b8[-1];
      if (0x1f < (ulonglong)((longlong)pppppppuStack_b8 + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      uVar15 = uStack_a0 + 0x28;
    }
    thunk_FUN_140392840(pppppppuVar14,uVar15);
  }
  if (0xf < uStack_1b0) {
    uVar15 = uStack_1b0 + 1;
    pppppppuVar14 = apppppppuStack_1c8[0];
    if (0xfff < uVar15) {
      pppppppuVar14 = (undefined8 *******)apppppppuStack_1c8[0][-1];
      if (0x1f < (ulonglong)((longlong)apppppppuStack_1c8[0] + (-8 - (longlong)pppppppuVar14)))
      goto LAB_149c695e0;
      uVar15 = uStack_1b0 + 0x28;
    }
    thunk_FUN_140392840(pppppppuVar14,uVar15);
  }
  FUN_14e931e50(auStack_100);
  FUN_14e931e50(auStack_c8);
  uVar15 = plVar27[3];
  if (0xf < uVar15) {
    lVar17 = *plVar27;
    uVar25 = uVar15 + 1;
    lVar19 = lVar17;
    if (0xfff < uVar25) {
      lVar19 = *(longlong *)(lVar17 + -8);
      if (0x1f < (ulonglong)((lVar17 + -8) - lVar19)) goto LAB_149c695e0;
      uVar25 = uVar15 + 0x28;
    }
    thunk_FUN_140392840(lVar19,uVar25);
  }
  plVar27[2] = 0;
  plVar27[3] = 0xf;
  *(undefined1 *)plVar27 = 0;
  pppppuVar1 = param_5[3];
  if ((undefined8 *****)0xf < pppppuVar1) {
    pppppuVar2 = *param_5;
    pppppuVar24 = (undefined8 *****)((longlong)pppppuVar1 + 1);
    pppppuVar20 = pppppuVar2;
    if ((undefined8 *****)0xfff < pppppuVar24) {
      pppppuVar20 = (undefined8 *****)pppppuVar2[-1];
      if (0x1f < (ulonglong)((longlong)pppppuVar2 + (-8 - (longlong)pppppuVar20))) {
LAB_149c695e0:
                    /* WARNING: Subroutine does not return */
        _invoke_watson(0,0,0,0,0);
      }
      pppppuVar24 = pppppuVar1 + 5;
    }
    thunk_FUN_140392840(pppppuVar20,pppppuVar24);
  }
  return uVar9;
}



// =========================================================
// request: 14c019140
// function: FUN_14c019140 @ 14c019140 (body 14c019140..14c01b244)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */
/* WARNING: Restarted to delay deadcode elimination for space: ram */

undefined8 * FUN_14c019140(undefined8 *param_1,undefined8 *param_2,undefined8 *param_3)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  int iVar7;
  char *pcVar8;
  undefined8 uVar9;
  longlong lVar10;
  undefined8 *puVar11;
  undefined8 *puVar12;
  bool bVar13;
  undefined *puStack_3a8;
  undefined8 *puStack_3a0;
  undefined **ppuStack_370;
  undefined *puStack_368;
  undefined8 *puStack_360;
  undefined **ppuStack_330;
  undefined *puStack_328;
  undefined8 *puStack_320;
  undefined **ppuStack_2f0;
  undefined *puStack_2e8;
  undefined8 *puStack_2e0;
  undefined **ppuStack_2b0;
  undefined *puStack_2a8;
  undefined8 *puStack_2a0;
  undefined **ppuStack_270;
  undefined *puStack_268;
  undefined8 *puStack_260;
  undefined **ppuStack_230;
  undefined *puStack_228;
  undefined8 *puStack_220;
  undefined **ppuStack_1f0;
  undefined *puStack_1e8;
  undefined8 *puStack_1e0;
  undefined **ppuStack_1b0;
  undefined *puStack_1a8;
  undefined8 *puStack_1a0;
  undefined **ppuStack_170;
  undefined *puStack_168;
  undefined8 *puStack_160;
  undefined **ppuStack_130;
  undefined8 *puStack_128;
  undefined8 *puStack_120;
  undefined8 *puStack_118;
  undefined8 *puStack_110;
  undefined8 *puStack_108;
  undefined8 *puStack_100;
  undefined8 *puStack_f8;
  undefined8 *puStack_f0;
  undefined8 *puStack_e8;
  longlong *plStack_e0;
  longlong *plStack_d8;
  longlong *plStack_d0;
  longlong *plStack_c8;
  longlong *plStack_c0;
  longlong *plStack_b8;
  longlong *plStack_b0;
  longlong *plStack_a8;
  longlong *plStack_a0;
  undefined8 *puStack_98;
  longlong *plStack_90;
  undefined8 uStack_88;
  undefined8 uStack_80;
  undefined8 *puStack_70;
  undefined8 uStack_68;
  undefined8 uStack_60;
  char *pcStack_58;
  longlong lStack_50;
  undefined8 uStack_48;
  undefined8 uStack_40;
  undefined8 uStack_38;
  
  uStack_38 = 0xfffffffffffffffe;
  *param_1 = &UNK_14effbf20;
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar9 = s_vanilla_menus_preStartFlow_14f5220cf._18_8_;
  *(ulonglong *)(pcVar8 + 10) =
       CONCAT26(s_vanilla_menus_preStartFlow_14f5220cf._16_2_,
                s_vanilla_menus_preStartFlow_14f5220cf._10_6_);
  *(undefined8 *)(pcVar8 + 0x12) = uVar9;
  uVar9 = CONCAT62(s_vanilla_menus_preStartFlow_14f5220cf._10_6_,
                   s_vanilla_menus_preStartFlow_14f5220cf._8_2_);
  *(undefined8 *)pcVar8 = s_vanilla_menus_preStartFlow_14f5220cf._0_8_;
  *(undefined8 *)(pcVar8 + 8) = uVar9;
  pcVar8[0x1a] = '\0';
  *(undefined1 *)(param_1 + 2) = 1;
  lVar10 = _DAT_15259a2d0 + 1;
  param_1[3] = _DAT_15259a2d0;
  _DAT_15259a2d0 = lVar10;
  param_1[4] = pcVar8;
  param_1[5] = 0;
  param_1[6] = 0x1a;
  param_1[7] = 0x1f;
  param_1[8] = 0;
  param_1[9] = 0;
  param_1[10] = 0;
  param_1[0xb] = 0xf;
  param_1[0xc] = 0;
  param_1[0xd] = 0;
  param_1[0xe] = 0;
  param_1[0xf] = 0;
  param_1[0x10] = 0;
  param_1[0x11] = 0;
  param_1[0x12] = 0;
  param_1[0x13] = 0;
  param_1[0x14] = 0;
  param_1[0x15] = 0;
  param_1[0x16] = 0;
  param_1[0x17] = 0;
  param_1[0x18] = 0;
  param_1[0x1a] = param_1 + 0x1a;
  param_1[0x1b] = param_1 + 0x1a;
  *(undefined4 *)(param_1 + 0x1c) = 0;
  param_1[0x19] = &UNK_14efcc348;
  param_1[0x1e] = &UNK_14efcc358;
  *(undefined1 *)(param_1 + 0x1f) = 0;
  param_1[0x21] = param_1 + 0x21;
  param_1[0x22] = param_1 + 0x21;
  *(undefined4 *)(param_1 + 0x23) = 0;
  param_1[0x20] = &UNK_14efcc348;
  param_1[0x25] = &UNK_14efcc358;
  *param_1 = &UNK_14f45a6b0;
  param_1[1] = &UNK_14f45a6f0;
  if ((char *)*param_2 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*(char *)*param_2 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  uVar9 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  param_1[0x26] = uVar9;
  if ((char *)*param_2 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  if (*(char *)*param_2 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  puStack_70 = param_1;
  uVar9 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  puVar11 = puStack_70;
  puStack_70[0x27] = uVar9;
  if ((char *)param_3[6] == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*(char *)param_3[6] == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  puStack_70[0x28] = param_3[8];
  uVar9 = FUN_146234c90(param_2);
  puVar11[0x29] = uVar9;
  if ((char *)*param_3 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  puVar12 = puVar11 + 0x2a;
  if (*(char *)*param_3 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_3[2],puVar12);
  if ((char *)*param_3 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*(char *)*param_3 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_3[2],&pcStack_58);
  uVar9 = uStack_48;
  lVar10 = lStack_50;
  if (pcStack_58 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*pcStack_58 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (lVar10 != 0) {
    LOCK();
    piVar1 = (int *)(lVar10 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
    lVar10 = lStack_50;
    uStack_48 = 0;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
  }
  puVar11[0x2d] = uVar9;
  if ((char *)*param_3 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*(char *)*param_3 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_3[2],&pcStack_58);
  uVar9 = uStack_48;
  lVar10 = lStack_50;
  if (pcStack_58 == (char *)0x0) {
    _DAT_00000000 = 0xdeadc0de;
  }
  else if (*pcStack_58 == '\0') {
    _DAT_00000000 = 0xdeadc0de;
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (lVar10 != 0) {
    LOCK();
    piVar1 = (int *)(lVar10 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
    lVar10 = lStack_50;
    uStack_48 = 0;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
  }
  puVar11[0x2e] = uVar9;
  puStack_f0 = puVar11 + 0x2f;
  puVar11[0x2f] = &UNK_14f45d520;
  puVar11[0x30] = param_3;
  puVar11[0x36] = puStack_f0;
  puStack_98 = puVar11 + 0x37;
  puVar11[0x3e] = 0;
  puStack_128 = puVar12;
  if (param_3[0x1c] != 0) {
    uVar9 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)(param_3[0x1c],puStack_98);
    puStack_70[0x3e] = uVar9;
    puVar11 = puStack_70;
  }
  plStack_e0 = puVar11 + 0x3f;
  plStack_d8 = puVar11 + 0x41;
  plStack_d0 = puVar11 + 0x43;
  plStack_90 = puVar11 + 0x45;
  plStack_c8 = puVar11 + 0x47;
  plStack_c0 = puVar11 + 0x49;
  plStack_b8 = puVar11 + 0x4b;
  plStack_a0 = puVar11 + 0x4d;
  plStack_b0 = puVar11 + 0x4f;
  plStack_a8 = puVar11 + 0x51;
  puVar11[0x51] = 0;
  puVar11[0x52] = 0;
  puVar11[0x4f] = 0;
  puVar11[0x50] = 0;
  puVar11[0x4d] = 0;
  puVar11[0x4e] = 0;
  puVar11[0x4b] = 0;
  puVar11[0x4c] = 0;
  puVar11[0x49] = 0;
  puVar11[0x4a] = 0;
  puVar11[0x47] = 0;
  puVar11[0x48] = 0;
  puVar11[0x45] = 0;
  puVar11[0x46] = 0;
  puVar11[0x43] = 0;
  puVar11[0x44] = 0;
  puVar11[0x41] = 0;
  puVar11[0x42] = 0;
  puVar11[0x3f] = 0;
  puVar11[0x40] = 0;
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar5 = s_isPrimaryUserReady_14f51ccbb._12_4_;
  uVar4 = s_isPrimaryUserReady_14f51ccbb._8_4_;
  uVar3 = s_isPrimaryUserReady_14f51ccbb._4_4_;
  puVar11 = puStack_70 + 1;
  puStack_120 = puStack_70 + 0x53;
  *(undefined4 *)pcVar8 = s_isPrimaryUserReady_14f51ccbb._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar3;
  *(undefined4 *)(pcVar8 + 8) = uVar4;
  *(undefined4 *)(pcVar8 + 0xc) = uVar5;
  pcVar8[0x10] = 'd';
  pcVar8[0x11] = 'y';
  pcVar8[0x12] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x12;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_120,&pcStack_58,puVar11,0);
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar9 = s_shouldShowAccessibilitySettings_14f554373._23_8_;
  puStack_118 = puStack_70 + 0x69;
  *(ulonglong *)(pcVar8 + 0xf) =
       CONCAT71(s_shouldShowAccessibilitySettings_14f554373._16_7_,
                s_shouldShowAccessibilitySettings_14f554373[0xf]);
  *(undefined8 *)(pcVar8 + 0x17) = uVar9;
  uVar5 = s_shouldShowAccessibilitySettings_14f554373._12_4_;
  uVar4 = s_shouldShowAccessibilitySettings_14f554373._8_4_;
  uVar3 = s_shouldShowAccessibilitySettings_14f554373._4_4_;
  *(undefined4 *)pcVar8 = s_shouldShowAccessibilitySettings_14f554373._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar3;
  *(undefined4 *)(pcVar8 + 8) = uVar4;
  *(undefined4 *)(pcVar8 + 0xc) = uVar5;
  pcVar8[0x1f] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x1f;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_118,&pcStack_58,puVar11,0);
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar9 = s_shouldShowSafeAreaWarning_14f5b5c38._17_8_;
  puStack_110 = puStack_70 + 0x7f;
  *(ulonglong *)(pcVar8 + 9) =
       CONCAT17(s_shouldShowSafeAreaWarning_14f5b5c38[0x10],
                CONCAT43(s_shouldShowSafeAreaWarning_14f5b5c38._12_4_,
                         s_shouldShowSafeAreaWarning_14f5b5c38._9_3_));
  *(undefined8 *)(pcVar8 + 0x11) = uVar9;
  uVar5 = s_shouldShowSafeAreaWarning_14f5b5c38._12_4_;
  uVar4 = s_shouldShowSafeAreaWarning_14f5b5c38._8_4_;
  uVar3 = s_shouldShowSafeAreaWarning_14f5b5c38._4_4_;
  *(undefined4 *)pcVar8 = s_shouldShowSafeAreaWarning_14f5b5c38._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar3;
  *(undefined4 *)(pcVar8 + 8) = uVar4;
  *(undefined4 *)(pcVar8 + 0xc) = uVar5;
  pcVar8[0x19] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x19;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_110,&pcStack_58,puVar11,0);
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar9 = s_shouldShowAutoSaveWarning_14f5b5a0b._17_8_;
  puStack_108 = puStack_70 + 0x95;
  *(ulonglong *)(pcVar8 + 9) =
       CONCAT17(s_shouldShowAutoSaveWarning_14f5b5a0b[0x10],
                CONCAT43(s_shouldShowAutoSaveWarning_14f5b5a0b._12_4_,
                         s_shouldShowAutoSaveWarning_14f5b5a0b._9_3_));
  *(undefined8 *)(pcVar8 + 0x11) = uVar9;
  uVar5 = s_shouldShowAutoSaveWarning_14f5b5a0b._12_4_;
  uVar4 = s_shouldShowAutoSaveWarning_14f5b5a0b._8_4_;
  uVar3 = s_shouldShowAutoSaveWarning_14f5b5a0b._4_4_;
  *(undefined4 *)pcVar8 = s_shouldShowAutoSaveWarning_14f5b5a0b._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar3;
  *(undefined4 *)(pcVar8 + 8) = uVar4;
  *(undefined4 *)(pcVar8 + 0xc) = uVar5;
  pcVar8[0x19] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x19;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_108,&pcStack_58,puVar11,0);
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar9 = s_shouldShowPlatformSignInScreen_14f597748._22_8_;
  puStack_100 = puStack_70 + 0xab;
  *(ulonglong *)(pcVar8 + 0xe) =
       CONCAT62(s_shouldShowPlatformSignInScreen_14f597748._16_6_,
                s_shouldShowPlatformSignInScreen_14f597748._14_2_);
  *(undefined8 *)(pcVar8 + 0x16) = uVar9;
  uVar5 = s_shouldShowPlatformSignInScreen_14f597748._8_4_;
  uVar4 = s_shouldShowPlatformSignInScreen_14f597748._4_4_;
  uVar3 = CONCAT22(s_shouldShowPlatformSignInScreen_14f597748._14_2_,
                   s_shouldShowPlatformSignInScreen_14f597748._12_2_);
  *(undefined4 *)pcVar8 = s_shouldShowPlatformSignInScreen_14f597748._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar4;
  *(undefined4 *)(pcVar8 + 8) = uVar5;
  *(undefined4 *)(pcVar8 + 0xc) = uVar3;
  pcVar8[0x1e] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x1e;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_100,&pcStack_58,puVar11,0);
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  uVar9 = s_shouldShowXblFirstLaunchScreen_14f5977eb._22_8_;
  puStack_f8 = puStack_70 + 0xc1;
  *(ulonglong *)(pcVar8 + 0xe) =
       CONCAT62(s_shouldShowXblFirstLaunchScreen_14f5977eb._16_6_,
                s_shouldShowXblFirstLaunchScreen_14f5977eb._14_2_);
  *(undefined8 *)(pcVar8 + 0x16) = uVar9;
  uVar5 = s_shouldShowXblFirstLaunchScreen_14f5977eb._8_4_;
  uVar4 = s_shouldShowXblFirstLaunchScreen_14f5977eb._4_4_;
  uVar3 = CONCAT22(s_shouldShowXblFirstLaunchScreen_14f5977eb._14_2_,
                   s_shouldShowXblFirstLaunchScreen_14f5977eb._12_2_);
  *(undefined4 *)pcVar8 = s_shouldShowXblFirstLaunchScreen_14f5977eb._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar4;
  *(undefined4 *)(pcVar8 + 8) = uVar5;
  *(undefined4 *)(pcVar8 + 0xc) = uVar3;
  pcVar8[0x1e] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x1e;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_f8,&pcStack_58,puVar11,0);
  pcVar8 = (char *)(*(code *)PTR__guard_dispatch_icall_14f99ff70)(PTR_DAT_15233e1a8,0x20);
  if (pcVar8 == (char *)0x0) {
    FUN_1409bc760(0x20);
  }
  puVar12 = puStack_70;
  uVar5 = s_shouldShowBrandMoment_14f5363cf._12_4_;
  uVar4 = s_shouldShowBrandMoment_14f5363cf._8_4_;
  uVar3 = s_shouldShowBrandMoment_14f5363cf._4_4_;
  puStack_e8 = puStack_70 + 0xd7;
  *(undefined4 *)pcVar8 = s_shouldShowBrandMoment_14f5363cf._0_4_;
  *(undefined4 *)(pcVar8 + 4) = uVar3;
  *(undefined4 *)(pcVar8 + 8) = uVar4;
  *(undefined4 *)(pcVar8 + 0xc) = uVar5;
  pcVar8[0xd] = 'n';
  pcVar8[0xe] = 'd';
  pcVar8[0xf] = 'M';
  pcVar8[0x10] = 'o';
  pcVar8[0x11] = 'm';
  pcVar8[0x12] = 'e';
  pcVar8[0x13] = 'n';
  pcVar8[0x14] = 't';
  pcVar8[0x15] = '\0';
  lStack_50 = 0;
  uStack_48 = 0x15;
  uStack_40 = 0x1f;
  pcStack_58 = pcVar8;
  FUN_141765b20(puStack_e8,&pcStack_58,puVar11,0);
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar12[0x26],&uStack_88,0x179);
  puStack_2e8 = &UNK_14f45d550;
  puStack_2e0 = puVar12;
  ppuStack_2b0 = &puStack_2e8;
  pcStack_58 = (char *)0x0;
  FUN_1409bf230(*(longlong *)(uStack_88 + 8) + 0x78,&uStack_68,ppuStack_2b0,0,&pcStack_58);
  if (pcStack_58 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
  }
  if (ppuStack_2b0 != (undefined **)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_2b0,ppuStack_2b0 != &puStack_2e8);
  }
  puVar11 = puStack_70;
  if (&uStack_68 != plStack_e0) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puStack_70[0x40];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c019c98;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_e0;
      lStack_50 = plStack_e0[1];
      if (*plStack_e0 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c019c98:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar11[0x40];
    *(undefined4 *)(puVar11 + 0x3f) = uVar3;
    *(undefined4 *)((longlong)puVar11 + 0x1fc) = uVar4;
    *(undefined4 *)(puVar11 + 0x40) = uVar5;
    *(undefined4 *)((longlong)puVar11 + 0x204) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c019d68;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c019d68:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar11[0x26],&uStack_88,0x1b0);
  puStack_2a8 = &UNK_14f45d550;
  puStack_2a0 = puVar11;
  ppuStack_270 = &puStack_2a8;
  pcStack_58 = (char *)0x0;
  FUN_1409bf230(*(longlong *)(uStack_88 + 8) + 0x78,&uStack_68,ppuStack_270,0,&pcStack_58);
  if (pcStack_58 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
  }
  if (ppuStack_270 != (undefined **)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_270,ppuStack_270 != &puStack_2a8);
  }
  puVar11 = puStack_70;
  if (&uStack_68 != plStack_d8) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puStack_70[0x42];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c019ef7;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_d8;
      lStack_50 = plStack_d8[1];
      if (*plStack_d8 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c019ef7:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar11[0x42];
    *(undefined4 *)(puVar11 + 0x41) = uVar3;
    *(undefined4 *)((longlong)puVar11 + 0x20c) = uVar4;
    *(undefined4 *)(puVar11 + 0x42) = uVar5;
    *(undefined4 *)((longlong)puVar11 + 0x214) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c019fc8;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c019fc8:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar11[0x26],&uStack_88,0x1ae);
  puStack_268 = &UNK_14f45d550;
  puStack_260 = puVar11;
  ppuStack_230 = &puStack_268;
  pcStack_58 = (char *)0x0;
  FUN_1409bf230(*(longlong *)(uStack_88 + 8) + 0x78,&uStack_68,ppuStack_230,0,&pcStack_58);
  if (pcStack_58 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
  }
  if (ppuStack_230 != (undefined **)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_230,ppuStack_230 != &puStack_268);
  }
  puVar11 = puStack_70;
  if (&uStack_68 != plStack_d0) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puStack_70[0x44];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01a157;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_d0;
      lStack_50 = plStack_d0[1];
      if (*plStack_d0 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01a157:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar11[0x44];
    *(undefined4 *)(puVar11 + 0x43) = uVar3;
    *(undefined4 *)((longlong)puVar11 + 0x21c) = uVar4;
    *(undefined4 *)(puVar11 + 0x44) = uVar5;
    *(undefined4 *)((longlong)puVar11 + 0x224) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c01a228;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c01a228:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar11[0x26],&uStack_88,0x1b);
  puStack_228 = &UNK_14f45d550;
  puStack_220 = puVar11;
  ppuStack_1f0 = &puStack_228;
  pcStack_58 = (char *)0x0;
  FUN_1409bf230(*(longlong *)(uStack_88 + 8) + 0x78,&uStack_68,ppuStack_1f0,0,&pcStack_58);
  if (pcStack_58 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
  }
  if (ppuStack_1f0 != (undefined **)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_1f0,ppuStack_1f0 != &puStack_228);
  }
  puVar11 = puStack_70;
  if (&uStack_68 != plStack_c8) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puStack_70[0x48];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01a3b7;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_c8;
      lStack_50 = plStack_c8[1];
      if (*plStack_c8 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01a3b7:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar11[0x48];
    *(undefined4 *)(puVar11 + 0x47) = uVar3;
    *(undefined4 *)((longlong)puVar11 + 0x23c) = uVar4;
    *(undefined4 *)(puVar11 + 0x48) = uVar5;
    *(undefined4 *)((longlong)puVar11 + 0x244) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c01a488;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c01a488:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar11[0x26],&uStack_88,0x1e7);
  puStack_1e8 = &UNK_14f45d550;
  puStack_1e0 = puVar11;
  ppuStack_1b0 = &puStack_1e8;
  pcStack_58 = (char *)0x0;
  FUN_1409bf230(*(longlong *)(uStack_88 + 8) + 0x78,&uStack_68,ppuStack_1b0,0,&pcStack_58);
  if (pcStack_58 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
  }
  if (ppuStack_1b0 != (undefined **)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_1b0,ppuStack_1b0 != &puStack_1e8);
  }
  puVar11 = puStack_70;
  if (&uStack_68 != plStack_c0) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puStack_70[0x4a];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01a617;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_c0;
      lStack_50 = plStack_c0[1];
      if (*plStack_c0 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01a617:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar11[0x4a];
    *(undefined4 *)(puVar11 + 0x49) = uVar3;
    *(undefined4 *)((longlong)puVar11 + 0x24c) = uVar4;
    *(undefined4 *)(puVar11 + 0x4a) = uVar5;
    *(undefined4 *)((longlong)puVar11 + 0x254) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c01a6e8;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c01a6e8:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar11[0x26],&uStack_88,0x1c);
  puStack_1a8 = &UNK_14f45d550;
  puStack_1a0 = puVar11;
  ppuStack_170 = &puStack_1a8;
  pcStack_58 = (char *)0x0;
  FUN_1409bf230(*(longlong *)(uStack_88 + 8) + 0x78,&uStack_68,ppuStack_170,0,&pcStack_58);
  if (pcStack_58 != (char *)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
  }
  if (ppuStack_170 != (undefined **)0x0) {
    (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_170,ppuStack_170 != &puStack_1a8);
  }
  puVar11 = puStack_70;
  if (&uStack_68 != plStack_b8) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puStack_70[0x4c];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01a877;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_b8;
      lStack_50 = plStack_b8[1];
      if (*plStack_b8 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01a877:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar11[0x4c];
    *(undefined4 *)(puVar11 + 0x4b) = uVar3;
    *(undefined4 *)((longlong)puVar11 + 0x25c) = uVar4;
    *(undefined4 *)(puVar11 + 0x4c) = uVar5;
    *(undefined4 *)((longlong)puVar11 + 0x264) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c01a948;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c01a948:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  puVar12 = puStack_70;
  if (puVar11[0x3e] == 0) {
                    /* WARNING: Subroutine does not return */
    __Xbad_function_call_std__YAXXZ();
  }
  lVar10 = (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
  if (lVar10 != 0) {
    puStack_3a8 = &UNK_14f45d580;
    puStack_3a0 = puVar12;
    ppuStack_370 = &puStack_3a8;
    FUN_1465fc4e0(lVar10,&uStack_68);
    if (&uStack_68 != plStack_a0) {
      pcStack_58 = (char *)0x0;
      lStack_50 = 0;
      lVar10 = puVar12[0x4e];
      if (lVar10 != 0) {
        iVar7 = *(int *)(lVar10 + 8);
        do {
          if (iVar7 == 0) goto LAB_14c01aa67;
          LOCK();
          iVar2 = *(int *)(lVar10 + 8);
          bVar13 = iVar7 == iVar2;
          if (bVar13) {
            *(int *)(lVar10 + 8) = iVar7 + 1;
          }
          else {
            iVar7 = iVar2;
          }
          UNLOCK();
        } while (!bVar13);
        pcStack_58 = (char *)*plStack_a0;
        lStack_50 = plStack_a0[1];
        if (*plStack_a0 != 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        }
      }
LAB_14c01aa67:
      lVar10 = lStack_50;
      if (lStack_50 != 0) {
        LOCK();
        piVar1 = (int *)(lStack_50 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
          LOCK();
          piVar1 = (int *)(lVar10 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
          }
        }
      }
      uVar3 = (undefined4)uStack_68;
      uVar4 = uStack_68._4_4_;
      uVar5 = (undefined4)uStack_60;
      uVar6 = uStack_60._4_4_;
      uStack_68 = (char *)0x0;
      uStack_60 = 0;
      lVar10 = puVar12[0x4e];
      *(undefined4 *)(puVar12 + 0x4d) = uVar3;
      *(undefined4 *)((longlong)puVar12 + 0x26c) = uVar4;
      *(undefined4 *)(puVar12 + 0x4e) = uVar5;
      *(undefined4 *)((longlong)puVar12 + 0x274) = uVar6;
      if (lVar10 != 0) {
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        }
      }
    }
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    if (uStack_60 != 0) {
      iVar7 = *(int *)(uStack_60 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01ab38;
        LOCK();
        iVar2 = *(int *)(uStack_60 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(uStack_60 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = uStack_68;
      lStack_50 = uStack_60;
      if (uStack_68 != (char *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01ab38:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    if (uStack_60 != 0) {
      LOCK();
      piVar1 = (int *)(uStack_60 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar12[0x26],&uStack_68,0x24b);
  if ((char)uStack_60 == '\x01') {
    puStack_168 = &UNK_14f45d550;
    puStack_160 = puVar12;
    ppuStack_130 = &puStack_168;
    pcStack_58 = (char *)0x0;
    FUN_1409bf230(*(longlong *)(uStack_68 + 8) + 0x78,&uStack_88,ppuStack_130,0,&pcStack_58);
    if (pcStack_58 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(pcStack_58,1);
    }
    if (ppuStack_130 != (undefined **)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(ppuStack_130,ppuStack_130 != &puStack_168);
    }
    puVar12 = puStack_70;
    if (&uStack_88 != plStack_90) {
      pcStack_58 = (char *)0x0;
      lStack_50 = 0;
      lVar10 = puStack_70[0x46];
      if (lVar10 != 0) {
        iVar7 = *(int *)(lVar10 + 8);
        do {
          if (iVar7 == 0) goto LAB_14c01acc7;
          LOCK();
          iVar2 = *(int *)(lVar10 + 8);
          bVar13 = iVar7 == iVar2;
          if (bVar13) {
            *(int *)(lVar10 + 8) = iVar7 + 1;
          }
          else {
            iVar7 = iVar2;
          }
          UNLOCK();
        } while (!bVar13);
        pcStack_58 = (char *)*plStack_90;
        lStack_50 = plStack_90[1];
        if (*plStack_90 != 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        }
      }
LAB_14c01acc7:
      lVar10 = lStack_50;
      if (lStack_50 != 0) {
        LOCK();
        piVar1 = (int *)(lStack_50 + 8);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
          LOCK();
          piVar1 = (int *)(lVar10 + 0xc);
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (*piVar1 == 0) {
            (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
          }
        }
      }
      uVar3 = (undefined4)uStack_88;
      uVar4 = uStack_88._4_4_;
      uVar5 = (undefined4)uStack_80;
      uVar6 = uStack_80._4_4_;
      uStack_88 = (char *)0x0;
      uStack_80 = 0;
      lVar10 = puVar12[0x46];
      *(undefined4 *)(puVar12 + 0x45) = uVar3;
      *(undefined4 *)((longlong)puVar12 + 0x22c) = uVar4;
      *(undefined4 *)(puVar12 + 0x46) = uVar5;
      *(undefined4 *)((longlong)puVar12 + 0x234) = uVar6;
      if (lVar10 != 0) {
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
        }
      }
    }
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    if (uStack_80 != 0) {
      iVar7 = *(int *)(uStack_80 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01ad98;
        LOCK();
        iVar2 = *(int *)(uStack_80 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(uStack_80 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = uStack_88;
      lStack_50 = uStack_80;
      if (uStack_88 != (char *)0x0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01ad98:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    if (uStack_80 != 0) {
      LOCK();
      piVar1 = (int *)(uStack_80 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  puStack_368 = &UNK_14f45d5b0;
  ppuStack_330 = &puStack_368;
  puStack_360 = puVar12;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar12[0x29],&uStack_68,8);
  if (&uStack_68 != plStack_b0) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puVar12[0x50];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01aea7;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_b0;
      lStack_50 = plStack_b0[1];
      if (*plStack_b0 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01aea7:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar12[0x50];
    *(undefined4 *)(puVar12 + 0x4f) = uVar3;
    *(undefined4 *)((longlong)puVar12 + 0x27c) = uVar4;
    *(undefined4 *)(puVar12 + 0x50) = uVar5;
    *(undefined4 *)((longlong)puVar12 + 0x284) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c01af78;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c01af78:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  puStack_328 = &UNK_14f45d5b0;
  ppuStack_2f0 = &puStack_328;
  puStack_320 = puVar12;
  (*(code *)PTR__guard_dispatch_icall_14f99ff70)(puVar12[0x29],&uStack_68,8);
  if (&uStack_68 != plStack_a8) {
    pcStack_58 = (char *)0x0;
    lStack_50 = 0;
    lVar10 = puVar12[0x52];
    if (lVar10 != 0) {
      iVar7 = *(int *)(lVar10 + 8);
      do {
        if (iVar7 == 0) goto LAB_14c01b077;
        LOCK();
        iVar2 = *(int *)(lVar10 + 8);
        bVar13 = iVar7 == iVar2;
        if (bVar13) {
          *(int *)(lVar10 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar2;
        }
        UNLOCK();
      } while (!bVar13);
      pcStack_58 = (char *)*plStack_a8;
      lStack_50 = plStack_a8[1];
      if (*plStack_a8 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
LAB_14c01b077:
    lVar10 = lStack_50;
    if (lStack_50 != 0) {
      LOCK();
      piVar1 = (int *)(lStack_50 + 8);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
        LOCK();
        piVar1 = (int *)(lVar10 + 0xc);
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (*piVar1 == 0) {
          (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
        }
      }
    }
    uVar3 = (undefined4)uStack_68;
    uVar4 = uStack_68._4_4_;
    uVar5 = (undefined4)uStack_60;
    uVar6 = uStack_60._4_4_;
    uStack_68 = (char *)0x0;
    uStack_60 = 0;
    lVar10 = puVar12[0x52];
    *(undefined4 *)(puVar12 + 0x51) = uVar3;
    *(undefined4 *)((longlong)puVar12 + 0x28c) = uVar4;
    *(undefined4 *)(puVar12 + 0x52) = uVar5;
    *(undefined4 *)((longlong)puVar12 + 0x294) = uVar6;
    if (lVar10 != 0) {
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  pcStack_58 = (char *)0x0;
  lStack_50 = 0;
  if (uStack_60 != 0) {
    iVar7 = *(int *)(uStack_60 + 8);
    do {
      if (iVar7 == 0) goto LAB_14c01b148;
      LOCK();
      iVar2 = *(int *)(uStack_60 + 8);
      bVar13 = iVar7 == iVar2;
      if (bVar13) {
        *(int *)(uStack_60 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar2;
      }
      UNLOCK();
    } while (!bVar13);
    pcStack_58 = uStack_68;
    lStack_50 = uStack_60;
    if (uStack_68 != (char *)0x0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
LAB_14c01b148:
  lVar10 = lStack_50;
  if (lStack_50 != 0) {
    LOCK();
    piVar1 = (int *)(lStack_50 + 8);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lStack_50);
      LOCK();
      piVar1 = (int *)(lVar10 + 0xc);
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (*piVar1 == 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)(lVar10);
      }
    }
  }
  if (uStack_60 != 0) {
    LOCK();
    piVar1 = (int *)(uStack_60 + 0xc);
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (*piVar1 == 0) {
      (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
    }
  }
  FUN_14c01bd60(puVar12);
  return puVar12;
}



// =========================================================
// request: 0x140eea6340
// no function at or containing 0x140eea6340

// =========================================================
// request: 0x14e94b890
// function: tls_callback_0 @ 14e94b890 (body 14e94b890..14e94b8f5)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void tls_callback_0(undefined8 param_1,int param_2)

{
  longlong lVar1;
  longlong *plVar2;
  
  if ((param_2 == 2) &&
     (lVar1 = *(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)__tls_index * 8),
     *(char *)(lVar1 + 0x120) != '\x01')) {
    *(undefined1 *)(lVar1 + 0x120) = 1;
    for (plVar2 = (longlong *)&UNK_14f9a4358; plVar2 != (longlong *)&UNK_14f9a43c8;
        plVar2 = plVar2 + 1) {
      if (*plVar2 != 0) {
        (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
      }
    }
  }
  return;
}



// =========================================================
// request: 0x14e943700
// function: tls_callback_1 @ 14e943700 (body 14e943700..14e9437a4)
// =========================================================

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void tls_callback_1(undefined8 param_1,int param_2)

{
  longlong lVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  int *piVar5;
  
  if ((param_2 == 3) || (param_2 == 0)) {
    lVar1 = *(longlong *)((longlong)ThreadLocalStoragePointer + (ulonglong)__tls_index * 8);
    piVar5 = *(int **)(lVar1 + 0x10);
    if (*(int **)(lVar1 + 0x10) != (int *)0x0) {
      while( true ) {
        iVar3 = *piVar5 + -1;
        if (-1 < iVar3) {
          plVar4 = (longlong *)(piVar5 + ((longlong)iVar3 + 2) * 2);
          do {
            if (*plVar4 != 0) {
              (*(code *)PTR__guard_dispatch_icall_14f99ff70)();
            }
            plVar4 = plVar4 + -1;
            iVar3 = iVar3 + -1;
          } while (-1 < iVar3);
        }
        piVar2 = *(int **)(piVar5 + 2);
        if (piVar2 == (int *)0x0) break;
        free(piVar5);
        *(int **)(lVar1 + 0x10) = piVar2;
        piVar5 = piVar2;
      }
      *(undefined8 *)(lVar1 + 0x10) = 0;
    }
  }
  return;
}



