#include <bits/stdc++.h>
#include <immintrin.h>
#pragma GCC target("avx2")
int main() {
    __m256i a = _mm256_set1_epi32(3), b = _mm256_set1_epi32(4);
    alignas(32) int sum[8];
    _mm256_store_si256((__m256i*)sum, _mm256_add_epi32(a, b));
    std::cout << sum[0] + sum[7] << '\n';
}
