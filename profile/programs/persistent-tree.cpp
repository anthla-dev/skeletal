#include <cstdio>
#include <vector>
#include <algorithm>
#include <cstring>
using namespace std;
#define N 200005
#define lson l, m
#define rson m + 1, r
int n, q, tot, root[N], a[N];
struct node {
    int l, r, cnt;
} t[N * 20];
vector<int> v;
inline int getid(int x) { return lower_bound(v.begin(), v.end(), x) - v.begin() + 1; }
void insert(int l, int r, int x, int& y, int pos) {
    t[++tot] = t[x];
    t[tot].cnt++;
    y = tot;
    if (l == r) return;
    int m = l + r >> 1;
    if (pos <= m)
        insert(lson, t[x].l, t[y].l, pos);
    else
        insert(rson, t[x].r, t[y].r, pos);
}
int query(int l, int r, int x, int y, int k) {
    if (l == r) return l;
    int m = l + r >> 1, sum = t[t[y].l].cnt - t[t[x].l].cnt;
    return sum >= k ? query(lson, t[x].l, t[y].l, k) : query(rson, t[x].r, t[y].r, k - sum);
}
int main() {
    while (scanf("%d%d", &n, &q) != EOF) {
        memset(root, 0, sizeof(root));
        v.clear();
        tot = 0;
        for (int i = 1; i <= n; i++) {
            scanf("%d", &a[i]);
            v.push_back(a[i]);
        }
        sort(v.begin(), v.end());
        v.erase(unique(v.begin(), v.end()), v.end());
        for (int i = 1; i <= n; i++) insert(1, n, root[i - 1], root[i], getid(a[i]));
        for (int i = 1, x, y, k; i <= q; i++) {
            scanf("%d%d%d", &x, &y, &k);
            printf("%d\n", v[query(1, n, root[x - 1], root[y], k) - 1]);
        }
    }
    return 0;
}
