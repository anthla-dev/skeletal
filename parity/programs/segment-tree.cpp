#include <bits/stdc++.h>
using namespace std;
struct Tree {
    int n;
    vector<long long> sum, add;
    Tree(int size) : n(size), sum(4 * size), add(4 * size) {}
    void update(int node, int l, int r, int from, int to, long long value) {
        if (to < l || r < from) return;
        if (from <= l && r <= to) { sum[node] += value * (r - l + 1); add[node] += value; return; }
        int mid = (l + r) / 2;
        update(2 * node, l, mid, from, to, value);
        update(2 * node + 1, mid + 1, r, from, to, value);
        sum[node] = sum[2 * node] + sum[2 * node + 1] + add[node] * (r - l + 1);
    }
    long long query(int node, int l, int r, int from, int to, long long carried) {
        if (to < l || r < from) return 0;
        if (from <= l && r <= to) return sum[node] + carried * (r - l + 1);
        int mid = (l + r) / 2;
        return query(2 * node, l, mid, from, to, carried + add[node]) + query(2 * node + 1, mid + 1, r, from, to, carried + add[node]);
    }
};
int main() {
    int n = 50000;
    Tree tree(n);
    mt19937 rng(3);
    long long total = 0;
    for (int i = 0; i < 50000; i++) {
        int l = rng() % n, r = rng() % n;
        if (l > r) swap(l, r);
        tree.update(1, 0, n - 1, l, r, rng() % 1000);
        total ^= tree.query(1, 0, n - 1, l / 2, r, 0);
    }
    cout << total << '\n';
}
