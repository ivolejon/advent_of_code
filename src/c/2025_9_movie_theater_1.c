#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int64_t x;
    int64_t y;
} Coordinate;

static char *read_file(const char *path, size_t *out_len) {
    FILE *fp = fopen(path, "rb");
    if (fp == NULL) {
        return NULL;
    }

    size_t cap = 4096;
    size_t len = 0;
    char *buf = malloc(cap);
    if (buf == NULL) {
        fclose(fp);
        return NULL;
    }

    for (;;) {
        if (len + 1 >= cap) {
            size_t new_cap = cap * 2;
            char *tmp = realloc(buf, new_cap);
            if (tmp == NULL) {
                free(buf);
                fclose(fp);
                return NULL;
            }
            buf = tmp;
            cap = new_cap;
        }
        size_t n = fread(buf + len, 1, cap - len - 1, fp);
        len += n;
        if (n == 0) {
            if (ferror(fp)) {
                free(buf);
                fclose(fp);
                return NULL;
            }
            break;
        }
    }

    fclose(fp);
    buf[len] = '\0';
    if (out_len != NULL) {
        *out_len = len;
    }
    return buf;
}

static int parse_i64(const char *s, size_t len, int64_t *out) {
    if (len == 0) {
        return 0;
    }

    size_t i = 0;
    int negative = 0;
    if (s[i] == '+' || s[i] == '-') {
        negative = (s[i] == '-');
        i++;
    }
    if (i == len) {
        return 0;
    }

    uint64_t value = 0;
    const uint64_t limit = negative
        ? (uint64_t)INT64_MAX + (uint64_t)1
        : (uint64_t)INT64_MAX;

    for (; i < len; i++) {
        unsigned char ch = (unsigned char)s[i];
        if (ch < '0' || ch > '9') {
            return 0;
        }
        uint64_t digit = (uint64_t)(ch - '0');
        if (value > (limit - digit) / (uint64_t)10) {
            return 0;
        }
        value = value * (uint64_t)10 + digit;
    }

    if (negative) {
        if (value == (uint64_t)INT64_MAX + (uint64_t)1) {
            *out = INT64_MIN;
        } else {
            *out = -(int64_t)value;
        }
    } else {
        *out = (int64_t)value;
    }
    return 1;
}

static int parse_row(const char *row, size_t len, Coordinate *out) {
    size_t i = 0;
    size_t found = 0;
    int64_t values[2] = {0, 0};

    while (i < len && found < 2) {
        while (i < len && row[i] == ',') {
            i++;
        }
        if (i >= len) {
            break;
        }
        size_t start = i;
        while (i < len && row[i] != ',') {
            i++;
        }
        if (!parse_i64(row + start, i - start, &values[found])) {
            return 0;
        }
        found++;
        if (i < len && row[i] == ',') {
            i++;
        }
    }

    if (found < 2) {
        return 0;
    }
    out->x = values[0];
    out->y = values[1];
    return 1;
}

static uint64_t abs_diff_i64(int64_t a, int64_t b) {
    if (a >= b) {
        return (uint64_t)a - (uint64_t)b;
    }
    return (uint64_t)b - (uint64_t)a;
}

static size_t zig_arraylist_capacity(size_t n) {
    size_t capacity = 0;
    size_t len = 0;
    while (len < n) {
        if (len == capacity) {
            size_t minimum = len + 1;
            capacity = minimum + minimum / 2 + 8;
        }
        len++;
    }
    return capacity;
}

int main(void) {
    size_t data_len = 0;
    char *data = read_file("src/data/2025_9_movie_theater.txt", &data_len);
    if (data == NULL) {
        fprintf(stderr, "Failed to read input\n");
        return 1;
    }

    Coordinate *coords = NULL;
    size_t count = 0;
    size_t cap = 0;

    size_t pos = 0;
    while (pos < data_len) {
        size_t start = pos;
        while (pos < data_len && data[pos] != '\n') {
            pos++;
        }
        size_t row_len = pos - start;
        if (pos < data_len && data[pos] == '\n') {
            pos++;
        }
        if (row_len == 0) {
            continue;
        }

        Coordinate c;
        if (!parse_row(data + start, row_len, &c)) {
            fprintf(stderr, "InvalidFormat\n");
            free(coords);
            free(data);
            return 1;
        }

        if (count == cap) {
            size_t new_cap = (cap == 0) ? 16 : cap * 2;
            Coordinate *tmp = realloc(coords, new_cap * sizeof(*coords));
            if (tmp == NULL) {
                fprintf(stderr, "Out of memory\n");
                free(coords);
                free(data);
                return 1;
            }
            coords = tmp;
            cap = new_cap;
        }
        coords[count++] = c;
    }

    uint64_t max_area = 0;
    for (size_t i = 0; i < count; i++) {
        const Coordinate c1 = coords[i];
        for (size_t j = 0; j < count; j++) {
            const Coordinate c2 = coords[j];
            uint64_t l = abs_diff_i64(c1.x, c2.x) + 1;
            uint64_t w = abs_diff_i64(c1.y, c2.y) + 1;
            uint64_t area = l * w;
            if (area > max_area) {
                printf("New max area found: %" PRIu64 " with coords (%" PRId64 ",%" PRId64 ") and (%" PRId64 ",%" PRId64 ")\n",
                       area, c1.x, c1.y, c2.x, c2.y);
                max_area = area;
            }
        }
    }

    printf("Cords: .{ .items = ");
    if (count == 0) {
        printf("{}");
    } else {
        printf("{ ");
        for (size_t i = 0; i < count; i++) {
            if (i > 0) {
                printf(", ");
            }
            printf(".{ .x = %" PRId64 ", .y = %" PRId64 " }", coords[i].x, coords[i].y);
        }
        printf(" }");
    }
    printf(", .capacity = %zu, .pointer_stability = .{ .state = .unlocked } }\n",
           zig_arraylist_capacity(count));
    printf("Hej, max area is %" PRIu64 "\n", max_area);

    free(coords);
    free(data);
    return 0;
}
