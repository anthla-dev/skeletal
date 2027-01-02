#include <bits/stdc++.h>
#define eps 1e-9
using namespace std;
typedef vector<double> vd;
int gauss(vector<vd> a, vd& x) {
    int n = a.size(), m = a[0].size() - 1;
    vector<int> where(m, -1);
    for (int col = 0, row = 0; col < m && row < n; ++col) {
        int sel = row;
        for (int i = row; i < n; ++i)
            if (abs(a[i][col]) > abs(a[sel][col])) sel = i;
        if (abs(a[sel][col]) < eps) continue;
        swap(a[sel], a[row]);
        where[col] = row;
        for (int i = 0; i < n; ++i)
            if (i != row) {
                double c = a[i][col] / a[row][col];
                for (int j = col; j <= m; ++j) a[i][j] -= a[row][j] * c;
            }
        ++row;
    }
    x.assign(m, 0);
    for (int i = 0; i < m; ++i)
        if (where[i] != -1) x[i] = a[where[i]][m] / a[where[i]][i];
    for (int i = 0; i < n; ++i) {
        double sum = 0;
        for (int j = 0; j < m; ++j) sum += x[j] * a[i][j];
        if (fabs(sum - a[i][m]) > eps) return 0;
    }
    return count(where.begin(), where.end(), -1) ? 2 : 1;
}
double simpson(double (*f)(double), double a, double b) {
    double h = (b - a) / 1000, s = f(a) + f(b);
    for (int i = 1; i < 1000; i++) s += f(a + h * i) * (i % 2 ? 4 : 2);
    return s * h / 3;
}
double bell(double x) { return exp(-x * x / 2) / sqrt(2 * M_PI); }
int main() {
    int n, m;
    if (scanf("%d %d", &n, &m) < 2) return 0;
    vector<vd> a(n, vd(m + 1));
    for (auto& row : a)
        for (double& x : row) scanf("%lf", &x);
    vd x;
    switch (gauss(a, x)) {
        case 0: printf("no solution\n"); break;
        case 1:
            for (double v : x) printf("%.6lf ", v);
            printf("\n");
            break;
        default: printf("many solutions\n");
    }
    double lo = 0, hi = 10;
    while (hi - lo > 1e-7) {
        double a1 = lo + (hi - lo) / 3, b1 = hi - (hi - lo) / 3;
        auto f = [](double v) { return pow(v - 3.3, 2) + log(v + 1) + cbrt(v); };
        if (f(a1) < f(b1))
            hi = b1;
        else
            lo = a1;
    }
    printf("%.4f %g %e %5.2f|%-8d|%08d|%+d\n", lo, simpson(bell, -3, 3), 12345.678,
        ceil(2.1) + floor(2.9) + round(2.5), 42, 42, 42);
    return 0;
}
