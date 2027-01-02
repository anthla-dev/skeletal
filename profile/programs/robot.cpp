#include <iostream>
#include <map>
#include <string>
#include <sstream>
#include <functional>
#include <vector>
#include <iomanip>
#include <cmath>
using namespace std;
enum class Direction { North, East, South, West };
struct Robot {
    int x = 0, y = 0;
    Direction facing = Direction::North;
    double battery = 100.0;
};
Direction turn(Direction d, int by) { return static_cast<Direction>((static_cast<int>(d) + by + 4) % 4); }
const char* name(Direction d) {
    switch (d) {
        case Direction::North: return "north";
        case Direction::East: return "east";
        case Direction::South: return "south";
        case Direction::West: return "west";
    }
    return "?";
}
void step(Robot& robot, int count) {
    switch (robot.facing) {
        case Direction::North: robot.y += count; break;
        case Direction::East: robot.x += count; break;
        case Direction::South: robot.y -= count; break;
        default: robot.x -= count;
    }
    robot.battery -= 0.5 * abs(count);
}
int main() {
    Robot robot;
    vector<string> history;
    map<string, function<void(istringstream&)>> commands = {
        {"left", [&](istringstream&) { robot.facing = turn(robot.facing, -1); }},
        {"right", [&](istringstream&) { robot.facing = turn(robot.facing, 1); }},
        {"walk",
            [&](istringstream& in) {
                int count = 1;
                in >> count;
                step(robot, count);
            }},
        {"history",
            [&](istringstream&) {
                for (size_t i = 0; i < history.size(); i++)
                    cout << setw(3) << i + 1 << ". " << history[i] << "\n";
            }},
    };
    string line;
    while (getline(cin, line)) {
        if (line.empty() || line[0] == '#') continue;
        istringstream in(line);
        string word;
        in >> word;
        auto command = commands.find(word);
        if (command == commands.end()) {
            cout << "Unknown command: " << word << endl;
            continue;
        }
        command->second(in);
        history.push_back(line);
        cout << "(" << robot.x << ", " << robot.y << ") facing " << name(robot.facing) << ", " << fixed
             << setprecision(1) << robot.battery << "%" << endl;
    }
    for (auto it = history.begin(); it != history.end();) {
        if (it->find("walk") == 0)
            it = history.erase(it);
        else
            ++it;
    }
    cout << history.size() << " turns, distance " << sqrt(pow(robot.x, 2) + pow(robot.y, 2)) << endl;
    return 0;
}
