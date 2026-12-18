// Independent benchmark client for the installed LRCalc C library.
#include <time.h>
#include <stdio.h>
#include <stdlib.h>
#include <lrcalc/ivlincomb.h>
#include <lrcalc/schur.h>

static double seconds(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return t.tv_sec + t.tv_nsec * 1e-9;
}

int main(int argc, char **argv) {
    int k = argc == 2 ? atoi(argv[1]) : 0;
    if (k < 5 || k > 10) return 1;
    ivector *out = iv_new(k), *in = iv_new(k - 1);
    if (!out || !in) abort();
    for (int i = 0; i < k; ++i) {
        if (i < k - 1) iv_elem(in, i) = k - 1 - i;
        iv_elem(out, i) = k - 1 - i + (k - 1) / 2 + (k % 2 == 0 && i < k / 2);
    }
    ivector *other = iv_new_copy(in);
    if (!other) abort();
    long long ans = schur_lrcoef(out, in, other);
    if (ans <= 0) abort();
    for (int i = 0; i < 7; ++i) {
        long calls = 0;
        double start = seconds(), elapsed;
        do {
            if (schur_lrcoef(out, in, other) != ans) abort();
            ++calls;
            elapsed = seconds() - start;
        } while (elapsed < 1.0);
        printf("C %d %lld %ld %.6f %.1f\n", k, ans, calls, elapsed, 1e9 * elapsed / calls);
    }
    iv_free(out);
    iv_free(in);
    iv_free(other);
    return 0;
}
