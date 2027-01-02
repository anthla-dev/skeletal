#include <bits/stdc++.h>
using namespace std;
struct Vertex {
    map<char, int> next, go;
    int parent, link = -1, out = -1;
    char by;
    vector<int> ends;
    Vertex(int p = -1, char c = '$') : parent(p), by(c) {}
};
vector<Vertex> t(1);
void add(string const& s, int id) {
    int v = 0;
    for (char c : s) {
        if (!t[v].next.count(c)) {
            t[v].next[c] = t.size();
            t.emplace_back(v, c);
        }
        v = t[v].next[c];
    }
    t[v].ends.push_back(id);
}
int go(int v, char c);
int link(int v) {
    if (t[v].link == -1) t[v].link = v == 0 || t[v].parent == 0 ? 0 : go(link(t[v].parent), t[v].by);
    return t[v].link;
}
int go(int v, char c) {
    auto known = t[v].go.find(c);
    if (known != t[v].go.end()) return known->second;
    auto child = t[v].next.find(c);
    int to = child != t[v].next.end() ? child->second : v == 0 ? 0 : go(link(v), c);
    return t[v].go[c] = to;
}
int main() {
    string text;
    int k;
    getline(cin, text);
    cin >> k;
    vector<string> words(k);
    for (int i = 0; i < k; i++) cin >> words[i], add(words[i], i);
    vector<vector<int>> found(k);
    int v = 0;
    for (int i = 0; i < (int)text.length(); i++) {
        v = go(v, text[i]);
        for (int u = v; u; u = link(u))
            for (int id : t[u].ends) found[id].push_back(i - (int)words[id].length() + 2);
    }
    for (int i = 0; i < k; i++) {
        cout << words[i] << ": ";
        if (found[i].empty())
            cout << "none";
        else
            copy(found[i].begin(), found[i].end(), ostream_iterator<int>(cout, " "));
        cout << endl;
    }
}
