#include <bits/stdc++.h>
#include <ext/pb_ds/assoc_container.hpp>
#include <ext/pb_ds/priority_queue.hpp>
#include <ext/pb_ds/tree_policy.hpp>
using namespace std;
using namespace __gnu_pbds;

int alive = 0, copies_left = -1;

struct Value {
    int v;
    Value(int v = 0) : v(v) { alive++; }
    Value(const Value& other) : v(other.v) {
        if (copies_left == 0) throw runtime_error("no more copies");
        if (copies_left > 0) copies_left--;
        alive++;
    }
    Value& operator=(const Value&) = default;
    ~Value() { alive--; }
    bool operator<(const Value& other) const { return v < other.v; }
    bool operator==(const Value& other) const { return v == other.v; }
};

struct Hash {
    size_t operator()(const Value& value) const { return value.v * 2654435761u; }
};

template <class T>
using Ordered = tree<T, null_type, less<T>, rb_tree_tag, tree_order_statistics_node_update>;

template <class Container, class Add>
void copy_until_it_throws(const char* name, Add add) {
    Container full;
    for (int i = 0; i < 40; i++) add(full, Value(i * 7 % 40));
    const int before = alive;
    for (int allowed : {0, 1, 25}) {
        copies_left = allowed;
        try {
            Container copy(full);
            cout << name << " copied " << copy.size() << "\n";
        } catch (const runtime_error& e) {
            cout << name << ": " << e.what() << ", " << alive - before << " left behind\n";
        }
        copies_left = -1;
    }
    Container copy(full);
    cout << name << ' ' << copy.size() << ' ' << full.size() << "\n";
}

int main() {
    Ordered<int> low, high;
    for (int i = 0; i < 10; i++) low.insert(i), high.insert(i + 5);
    try {
        low.join(high);
        cout << "joined\n";
    } catch (const join_error&) {
        cout << "join_error " << low.size() << ' ' << high.size() << "\n";
    }
    low.split(4, high);
    cout << low.size() << ' ' << high.size() << "\n";
    low.join(high);
    cout << low.size() << ' ' << high.size() << ' ' << low.order_of_key(6) << "\n";

    copy_until_it_throws<Ordered<Value>>("tree", [](auto& t, const Value& v) { t.insert(v); });
    copy_until_it_throws<cc_hash_table<Value, null_type, Hash>>("cc_hash_table", [](auto& t, const Value& v) { t.insert(v); });
    copy_until_it_throws<__gnu_pbds::priority_queue<Value, less<Value>, pairing_heap_tag>>("pairing heap", [](auto& t, const Value& v) { t.push(v); });
    copy_until_it_throws<__gnu_pbds::priority_queue<Value, less<Value>, binary_heap_tag>>("binary heap", [](auto& t, const Value& v) { t.push(v); });
    cout << alive << " alive\n";
}
