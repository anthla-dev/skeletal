#include "template.h"
#include <string>
#include <regex>
#include <bits/stdc++.h>
#include <atcoder/dsu>
using namespace std;

int main() {
    atcoder::dsu sets(3);
    cout << sets.same(0, 1) << endl;
}
