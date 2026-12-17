// MSVC fixture for validating VCRUNTIME __std_type_info_* against our Rust
// reconstruction. Compile with clang-cl + lld-link against the xwin CRT/SDK,
// then run under Wine to print reference values.
//
// Build: see scripts/build-vcruntime-fixture.sh
#include <typeinfo>
#include <cstdio>

int main() {
    const std::type_info &ti = typeid(int);
    const char *raw = ti.raw_name();
    printf("raw bytes:");
    for (int i = 0; i < 12; i++) printf(" %02x", (unsigned char)raw[i]);
    printf("\n");
    printf("name=%s\n", ti.name());
    printf("hash_code=%zu\n", ti.hash_code());
    return 0;
}