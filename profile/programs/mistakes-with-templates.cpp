#include <bits/stdc++.h>
using namespace std;

struct Point {
    int x;
};

int main() {
    set<Point> points;
    points.insert({1});
    map<Point, int> ids;
    ids[{1}] = 2;
    unordered_map<pair<int, int>, int> seen;
    seen[{1, 2}] = 3;
    sort(points.begin(), points.end());
    vector<int> v;
    string s = v;
    v.push_back("a");
    cout << v;
    max(1, 2LL);
    sort(v);
}
