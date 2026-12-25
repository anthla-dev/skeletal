#include <bits/stdc++.h>
using namespace std;
int main() {
    unordered_set<int> s;
    unordered_map<string, int> words;
    for (int i = 0; i < 30; i++) s.insert(i * 37), words[to_string(i * i)] = i;
    for (int x : s) cout << x << ' ';
    for (auto& [word, i] : words) cout << word << ' ';
    cout << '\n';
}
