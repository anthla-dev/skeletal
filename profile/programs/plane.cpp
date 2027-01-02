#include <bits/stdc++.h>
using namespace std;

const double TINY = 1e-9;

struct Vec {
    double x = 0, y = 0;
};
Vec operator+(Vec a, Vec b) { return {a.x + b.x, a.y + b.y}; }
Vec operator-(Vec a, Vec b) { return {a.x - b.x, a.y - b.y}; }
Vec operator*(double k, Vec a) { return {k * a.x, k * a.y}; }
double dot(Vec a, Vec b) { return a.x * b.x + a.y * b.y; }
double cross(Vec a, Vec b) { return a.x * b.y - a.y * b.x; }
double length(Vec a) { return sqrt(dot(a, a)); }
double angle_between(Vec a, Vec b) { return acos(dot(a, b) / (length(a) * length(b))); }
Vec turned_left(Vec a) { return {-a.y, a.x}; }
int side(double value) { return value < -TINY ? -1 : value > TINY; }
bool operator<(Vec a, Vec b) { return a.x < b.x - TINY || (abs(a.x - b.x) < TINY && a.y < b.y - TINY); }

struct Segment {
    Vec a, b;
    Vec foot_of(Vec p) const {
        Vec d = b - a;
        return a + dot(p - a, d) / dot(d, d) * d;
    }
    double distance_to(Vec p) const { return length(p - foot_of(p)); }
};

optional<Vec> crossing(Segment s, Segment t) {
    Vec d = s.b - s.a, e = t.b - t.a;
    double area = cross(d, e);
    if (abs(area) < TINY) return nullopt;
    return s.a + cross(t.a - s.a, e) / area * d;
}

struct Disc {
    Vec middle;
    double r;
};

vector<Vec> crossings(Disc c, Disc d) {
    Vec between = d.middle - c.middle;
    double far = length(between);
    if (far > c.r + d.r || far < abs(c.r - d.r) || far < TINY) return {};
    double along = (c.r * c.r - d.r * d.r + far * far) / (2 * far);
    double across = sqrt(max(0.0, c.r * c.r - along * along));
    Vec base = c.middle + along / far * between, off = across / far * turned_left(between);
    if (across < TINY) return {base};
    return {base + off, base - off};
}

vector<Vec> crossings(Disc c, Segment s) {
    Vec foot = s.foot_of(c.middle), d = s.b - s.a;
    double near = length(foot - c.middle);
    if (near > c.r) return {};
    double half = sqrt(c.r * c.r - near * near);
    return {foot + half / length(d) * d, foot - half / length(d) * d};
}

double area(const vector<Vec>& corners) {
    double twice = 0;
    for (size_t i = 0; i < corners.size(); i++) twice += cross(corners[i], corners[(i + 1) % corners.size()]);
    return fabs(twice) / 2;
}

bool is_inside(const vector<Vec>& corners, Vec p) {
    int turns = 0, n = corners.size();
    for (int i = 0; i < n; i++) {
        Vec a = corners[i], b = corners[(i + 1) % n];
        int where = side(cross(b - a, p - a)), from = side(a.y - p.y), to = side(b.y - p.y);
        if (where > 0 && from <= 0 && to > 0) turns++;
        if (where < 0 && from > 0 && to <= 0) turns--;
    }
    return turns != 0;
}

vector<Vec> left_part(const vector<Vec>& corners, Segment cut) {
    vector<Vec> kept;
    int n = corners.size();
    for (int i = 0; i < n; i++) {
        Vec from = corners[i], to = corners[(i + 1) % n];
        int here = side(cross(cut.b - cut.a, from - cut.a)), there = side(cross(cut.b - cut.a, to - cut.a));
        if (here >= 0) kept.push_back(from);
        if (here * there < 0) kept.push_back(*crossing(cut, {from, to}));
    }
    return kept;
}

vector<double> product(const vector<double>& a, const vector<double>& b) {
    vector<double> c(a.size() + b.size() - 1);
    for (size_t i = 0; i < a.size(); i++)
        for (size_t j = 0; j < b.size(); j++) c[i + j] += a[i] * b[j];
    return c;
}

double value_at(const vector<double>& c, double x) {
    double sum = 0;
    for (int i = c.size() - 1; i >= 0; i--) sum = sum * x + c[i];
    return sum;
}

double widest_pyramid(double surface) {
    auto volume = [&](double a) {
        double slant = (surface - a * a) / (2 * a);
        double height = slant > a / 2 ? sqrt(slant * slant - a * a / 4) : 0;
        return height > 0 ? 1.0 / 3 * a * a * height : 0;
    };
    double low = 1e-4, high = sqrt(surface);
    for (int step = 0; step < 100; step++) {
        double third = (high - low) / 3;
        if (volume(low + third) < volume(high - third)) low += third;
        else high -= third;
    }
    return volume(low);
}

int main() {
    mt19937 random(5);
    uniform_real_distribution<double> any(0, 1);
    int touching = 0;
    for (int round = 0; round < 100; round++) {
        Vec a{any(random), any(random)}, b{any(random), any(random)};
        Disc c{a, any(random)}, d{b, 1. * rand() / RAND_MAX};
        for (Vec p : crossings(c, d)) touching += abs(length(p - a) - c.r) < TINY;
        for (Vec p : crossings(c, Segment{a, b})) touching += Segment{a, b}.distance_to(p) < TINY;
    }
    printf("%d\n", touching);
    double w, h;
    while (scanf("%lf%lf", &w, &h) == 2) {
        vector<Vec> box = {{0, 0}, {w, 0}, {w, h}, {0, h}};
        printf("%.12lf %.12lf %d\n", area(box), area(left_part(box, {{0, 0}, {w, h}})), is_inside(box, {1, 1}));
        sort(box.begin(), box.end());
        map<Vec, int> corners;
        for (Vec corner : box) corners[corner]++;
        printf("%zu %.1f\n", corners.size(), box[0].x);
        vector<double> zero_at_three = {1};
        for (double x : {1., 2., 3.}) zero_at_three = product({-x, 1}, zero_at_three);
        printf("%.3f %.3f %.3f\n", value_at(zero_at_three, w), widest_pyramid(h), angle_between({w, h}, {1, 0}));
    }
}
