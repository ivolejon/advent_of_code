#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int x;
    int y;
} Point;

static int contains(const Point *points, size_t count, Point p) {
    for (size_t i = 0; i < count; i++) {
        if (points[i].x == p.x && points[i].y == p.y) {
            return 1;
        }
    }
    return 0;
}

static Point move(Point p, int dir) {
    switch (dir) {
        case '>': p.x += 1; break;
        case '<': p.x -= 1; break;
        case '^': p.y += 1; break;
        case 'v': p.y -= 1; break;
        default: break;
    }
    return p;
}

int main(void) {
    FILE *fp = fopen("src/data/2015_3_perfectly_spherical_house_in_a_vacuum_1.txt", "rb");
    if (fp == NULL) {
        return 1;
    }

    size_t capacity = 16384;
    size_t count = 0;
    Point *houses = malloc(capacity * sizeof(*houses));
    if (houses == NULL) {
        fclose(fp);
        return 1;
    }

    Point santa = {0, 0};
    Point robo = {0, 0};
    houses[count++] = santa;

    int santaTurn = 1;
    int ch;
    while ((ch = fgetc(fp)) != EOF) {
        Point next;
        if (santaTurn) {
            next = move(santa, ch);
            santa = next;
        } else {
            next = move(robo, ch);
            robo = next;
        }
        if (!contains(houses, count, next)) {
            houses[count++] = next;
        }
        santaTurn = !santaTurn;
    }
    fclose(fp);

    printf("Antal unika hus som fått minst en present: %zu\n", count);

    free(houses);
    return 0;
}
