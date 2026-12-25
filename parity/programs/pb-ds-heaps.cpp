#include <bits/extc++.h>
using namespace std;
namespace pbds = __gnu_pbds;
template <class Tag> using Heap = pbds::priority_queue<pair<long long, int>, greater<pair<long long, int>>, Tag>;
template <class Tag> long long dijkstra() {
    const int n = 20000;
    mt19937 rng(11);
    vector<vector<pair<int, int>>> graph(n);
    for (int i = 1; i < n; i++) graph[i - 1].push_back({i, 1000}), graph[rng() % i].push_back({i, (int)(rng() % 100000)});
    for (int i = 0; i < 3 * n; i++) graph[rng() % n].push_back({(int)(rng() % n), (int)(rng() % 100000)});
    vector<long long> dist(n, 1e18);
    vector<typename Heap<Tag>::point_iterator> place(n);
    Heap<Tag> heap;
    for (int i = 0; i < n; i++) place[i] = heap.push({dist[i], i});
    dist[0] = 0, heap.modify(place[0], {0, 0});
    long long sum = 0;
    while (!heap.empty()) {
        auto [d, at] = heap.top();
        heap.pop();
        sum += d;
        for (auto [to, cost] : graph[at]) if (d + cost < dist[to]) dist[to] = d + cost, heap.modify(place[to], {dist[to], to});
    }
    return sum;
}
template <class Tag> void join(const char* name) {
    Heap<Tag> a, b;
    for (int i = 0; i < 5; i++) a.push({i * 2, i}), b.push({i * 3, i});
    a.join(b);
    a.erase(a.begin());
    cout << name << ' ' << a.size() << ' ' << b.size() << ": ";
    while (!a.empty()) a.size() > 8 ? void() : void(cout << a.top().first << ' '), a.pop();
    cout << '\n';
}
int main() {
    cout << dijkstra<pbds::pairing_heap_tag>() << ' ' << dijkstra<pbds::thin_heap_tag>() << ' ';
    cout << dijkstra<pbds::binomial_heap_tag>() << ' ' << dijkstra<pbds::rc_binomial_heap_tag>() << '\n';
    pbds::priority_queue<int> plain;
    for (int x : {3, 9, 4}) plain.push(x);
    cout << plain.top() << ' ' << plain.size() << '\n';
    join<pbds::pairing_heap_tag>("pairing"), join<pbds::binary_heap_tag>("binary"), join<pbds::thin_heap_tag>("thin");
    join<pbds::binomial_heap_tag>("binomial"), join<pbds::rc_binomial_heap_tag>("rc");
}
