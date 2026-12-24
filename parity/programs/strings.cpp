#include <bits/stdc++.h>
using namespace std;
int main() {
    string s = "competitive programming";
    cout << s.substr(4, 7) << ' ' << s.find("pro") << ' ' << (s.find('z') == string::npos) << ' ' << s.rfind('m') << ' ' << s.find_first_of("xyzp") << '\n';
    s.replace(0, 11, "fun");
    s.insert(3, "!!");
    s.erase(4, 1);
    cout << s << ' ' << (s.compare("fun") > 0) << ' ' << (s < "game") << '\n';
    cout << to_string(1.5) << ' ' << to_string(-7) << ' ' << to_string(1LL << 60) << ' ' << stoi("  42abc") << ' ' << stoll("-9000000000") << ' ' << stod("2.5e3") << ' ' << stoi("ff", nullptr, 16) << '\n';
    stringstream in("3 apples and 4 pears");
    string word;
    int count = 0;
    while (in >> word) count += isdigit(word[0]) ? stoi(word) : 0;
    cout << count << '\n';
    transform(s.begin(), s.end(), s.begin(), ::toupper);
    reverse(s.begin(), s.end());
    cout << s << ' ' << string_view(s).substr(0, 4) << ' ' << s.starts_with("GN") << '\n';
    string binary = bitset<8>(37).to_string();
    cout << binary << ' ' << bitset<8>(binary).to_ulong() << ' ' << count_if(binary.begin(), binary.end(), [](char c) { return c == '1'; }) << '\n';
}
