#include <bits/stdc++.h>
using namespace std;

struct Shape {
    int width = 1, height = 2;
    string name{};
    int area(int depth) const { return depth * width * height; }
    bool operator==(const Shape&) const = default;
};

struct Flags {
    unsigned low : 3, high : 5;
};

union Bits {
    int number;
    float real;
    unsigned char bytes[4];
};

struct Buffer {
    int* data;
    int size;
    explicit Buffer(int size) : data(new int[size]()), size(size) {}
    Buffer(const Buffer& other) : data(new int[other.size]), size(other.size) { copy(other.data, other.data + size, data); }
    Buffer(Buffer&& other) noexcept : data(exchange(other.data, nullptr)), size(other.size) {}
    Buffer& operator=(Buffer other) {
        swap(data, other.data);
        swap(size, other.size);
        return *this;
    }
    ~Buffer() { delete[] data; }
};

enum class Colour { Red, Green, Blue };
enum { FIRST = 1, SECOND };

[[nodiscard]] int positive(int x) {
    if (x > 0) [[likely]]
        return x;
    return 0;
}
__attribute__((always_inline)) inline int next_of(int x) { return x + 1; }
__attribute__((noinline)) int same(int x) { return __builtin_expect(x, 1); }

int compare(const void* a, const void* b) { return *(const int*)a - *(const int*)b; }

const char* name_of(Colour colour) {
    using enum Colour;
    switch (colour) {
        case Red: return "red";
        case Green: return "green";
        default: break;
    }
    return "blue";
}

int main() {
    Shape shape{.width = 3, .name = "box"};
    int Shape::*side = &Shape::height;
    int (Shape::*area)(int) const = &Shape::area;
    cout << shape.*side << (shape.*area)(2) << shape.name << (shape == Shape{}) << '\n';

    Flags flags{5, 7};
    flags.low++;
    Bits bits;
    bits.real = 1.5f;
    cout << flags.low + flags.high << bits.number << int(bits.bytes[3]) << '\n';

    Buffer a(3), b = a, c = move(a);
    b = c;
    cout << b.size << b.data[0] << '\n';

    cout << name_of(Colour::Green) << static_cast<int>(Colour::Blue) << SECOND << FIRST << '\n';
    int moves[][2] = {{1, 0}, {0, 1}, {-1, 0}, {0, -1}};
    const char* names[] = {"down", "right", "up", "left"};
    for (auto [x, y] : moves) cout << x + y << names[x & 1] << ' ';

    int x = 5, y = 3, z;
    z = x > y ? x : y, x ^= y ^= x ^= y;
    cout << x << y << z << (x ?: y) << (x & 1 ? "odd" : "even") << -x / 2 << (x << 3 | y >> 1) << !x << ~y << '\n';
    unsigned big = -1;
    cout << big / 2 << (long long)1e18 << 1'000'000 << 0b101 << 017 << 0xff << sizeof(int) * x << '\n';

    double real = 3.7;
    int whole = (int)real, rounded = lround(real);
    short small = whole;
    unsigned char byte = 300;
    const int* constant = &whole;
    *const_cast<int*>(constant) = 2;
    cout << char('a' + whole) << rounded << small << int(byte) << int(*reinterpret_cast<const char*>(constant)) << '\n';

    int values[5] = {5, 3, 1, 2, 4};
    qsort(values, 5, sizeof(int), compare);
    int (*order)(const void*, const void*) = compare;
    cout << values[0] << order(values, values + 1) << '\n';

    [[maybe_unused]] int unused = 0;
    __builtin_prefetch(values);
    cout << positive(2) << next_of(1) << same(3) << '\n';
again:
    if (x-- > 0) goto again;
    do x++;
    while (x < 5);
    switch (x) {
        case 1:
        case 2: cout << 1; break;
        case 5: {
            static int times = 0;
            cout << ++times;
            break;
        }
        default: __builtin_unreachable();
    }
}
