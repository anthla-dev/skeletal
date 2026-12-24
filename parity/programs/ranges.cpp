#include <bits/stdc++.h>
using namespace std;
int main() {
    struct Item { string name; int cost; };
    vector<Item> items{{"b", 3}, {"a", 1}, {"c", 2}};
    ranges::sort(items, {}, &Item::cost);
    for (auto& [name, cost] : items) cout << name << cost;
    ranges::sort(items, greater{}, &Item::name);
    cout << ' ' << items[0].name << ' ';
    for (int x : views::iota(1, 20) | views::filter([](int i) { return i % 3 == 0; }) | views::transform([](int i) { return i * i; }) | views::take(4)) cout << x << ' ';
    vector<int> v{1, 2, 3, 4};
    for (int x : v | views::reverse | views::drop(1)) cout << x;
    cout << ' ' << ranges::max(v) << ranges::count_if(v, [](int x) { return x > 1; }) << ranges::contains(v, 3) << '\n';
    for (auto [x, y] : views::zip(v, items)) cout << x << y.name;
    auto w = v | views::transform([](int x) { return x * 2; }) | ranges::to<vector>();
    cout << ' ' << w.size() << ranges::fold_left(w, 0, plus<>()) << '\n';
}
