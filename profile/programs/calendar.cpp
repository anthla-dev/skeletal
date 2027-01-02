#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <stdbool.h>
#define MAX 100
typedef struct {
    int day, month, year;
    char name[32];
} Event;
const char* MONTHS[] = {"January", "February", "March", "April", "May", "June", "July", "August", "September",
    "October", "November", "December"};
const int DAYS[12] = {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31};
bool isLeap(int year) { return (year % 4 == 0 && year % 100 != 0) || year % 400 == 0; }
int daysIn(int month, int year) { return month == 2 && isLeap(year) ? 29 : DAYS[month - 1]; }
long dayNumber(const Event* e) {
    long days = e->day;
    for (int y = 1900; y < e->year; y++) days += isLeap(y) ? 366 : 365;
    for (int m = 1; m < e->month; m++) days += daysIn(m, e->year);
    return days;
}
int compare(const void* a, const void* b) {
    long x = dayNumber((const Event*)a), y = dayNumber((const Event*)b);
    if (x != y) return x < y ? -1 : 1;
    return strcmp(((const Event*)a)->name, ((const Event*)b)->name);
}
int main(void) {
    Event events[MAX];
    int count = 0, hours, minutes;
    char line[128];
    while (count < MAX && fgets(line, sizeof line, stdin) != NULL) {
        Event* e = &events[count];
        if (sscanf(line, "%d.%d.%d %31[^\n]", &e->day, &e->month, &e->year, e->name) == 4) {
            if (e->month < 1 || e->month > 12 || e->day < 1 || e->day > daysIn(e->month, e->year)) {
                fprintf(stderr, "wrong date: %s", line);
                continue;
            }
            count++;
        } else if (sscanf(line, "%d:%d", &hours, &minutes) == 2) {
            printf("%02d:%02d\n", (hours * 60 + minutes + 45) / 60 % 24, (minutes + 45) % 60);
        }
    }
    qsort(events, count, sizeof(Event), compare);
    for (int i = 0; i < count; i++) {
        static const char* week[] = {"Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"};
        char text[64];
        sprintf(
            text, "%s, %s %d", week[dayNumber(&events[i]) % 7], MONTHS[events[i].month - 1], events[i].day);
        printf("%-20s %04d  %s\n", text, events[i].year, events[i].name);
    }
    int* numbers = (int*)malloc(10 * sizeof(int));
    if (!numbers) exit(1);
    for (int i = 0; i < 10; i++) numbers[i] = rand() % 100;
    numbers = (int*)realloc(numbers, 20 * sizeof(int));
    memcpy(numbers + 10, numbers, 10 * sizeof(int));
    int biggest = numbers[0];
    for (int* p = numbers; p < numbers + 20; p++) biggest = *p > biggest ? *p : biggest;
    printf("%d %ld %zu %x %c %s\n", biggest, strtol("77", NULL, 8), strlen(MONTHS[8]), 255u, 'x',
        strstr("haystack", "st"));
    free(numbers);
    return 0;
}
