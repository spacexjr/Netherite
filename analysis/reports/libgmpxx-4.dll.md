# libgmpxx-4.dll

## Identity

- path: `./Minecraft26.63GDK/libgmpxx-4.dll`
- size: 30824 bytes
- sha256: `9a667d5dc4ca5a49d1d5fdbfa83866e0e04fbab1c304b49b67951498159a8246`
- format: PE32+ / AMD64 / DLL
- subsystem: WINDOWS_CUI
- image base: 0x39b550000
- entry point RVA: 0x1330
- alignment: section 0x1000, file 0x200
- timestamp: 1694763678
- TLS: true
- TLS callbacks: 0x24b0, 0x2480
- x64 exception-directory functions: 49
- relocation blocks (approx): 10

## Sections

| name | RVA | vsize | raw off | raw size | flags |
|---|---|---|---|---|---|
| .text | 0x1000 | 0x2418 | 0x400 | 0x2600 | XR |
| .data | 0x4000 | 0x70 | 0x2a00 | 0x200 | RW |
| .rdata | 0x5000 | 0xa4c | 0x2c00 | 0xc00 | R |
| .pdata | 0x6000 | 0x24c | 0x3800 | 0x400 | R |
| .xdata | 0x7000 | 0x25c | 0x3c00 | 0x400 | R |
| .bss | 0x8000 | 0x110 | 0x0 | 0x0 | RW |
| .edata | 0x9000 | 0x18b5 | 0x4000 | 0x1a00 | R |
| .idata | 0xb000 | 0xa70 | 0x5a00 | 0xc00 | RW |
| .CRT | 0xc000 | 0x58 | 0x6600 | 0x200 | RW |
| .tls | 0xd000 | 0x10 | 0x6800 | 0x200 | RW |
| .reloc | 0xe000 | 0x6c | 0x6a00 | 0x200 | R |

## Imports

| library | functions | delay |
|---|---|---|
| libgmp-10.dll | 12 | no |
| libgcc_s_seh-1.dll | 1 | no |
| KERNEL32.dll | 9 | no |
| msvcrt.dll | 15 | no |
| libstdc++-6.dll | 18 | no |

## Exports

- _Z22__gmp_istream_set_baseRSiRcRbS1_ @1 rva 0x1380
- _Z24__gmp_istream_set_digitsRNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEERSiRcRbi @2 rva 0x1430
- _Z26__gmpz_operator_in_nowhiteRSiP12__mpz_structc @3 rva 0x1c80
- _Z28__gmp_doprnt_integer_ostreamRSoP15doprnt_params_tPc @4 rva 0x1e30
- _Z28__gmp_doprnt_params_from_iosP15doprnt_params_tRSt9basic_iosIcSt11char_traitsIcEE @5 rva 0x1f00
- _ZNKSt5ctypeIcE8do_widenEc @6 rva 0x33d0
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE10has_denormE @7 rva 0x503c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE10is_boundedE @8 rva 0x5037
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE10is_integerE @9 rva 0x5059
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE11round_styleE @10 rva 0x5030
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE12has_infinityE @11 rva 0x5042
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE12max_digits10E @12 rva 0x505c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE12max_exponentE @13 rva 0x5048
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE12min_exponentE @14 rva 0x5050
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE13has_quiet_NaNE @15 rva 0x5041
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE14is_specializedE @16 rva 0x5068
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE14max_exponent10E @17 rva 0x5044
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE14min_exponent10E @18 rva 0x504c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE15has_denorm_lossE @19 rva 0x5039
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE15tinyness_beforeE @20 rva 0x5034
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE17has_signaling_NaNE @21 rva 0x5040
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE5radixE @22 rva 0x5054
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE5trapsE @23 rva 0x5035
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE6digitsE @24 rva 0x5064
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE8digits10E @25 rva 0x5060
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE8is_exactE @26 rva 0x5058
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE9is_iec559E @27 rva 0x5038
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE9is_moduloE @28 rva 0x5036
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpf_structS2_EE9is_signedE @29 rva 0x505a
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE10has_denormE @30 rva 0x5078
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE10is_boundedE @31 rva 0x5073
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE10is_integerE @32 rva 0x5095
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE11round_styleE @33 rva 0x506c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE12has_infinityE @34 rva 0x507e
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE12max_digits10E @35 rva 0x5098
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE12max_exponentE @36 rva 0x5084
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE12min_exponentE @37 rva 0x508c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE13has_quiet_NaNE @38 rva 0x507d
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE14is_specializedE @39 rva 0x50a4
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE14max_exponent10E @40 rva 0x5080
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE14min_exponent10E @41 rva 0x5088
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE15has_denorm_lossE @42 rva 0x5075
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE15tinyness_beforeE @43 rva 0x5070
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE17has_signaling_NaNE @44 rva 0x507c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE5radixE @45 rva 0x5090
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE5trapsE @46 rva 0x5071
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE6digitsE @47 rva 0x50a0
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE8digits10E @48 rva 0x509c
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE8is_exactE @49 rva 0x5094
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE9is_iec559E @50 rva 0x5074
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE9is_moduloE @51 rva 0x5072
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpq_structS2_EE9is_signedE @52 rva 0x5096
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE10has_denormE @53 rva 0x50b4
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE10is_boundedE @54 rva 0x50af
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE10is_integerE @55 rva 0x50d1
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE11round_styleE @56 rva 0x50a8
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE12has_infinityE @57 rva 0x50ba
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE12max_digits10E @58 rva 0x50d4
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE12max_exponentE @59 rva 0x50c0
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE12min_exponentE @60 rva 0x50c8
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE13has_quiet_NaNE @61 rva 0x50b9
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE14is_specializedE @62 rva 0x50e0
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE14max_exponent10E @63 rva 0x50bc
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE14min_exponent10E @64 rva 0x50c4
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE15has_denorm_lossE @65 rva 0x50b1
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE15tinyness_beforeE @66 rva 0x50ac
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE17has_signaling_NaNE @67 rva 0x50b8
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE5radixE @68 rva 0x50cc
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE5trapsE @69 rva 0x50ad
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE6digitsE @70 rva 0x50dc
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE8digits10E @71 rva 0x50d8
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE8is_exactE @72 rva 0x50d0
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE9is_iec559E @73 rva 0x50b0
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE9is_moduloE @74 rva 0x50ae
- _ZNSt14numeric_limitsI10__gmp_exprIA1_12__mpz_structS2_EE9is_signedE @75 rva 0x50d2
- _ZlsRSoPK12__mpf_struct @76 rva 0x20f0
- _ZlsRSoPK12__mpq_struct @77 rva 0x2240
- _ZlsRSoPK12__mpz_struct @78 rva 0x2290
- _ZrsRSiP12__mpf_struct @79 rva 0x1660
- _ZrsRSiP12__mpq_struct @80 rva 0x1ae0
- _ZrsRSiP12__mpz_struct @81 rva 0x1ba0
- __gmp_asprintf_funs_noformat @82 rva 0x5120

## Portability

- category: **A** (Compatible)
- rationale: bundled open-source runtime (MinGW/MSYS2); native Linux build exists
- priority: 40

## Status

- analysis: parsed
- implementation: not started
- validation: none
