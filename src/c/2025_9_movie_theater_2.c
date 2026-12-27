#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int64_t x;
    int64_t y;
} Vec2;

typedef struct {
    size_t a;
    size_t b;
    uint64_t c;
} Candidate;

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

static int parse_i32(const char *s, size_t len, int64_t *out) {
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
    for (; i < len; i++) {
        unsigned char ch = (unsigned char)s[i];
        if (ch < '0' || ch > '9') {
            return 0;
        }
        value = value * (uint64_t)10 + (uint64_t)(ch - '0');
        if (value > (uint64_t)2147483648u) {
            return 0;
        }
    }

    int64_t result;
    if (negative) {
        if (value > (uint64_t)2147483648u) {
            return 0;
        }
        result = -(int64_t)value;
    } else {
        if (value > (uint64_t)2147483647u) {
            return 0;
        }
        result = (int64_t)value;
    }
    if (result < INT32_MIN || result > INT32_MAX) {
        return 0;
    }
    *out = result;
    return 1;
}

static int parse_row(const char *row, size_t len, Vec2 *out) {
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
        if (!parse_i32(row + start, i - start, &values[found])) {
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

static int load_tiles(const char *path, Vec2 **out_tiles, size_t *out_count) {
    size_t data_len = 0;
    char *data = read_file(path, &data_len);
    if (data == NULL) {
        return 0;
    }

    while (data_len > 0 && data[data_len - 1] == '\n') {
        data_len--;
    }

    Vec2 *tiles = NULL;
    size_t count = 0;
    size_t cap = 0;
    size_t pos = 0;

    for (;;) {
        size_t start = pos;
        while (pos < data_len && data[pos] != '\n') {
            pos++;
        }
        size_t row_len = pos - start;

        Vec2 tile;
        if (!parse_row(data + start, row_len, &tile)) {
            free(tiles);
            free(data);
            return 0;
        }

        if (count == cap) {
            size_t new_cap = (cap == 0) ? 16 : cap * 2;
            Vec2 *tmp = realloc(tiles, new_cap * sizeof(*tiles));
            if (tmp == NULL) {
                free(tiles);
                free(data);
                return 0;
            }
            tiles = tmp;
            cap = new_cap;
        }
        tiles[count++] = tile;

        if (pos >= data_len) {
            break;
        }
        pos++;
    }

    free(data);
    *out_tiles = tiles;
    *out_count = count;
    return 1;
}

static uint64_t abs_diff_i64(int64_t a, int64_t b) {
    if (a >= b) {
        return (uint64_t)a - (uint64_t)b;
    }
    return (uint64_t)b - (uint64_t)a;
}

static int compare_candidates(const void *pa, const void *pb) {
    const Candidate *a = (const Candidate *)pa;
    const Candidate *b = (const Candidate *)pb;
    if (a->c > b->c) {
        return -1;
    }
    if (a->c < b->c) {
        return 1;
    }
    return 0;
}

static uint64_t max_area(const Vec2 *tiles, size_t n) {
    if (n < 2) {
        return 0;
    }

    size_t pair_count = n * (n - 1) / 2;
    Candidate *bounds = malloc(pair_count * sizeof(*bounds));
    if (bounds == NULL) {
        fprintf(stderr, "Out of memory\n");
        exit(1);
    }

    size_t idx = 0;
    for (size_t i = 0; i < n; i++) {
        for (size_t j = i + 1; j < n; j++) {
            uint64_t span_x = abs_diff_i64(tiles[i].x, tiles[j].x);
            uint64_t span_y = abs_diff_i64(tiles[i].y, tiles[j].y);
            bounds[idx].a = i;
            bounds[idx].b = j;
            bounds[idx].c = (span_x + 1) * (span_y + 1);
            idx++;
        }
    }

    qsort(bounds, pair_count, sizeof(*bounds), compare_candidates);

    uint64_t result = 0;
    for (size_t k = 0; k < pair_count; k++) {
        const Vec2 s = tiles[bounds[k].a];
        const Vec2 o = tiles[bounds[k].b];
        const int64_t min_x = (s.x < o.x ? s.x : o.x) + 1;
        const int64_t max_x = (s.x > o.x ? s.x : o.x) - 1;
        const int64_t min_y = (s.y < o.y ? s.y : o.y) + 1;
        const int64_t max_y = (s.y > o.y ? s.y : o.y) - 1;

        int valid = 1;
        for (size_t i = 0; i < n; i++) {
            const Vec2 p1 = tiles[i];
            const Vec2 p2 = tiles[(i + 1) % n];
            const int64_t high_x = (p1.x > p2.x) ? p1.x : p2.x;
            const int64_t low_x = (p1.x < p2.x) ? p1.x : p2.x;
            const int64_t high_y = (p1.y > p2.y) ? p1.y : p2.y;
            const int64_t low_y = (p1.y < p2.y) ? p1.y : p2.y;
            int outside = (high_x < min_x) || (high_y < min_y) ||
                          (low_x > max_x) || (low_y > max_y);
            if (!outside) {
                valid = 0;
                break;
            }
        }

        if (valid) {
            result = bounds[k].c;
            break;
        }
    }

    free(bounds);
    return result;
}

int main(void) {
    Vec2 *tiles = NULL;
    size_t count = 0;
    if (!load_tiles("src/data/2025_9_movie_theater.txt", &tiles, &count)) {
        fprintf(stderr, "Failed to read input\n");
        return 1;
    }

    uint64_t result = max_area(tiles, count);
    printf("Hej, max area is %" PRIu64 "\n", result);

    free(tiles);
    return 0;
}
