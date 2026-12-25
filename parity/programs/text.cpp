#include <bits/stdc++.h>
using namespace std;
int main() {
    string line;
    map<string, int> words;
    int lines = 0, blank = 0;
    while (getline(cin, line)) {
        lines++;
        if (!line.empty() && line.back() == '\r') line.pop_back();
        blank += line.empty();
        istringstream in(line);
        for (string word; in >> word;) words[word]++;
        line = regex_replace(line, regex("[aeiou]+"), "*");
        cout << line << '\n';
    }
    cout << lines << ' ' << blank << '\n';
    for (auto& [word, n] : words) cout << word << '=' << n << ' ';
    cout << '\n';
}
