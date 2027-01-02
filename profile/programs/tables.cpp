#include <bits/stdc++.h>
using namespace std;

vector<string> morse = {".-", "-...", "-.-.", "-..", ".", "..-.", "--.", "....", "..", ".---", "-.-", ".-..", "--",
                        "-.", "---", ".--.", "--.-", ".-.", "...", "-", "..-", "...-", ".--", "-..-", "-.--", "--.."};
vector<vector<int>> lines = {{0, 1, 2}, {3, 4, 5}, {6, 7, 8}, {0, 3, 6}, {1, 4, 7}, {2, 5, 8}, {0, 4, 8}, {2, 4, 6},
                             {0, 2, 4}, {4, 6, 8}, {0, 6, 4}, {2, 8, 4}, {1, 3, 5}, {3, 7, 5}, {1, 5, 7}, {1, 3, 7}};
vector<pair<int, string>> roman = {{1000, "M"}, {900, "CM"}, {500, "D"}, {400, "CD"}, {100, "C"}, {90, "XC"}, {50, "L"}, {40, "XL"}, {10, "X"}, {9, "IX"}, {5, "V"}, {4, "IV"}, {1, "I"}};
map<string, int> months = {{"January", 31}, {"February", 28}, {"March", 31}, {"April", 30}, {"May", 31}, {"June", 30}, {"July", 31}, {"August", 31}, {"September", 30}, {"October", 31}, {"November", 30}, {"December", 31}};
map<char, string> keys = {{'2', "abc"}, {'3', "def"}, {'4', "ghi"}, {'5', "jkl"}, {'6', "mno"}, {'7', "pqrs"}, {'8', "tuv"}, {'9', "wxyz"}};
map<char, char> closing = {{')', '('}, {']', '['}, {'}', '{'}};
unordered_map<char, pair<int, int>> moves = {{'U', {-1, 0}}, {'D', {1, 0}}, {'L', {0, -1}}, {'R', {0, 1}}};
set<string> names = {"Anna", "Boris", "Clara", "David", "Emil", "Farid", "Gita", "Hana", "Ivan", "Jana", "Kofi", "Lena", "Mira", "Noor", "Omar", "Pia"};
const string vowels = "aeiou", suits = "SHDC", ranks = "23456789TJQKA";
string number_words[] = {"zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"};
const char* segments[10] = {"abcefg", "cf", "acdeg", "acdfg", "bcdf", "abdfg", "abdefg", "acf", "abcdefg", "abcdfg"};
int knight[8][2] = {{1, 2}, {2, 1}, {-1, 2}, {-2, 1}, {1, -2}, {2, -1}, {-1, -2}, {-2, -1}};
double rates[][3] = {{1, 0.5, 0.25}, {2, 1, 0.5}, {4, 2, 1}};
char board[3][4] = {"XO.", ".X.", "O.X"};

string in_words(int n) {
    static const vector<string> tens = {"", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"};
    if (n < 20) return number_words[n];
    if (n < 100) return tens[n / 10] + (n % 10 ? "-" + number_words[n % 10] : "");
    return number_words[n / 100] + " hundred" + (n % 100 ? " and " + in_words(n % 100) : "");
}

string in_roman(int n) {
    string s;
    for (auto& [value, letters] : roman)
        while (n >= value) n -= value, s += letters;
    return s;
}

bool is_balanced(const string& s) {
    stack<char> open;
    for (char c : s) {
        if (!closing.count(c)) {
            if (c == '(' || c == '[' || c == '{') open.push(c);
        } else if (open.empty() || open.top() != closing[c]) return false;
        else open.pop();
    }
    return open.empty();
}

char winner() {
    for (auto& line : lines) {
        char a = board[line[0] / 3][line[0] % 3], b = board[line[1] / 3][line[1] % 3], c = board[line[2] / 3][line[2] % 3];
        if (a != '.' && a == b && b == c) return a;
    }
    return '?';
}

int main() {
    string word;
    int n;
    cin >> word >> n;
    for (char& c : word) {
        c = tolower(c);
        if (isalpha(c)) cout << morse[c - 'a'] << ' ';
        for (auto& [key, letters] : keys)
            if (letters.find(c) != string::npos) cout << key;
    }
    cout << '\n' << in_words(n % 1000) << '\n' << in_roman(n) << '\n';
    int vowel_count = 0;
    for (char c : word) vowel_count += vowels.find(c) != string::npos;
    cout << vowel_count << ' ' << is_balanced("{[()]}(") << winner() << '\n';

    int x = 0, y = 0;
    string path;
    cin >> path;
    for (char c : path) x += moves[c].first, y += moves[c].second;
    cout << x << ' ' << y << ' ' << abs(x) + abs(y) << '\n';
    int reachable = 0;
    for (auto& [dx, dy] : knight) reachable += x + dx >= 0 && y + dy >= 0;
    string month;
    while (cin >> month) {
        if (months.find(month) == months.end()) cout << (names.count(month) ? "a name" : "unknown") << '\n';
        else cout << months[month] << '\n';
    }
    vector<string> hand = {"TS", "9H", "AD", "2C", "KS"};
    sort(hand.begin(), hand.end(), [](const string& a, const string& b) { return make_pair(ranks.find(a[0]), suits.find(a[1])) < make_pair(ranks.find(b[0]), suits.find(b[1])); });
    for (const auto& card : hand) cout << card << (&card == &hand.back() ? "\n" : " ");
    int lit = 0;
    for (char d : to_string(n)) lit += strlen(segments[d - '0']);
    cout << lit << ' ' << reachable << ' ' << rates[n % 3][1] * n << '\n';
    vector<string> turned(3, string(3, ' ')), straight(board, board + 3);
    for (int i = 0; i < 3; i++)
        for (int j = 0; j < 3; j++) turned[j][2 - i] = board[i][j];
    if (turned == straight) cout << "the same\n";
    if (turned < straight || turned != vector<string>{"O..", ".XO", "X.X"}) cout << "other\n";
}
