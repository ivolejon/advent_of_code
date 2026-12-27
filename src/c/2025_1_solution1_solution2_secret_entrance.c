#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef enum { DIR_LEFT, DIR_RIGHT, DIR_UNKNOWN } Direction;

static unsigned int times_dail_hit_zero = 0;
static int times_passes_zero = 0;

static int floor_mod_100(int value) {
    int r = value % 100;
    if (r < 0) {
        r += 100;
    }
    return r;
}

static Direction get_direction(const char *s) {
    if (s[0] == '\0') {
        return DIR_UNKNOWN;
    }
    if (s[0] == 'L') {
        return DIR_LEFT;
    }
    if (s[0] == 'R') {
        return DIR_RIGHT;
    }
    return DIR_UNKNOWN;
}

static int parse_int(const char *row) {
    return (int)strtol(row + 1, NULL, 10);
}

static void dail_left(int sum, int value, int *new_value, int *passes) {
    int p = value / 100;
    int remainder = value % 100;

    if (sum > 0 && sum - remainder <= 0) {
        p = p + 1;
    }

    *new_value = floor_mod_100(sum - value);
    *passes = p;
}

static void dail_right(int sum, int value, int *new_value, int *passes) {
    int p = value / 100;
    int remainder = value % 100;

    if (sum + remainder >= 100) {
        p = p + 1;
    }

    *new_value = floor_mod_100(sum + value);
    *passes = p;
}

static int update_dail(int sum, const char *row) {
    Direction direction = get_direction(row);
    int rotate_value = parse_int(row);
    int new_value;
    int passes;

    switch (direction) {
        case DIR_LEFT:
            dail_left(sum, rotate_value, &new_value, &passes);
            break;
        case DIR_RIGHT:
            dail_right(sum, rotate_value, &new_value, &passes);
            break;
        case DIR_UNKNOWN:
        default:
            new_value = sum;
            passes = 0;
            break;
    }

    times_passes_zero = times_passes_zero + passes;
    if (new_value == 0) {
        times_dail_hit_zero = times_dail_hit_zero + 1;
    }

    return new_value;
}

int main(void) {
    const char *file_path = "src/data/2025_1_solution1_solution2_secret_entrance.txt";
    FILE *file = fopen(file_path, "r");
    if (file == NULL) {
        perror(file_path);
        return 1;
    }

    int dail_sum = 50;
    char line[4096];
    while (fgets(line, sizeof(line), file) != NULL) {
        size_t len = strlen(line);
        if (len > 0 && line[len - 1] == '\n') {
            line[--len] = '\0';
        }
        if (len == 0) {
            continue;
        }
        dail_sum = update_dail(dail_sum, line);
    }

    fclose(file);

    printf("Slutposition på visaren: %u\n", times_dail_hit_zero);
    printf("Antal varv runt visaren: %d\n", times_passes_zero);

    return 0;
}
