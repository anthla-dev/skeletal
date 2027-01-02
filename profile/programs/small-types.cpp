#include <iostream>
#include <vector>
#include <map>
#include <set>
#include <list>
#include <queue>
#include <array>
#include <tuple>
#include <cstdio>
#include <cstring>
#include <climits>
#include <string>
#include <algorithm>
#include <functional>
using namespace std;

struct Stop {
    char line;
    short at;
    bool is_last;
};

struct Board {
    int rows, columns;
    vector<int> heights[2];
    vector<vector<char>> cells;
    vector<vector<bool>> seen;
    explicit Board(int n) : rows(n), columns(n), cells(n, vector<char>(n, '.')), seen(n, vector<bool>(n)) {}
    bool is_level() const { return heights[0].size() == heights[1].size() && heights[0] == heights[1]; }
};

struct Hash {
    long long bases[2] = {911382323, 972663749}, mods[2] = {1000000007, 998244353};
    vector<long long> prefix[2], powers[2];
    Hash(const string& s) {
        for (int k = 0; k < 2; k++) {
            prefix[k].resize(s.size() + 1);
            powers[k].resize(s.size() + 1, 1);
            for (size_t i = 0; i < s.size(); i++) {
                prefix[k][i + 1] = (prefix[k][i] * bases[k] + s[i]) % mods[k];
                powers[k][i + 1] = powers[k][i] * bases[k] % mods[k];
            }
        }
    }
    pair<long long, long long> get(int l, int r) const {
        long long part[2];
        for (int k = 0; k < 2; k++) part[k] = ((prefix[k][r] - prefix[k][l] * powers[k][r - l]) % mods[k] + mods[k]) % mods[k];
        return {part[0], part[1]};
    }
    long long joined(int l, int r) const {
        auto [a, b] = get(l, r);
        return a << 32 | b;
    }
};

list<pair<int, int>> roads[4096];
int in[4096], out[4096];
map<pair<char, char>, int> numbers_of;
int number_of(char a, char b) {
    if (!numbers_of.count(make_pair(a, b))) {
        int next = numbers_of.size();
        numbers_of[make_pair(a, b)] = next;
    }
    return numbers_of[make_pair(a, b)];
}

vector<int> path;
void walk(int from) {
    while (roads[from].size()) {
        auto [to, road] = roads[from].front();
        roads[from].pop_front();
        walk(to);
        path.push_back(road);
    }
}

long long arranged(int n) {
    if (n <= 1) return 1;
    return (n - 1) * (arranged(n - 1) + arranged(n - 2)) % 1000003;
}

int main() {
    int n, l;
    cin >> n >> l;
    vector<pair<char, int>> moves(n);
    for (auto& [c, steps] : moves) cin >> c >> steps;
    sort(moves.begin(), moves.end());
    for (int i = 0; i < n; i++) printf("%c %d\n", moves[i].first, moves[i].second);
    vector<pair<string, char>> named(n);
    vector<pair<bool, long long>> chosen(n, {false, 1});
    vector<tuple<char, short, string>> entries;
    vector<Stop> stops(n);
    for (int i = 0; i < n; i++) {
        string name;
        cin >> name;
        named[i] = {name, name[0]};
        chosen[i] = {name.size() % 2 == 0, (long long)name.size()};
        entries.push_back(make_tuple(name.back(), (short)i, name));
        stops[i].line = name[0];
        stops[i].at = i * l;
        stops[i].is_last = i == n - 1;
    }
    stable_sort(stops.begin(), stops.end(), [](const Stop& a, const Stop& b) { return a.line != b.line ? a.line < b.line : a.at > b.at; });
    sort(entries.rbegin(), entries.rend());
    sort(named.begin(), named.end(), greater<>());
    set<char> kinds;
    map<char, vector<int>> places;
    map<char, bool> is_vowel = {{'a', true}, {'e', true}};
    for (const auto& [name, first] : named) {
        vector<char> letters(name.begin(), name.end());
        sort(letters.begin(), letters.end());
        letters.erase(unique(letters.begin(), letters.end()), letters.end());
        for (char c : letters) kinds.insert(c), places[c].push_back(letters.size());
    }
    for (char c : kinds) cout << c << places[c].size() << is_vowel[c] << (c < 'n' ? ',' : ';');

    int taste = 0, removed = INT_MAX, smallest = 0;
    for (int i = 0; i < n; i++) {
        int sum = 0;
        for (int j = 0; j < n; j++)
            if (j != i) sum += l + j;
        taste += l + i;
        if (abs(l + i) < removed) removed = abs(l + i), smallest = sum;
    }
    cout << '\n' << taste << ' ' << smallest << '\n';

    int table[n][l + 1], next[n], best[n];
    memset(table, 0, sizeof(table));
    for (int i = n - 1; i >= 0; i--) {
        best[i] = 1;
        next[i] = -1;
        for (int j = i + 1; j < n; j++) {
            table[j][0]++;
            if (stops[i].at < stops[j].at && best[i] < best[j] + 1) best[i] = best[j] + 1, next[i] = j;
        }
    }
    for (int at = max_element(best, best + n) - best; at != -1; at = next[at]) cout << at + 1 << ' ';

    char pieces[10][10], word[8];
    for (int i = 0; i < 3; i++) scanf("%s", pieces[i]);
    while (scanf("%7s", word) == 1 && strlen(word) == 3) {
        int from = number_of(word[0], word[1]), to = number_of(word[1], word[2]);
        roads[from].push_back({to, (int)roads[from].size()});
        out[from]++, in[to]++;
    }
    int start = 0, uneven = 0;
    for (int i = 0; i < (int)numbers_of.size(); i++) {
        if (out[i] == in[i] + 1) start = i;
        uneven += out[i] != in[i];
    }
    walk(start);
    reverse(path.begin(), path.end());
    puts(uneven == 0 || (uneven == 2 && path.size() > 1) ? "yes" : "no");

    Board board(8);
    for (int i = 0; i < board.rows; i++)
        for (int j = 0; j < board.columns; j++) {
            board.cells[i][j] = (i + j) % 2 ? '#' : '.';
            board.seen[i][j] = !board.seen[j][i];
            board.heights[i % 2].push_back(j);
        }
    for (const auto& row : board.cells) cout << string(row.begin(), row.end()) << '\n';
    array<array<int, 3>, 3> magic{};
    for (int i = 1, r = 0, c = 1; i <= 9; i++) {
        magic[r][c] = i;
        int up = (r + 2) % 3, right = (c + 1) % 3;
        if (magic[up][right]) r = (r + 1) % 3;
        else r = up, c = right;
    }
    string text = "abacabadabacaba";
    Hash hash(text);
    set<long long> different;
    for (int length = 1; length <= (int)text.size(); length++)
        for (int i = 0; i + length <= (int)text.size(); i++) different.insert(hash.joined(i, i + length));
    cout << board.is_level() << magic[1][1] << ' ' << different.size() << ' ' << (hash.get(0, 3) == hash.get(4, 7)) << ' ' << arranged(n % 20) << endl;
}
