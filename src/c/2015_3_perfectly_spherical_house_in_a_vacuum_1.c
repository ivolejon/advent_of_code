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

    Point current = {0, 0};
    houses[count++] = current;

    int ch;
    while ((ch = fgetc(fp)) != EOF) {
        switch (ch) {
            case '>': current.x += 1; break;
            case '<': current.x -= 1; break;
            case '^': current.y += 1; break;
            case 'v': current.y -= 1; break;
            default: break;
        }
        if (!contains(houses, count, current)) {
            houses[count++] = current;
        }
    }
    fclose(fp);

    printf("Number of unique houses that received at least one present: %zu\n", count);

    free(houses);
    return 0;
}
