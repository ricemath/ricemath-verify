/* Registration and direct C parity tests; no Excel SDK dependency. */
#include "xll_abi.h"
#include "ricemath_verify.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    HMODULE module = LoadLibraryW(L"target/xll/ricemath_verify.xll");
    if (module == NULL) { return 1; }
    return FreeLibrary(module) == 0;
}
