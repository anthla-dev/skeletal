#include <bits/stdc++.h>
using namespace std;

int main() {
    valarray<int> values{1, 2, 3};
    values *= 2;
    cout << values.sum() << values.max() << '\n';

    vector<int> a{1, 2}, b{3, 4}, c;
    cout << inner_product(a.begin(), a.end(), b.begin(), 0) << equal(a.begin(), a.end(), b.begin()) << '\n';
    merge(a.begin(), a.end(), b.begin(), b.end(), back_inserter(c));
    set_union(a.begin(), a.end(), b.begin(), b.end(), back_inserter(c));
    copy(c.begin(), c.end(), ostream_iterator<int>(cout, " "));
    partial_sort(c.begin(), c.begin() + 2, c.end());
    stable_sort(c.begin(), c.end());
    c.erase(unique(c.begin(), c.end()), c.end());
    do cout << c[0];
    while (prev_permutation(c.begin(), c.end()));
    rotate(c.begin(), c.begin() + 1, c.end());
    nth_element(c.begin(), c.begin() + 1, c.end());
    partial_sum(c.begin(), c.end(), c.begin());
    cout << is_sorted(c.begin(), c.end()) << *max_element(c.begin(), c.end()) << count(c.begin(), c.end(), 1) << '\n';

    vector<tuple<int, int, string>> rows;
    rows.emplace_back(1, 2, "a");
    sort(rows.rbegin(), rows.rend());
    int x, y;
    tie(x, y) = make_pair(5, 6);
    auto [first, second, name] = rows[0];
    cout << first + second + x + y << name << get<0>(rows[0]) << '\n';

    println("{} {:.3f} {:>5}", 1, 2.5, "x");
    print("{}", vector{1, 2});
    cout << format("{:05d}", 42) << '\n';

    auto start = chrono::high_resolution_clock::now();
    while (chrono::duration<double>(chrono::high_resolution_clock::now() - start).count() < 0.001) x++;
    srand(time(0));
    cout << rand() % 1 << '\n';

    long double precise = 2;
    cin >> precise;
    cout << fixed << setprecision(15) << sqrtl(precise) << powl(precise, 0.5L) << floorl(precise) << '\n';
    printf("%.12Lf\n", precise);

    once_flag once;
    call_once(once, [] { cout << 1; });
    atomic<int> counter{0};
    counter++;
    counter.fetch_add(2);
    cout << counter << '\n';
}
