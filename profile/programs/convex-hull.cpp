#include <bits/stdc++.h>
using namespace std;
typedef long double ld;
struct P {
    ld x, y;
    bool operator<(const P& o) const { return tie(x, y) < tie(o.x, o.y); }
    P operator-(const P& o) const { return {x - o.x, y - o.y}; }
    ld cross(const P& o) const { return x * o.y - y * o.x; }
};
int main() {
    int n;
    cin >> n;
    vector<P> p(n);
    for (auto& [x, y] : p) cin >> x >> y;
    sort(p.begin(), p.end());
    vector<P> h;
    for (int s = 0; s < 2; s++) {
        size_t k = h.size();
        for (auto& q : p) {
            while (h.size() >= k + 2 && (h.back() - h[h.size() - 2]).cross(q - h.back()) <= 0) h.pop_back();
            h.push_back(q);
        }
        h.pop_back();
        reverse(p.begin(), p.end());
    }
    ld area = 0, per = 0;
    for (size_t i = 0; i < h.size(); i++) {
        P a = h[i], b = h[(i + 1) % h.size()];
        area += a.cross(b);
        per += hypotl(a.x - b.x, a.y - b.y);
    }
    cout << fixed << setprecision(10) << fabsl(area) / 2 << ' ' << per << '\n';
    printf("%.3Lf\n", atan2l(1, 2));
}
