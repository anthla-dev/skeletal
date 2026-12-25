#include <bits/stdc++.h>
using namespace std;

const int MOD = 1000003;
int destroyed = 0;

struct Counted {
    int depth;
    ~Counted() { destroyed += depth & 1; }
};

int down(int depth, int bottom) {
    if (depth == bottom) throw depth;
    return down(depth + 1, bottom) * 2 % MOD + depth;
}

int cleaned(int depth, int bottom) {
    Counted c{depth};
    if (depth == bottom) throw depth;
    return cleaned(depth + 1, bottom) + c.depth;
}

long long again(int depth, int bottom) {
    if (depth == bottom) throw 0LL;
    try {
        return again(depth + 1, bottom);
    } catch (long long passed) {
        throw passed + depth;
    }
}

int plain(int depth) { return depth ? plain(depth - 1) * 2 % MOD + 1 : 0; }

int nested(int depth) {
    if (depth == 0) return 0;
    int got = 1;
    try {
        if (depth % 16 == 0) down(0, 2500);
    } catch (int thrown) {
        got = thrown;
    }
    return nested(depth - 1) * 2 % MOD + got;
}

int main() {
    int n;
    cin >> n;
    long long total = 0;
    for (int round = 0; round < 5; round++) {
        try {
            total += down(0, n);
        } catch (int depth) {
            total += depth;
        }
    }
    cout << total << ' ' << plain(n) << endl;
    try {
        cleaned(0, n);
    } catch (int depth) {
        cout << depth << ' ' << destroyed << endl;
    }
    try {
        again(0, min(n, 100000));
    } catch (long long sum) {
        cout << sum << endl;
    }
    cout << nested(min(n, 30000)) << endl;
    long long small = 0;
    for (int i = 0; i < 2000; i++) {
        try {
            down(0, 100);
        } catch (int depth) {
            small += depth;
        }
    }
    for (int i = 0; i < 1000000; i++) small += plain(i % 8);
    cout << small << ' ' << plain(n) << endl;
}
