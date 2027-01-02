#include <iostream>
#include <memory>
#include <string>
#include <vector>
#include <stdexcept>
using namespace std;

class Shape {
  public:
    Shape(const string& name) : name(name) { count++; }
    virtual ~Shape() { count--; }
    virtual double area() const = 0;
    virtual void print(ostream& out) const { out << name << " with area " << area(); }
    static int alive() { return count; }

  protected:
    string name;

  private:
    static int count;
};
int Shape::count = 0;

class Circle : public Shape {
  public:
    Circle(double r) : Shape("circle"), r(r) {}
    double area() const override { return 3.14159265358979 * r * r; }

  private:
    double r;
};

class Rectangle : public Shape {
  public:
    Rectangle(double w, double h) : Shape("rectangle"), w(w), h(h) {}
    double area() const override { return w * h; }
    void print(ostream& out) const override {
        Shape::print(out);
        out << " (" << w << " x " << h << ")";
    }
    bool isSquare() const { return w == h; }

  private:
    double w, h;
};

ostream& operator<<(ostream& out, const Shape& shape) {
    shape.print(out);
    return out;
}

class Account {
    string owner;
    double balance;

  public:
    Account(string owner, double balance = 0) : owner(move(owner)), balance(balance) {}
    void deposit(double amount) { balance += amount; }
    bool withdraw(double amount) {
        if (amount > balance) return false;
        balance -= amount;
        return true;
    }
    double getBalance() const { return balance; }
    friend bool operator==(const Account& a, const Account& b) { return a.owner == b.owner; }
};

int main() {
    vector<unique_ptr<Shape>> shapes;
    shapes.push_back(make_unique<Circle>(2));
    shapes.push_back(make_unique<Rectangle>(3, 4));
    shapes.emplace_back(new Rectangle(5, 5));
    double total = 0;
    for (const auto& shape : shapes) {
        cout << *shape << endl;
        total += shape->area();
        if (auto* rectangle = dynamic_cast<Rectangle*>(shape.get()))
            cout << (rectangle->isSquare() ? "square" : "not a square") << endl;
    }
    cout << "Total: " << total << ", alive: " << Shape::alive() << endl;
    shared_ptr<Account> first = make_shared<Account>("Ann", 100);
    weak_ptr<Account> seen = first;
    Account second("Bob");
    if (!first->withdraw(150)) cout << "Not enough money" << endl;
    second.deposit(20.5);
    cout << first->getBalance() + second.getBalance() << " " << (*first == second) << " " << seen.use_count()
         << endl;
    first.reset();
    cout << boolalpha << seen.expired() << endl;
    return 0;
}
