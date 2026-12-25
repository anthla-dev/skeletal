#include <bits/stdc++.h>
int main() {
    int a;
    long long b;
    double d;
    char s[20], c;
    while (scanf("%d %lld %lf %19s %c", &a, &b, &d, s, &c) == 5) {
        printf("%d|%5d|%-5d|%05d|%+d|%x|%X|%o\n", a, a, a, a, a, a, a, a);
        printf("%lld|%20lld|%llu\n", b, b, (unsigned long long)b);
        printf("%f|%.0f|%.10f|%g|%e|%10.3f|%-10.2f|\n", d, d, d, d, d, d, d);
        printf("%s|%10s|%-10s|%.3s|%c|%%\n", s, s, s, s, c);
    }
    puts("done");
}
