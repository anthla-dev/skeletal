#include <bits/stdc++.h>
static char input[1 << 16], output[1 << 16];
size_t at, size, used;
int get() {
    if (at == size) {
        size = fread(input, 1, sizeof input, stdin);
        at = 0;
        if (!size) return -1;
    }
    return input[at++];
}
long long number() {
    int c = get();
    while (c != '-' && !isdigit(c)) c = get();
    bool negative = c == '-';
    if (negative) c = get();
    long long x = 0;
    for (; isdigit(c); c = get()) x = x * 10 + c - '0';
    return negative ? -x : x;
}
int main() {
    int n = number();
    long long sum = 0;
    for (int i = 0; i < n; i++) {
        long long x = number();
        sum += x;
        used += sprintf(output + used, "%lld ", sum);
    }
    output[used++] = '\n';
    fwrite(output, 1, used, stdout);
}
