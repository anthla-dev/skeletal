#include <bits/stdc++.h>
using namespace std;
using point = complex<double>;
#define X real()
#define Y imag()
const double PI = acos(-1), EPS = 1e-9;
double dot(point a, point b) { return (conj(a) * b).X; }
double cross(point a, point b) { return (conj(a) * b).Y; }
int sign(double x) { return fabs(x) < EPS ? 0 : x > 0 ? 1 : -1; }
bool meet(point a, point b, point c, point d, point& where) {
    double down = cross(b - a, d - c);
    if (!sign(down)) return false;
    where = a + (b - a) * (cross(c - a, d - c) / down);
    return true;
}
struct Circle {
    point center;
    double radius;
    bool contains(const point& p) const { return abs(p - center) <= radius + EPS; }
};
double closest(vector<point>& p, int l, int r) {
    if (r - l <= 3) {
        double best = 1e300;
        for (int i = l; i < r; i++)
            for (int j = i + 1; j < r; j++) best = min(best, abs(p[i] - p[j]));
        sort(p.begin() + l, p.begin() + r, [](point a, point b) { return a.Y < b.Y; });
        return best;
    }
    int m = (l + r) / 2;
    double middle = p[m].X, best = min(closest(p, l, m), closest(p, m, r));
    inplace_merge(p.begin() + l, p.begin() + m, p.begin() + r, [](point a, point b) { return a.Y < b.Y; });
    vector<point> near;
    for (int i = l; i < r; i++) {
        if (abs(p[i].X - middle) >= best) continue;
        for (int j = (int)near.size() - 1; j >= 0 && p[i].Y - near[j].Y < best; j--)
            best = min(best, abs(p[i] - near[j]));
        near.push_back(p[i]);
    }
    return best;
}
int main() {
    int n;
    cin >> n;
    vector<point> p(n);
    for (point& q : p) {
        double x, y;
        cin >> x >> y;
        q = {x, y};
    }
    double area = 0;
    for (int i = 0; i < n; i++) area += cross(p[i], p[(i + 1) % n]);
    point middle = accumulate(p.begin(), p.end(), point(0, 0)) / double(n);
    sort(p.begin(), p.end(), [&](point a, point b) { return arg(a - middle) < arg(b - middle); });
    point where;
    if (n >= 4 && meet(p[0], p[2], p[1], p[3], where)) cout << where << '\n';
    Circle circle{middle, abs(p[0] - middle)};
    cout << count_if(p.begin(), p.end(), [&](point q) { return circle.contains(q); }) << '\n';
    cout << fixed << setprecision(6) << abs(area) / 2 << ' ' << PI * circle.radius * circle.radius << endl;
    sort(p.begin(), p.end(), [](point a, point b) { return a.X != b.X ? a.X < b.X : a.Y < b.Y; });
    cout << closest(p, 0, n) << ' ' << polar(1.0, PI / 3) << ' ' << sin(PI / 6) + cos(PI / 3) + tan(PI / 4)
         << '\n';
}
