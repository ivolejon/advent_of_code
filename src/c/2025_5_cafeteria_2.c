#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

typedef struct {
    uint64_t lo;
    uint64_t hi;
} Range;

static char *read_file(const char *path, size_t *out_len) {
    FILE *f = fopen(path, "rb");
    if (!f) {
        perror(path);
        return NULL;
    }
    if (fseek(f, 0, SEEK_END) != 0) {
        fclose(f);
        return NULL;
    }
    long size = ftell(f);
    if (size < 0) {
        fclose(f);
        return NULL;
    }
    rewind(f);
    char *buf = malloc((size_t)size + 1);
    if (!buf) {
        fclose(f);
        return NULL;
    }
    size_t n = fread(buf, 1, (size_t)size, f);
    fclose(f);
    buf[n] = '\0';
    *out_len = n;
    return buf;
}

static int cmp_range(const void *a, const void *b) {
    const Range *x = a;
    const Range *y = b;
    if (x->lo < y->lo) return -1;
    if (x->lo > y->lo) return 1;
    return 0;
}

int main(void) {
    size_t len = 0;
    char *data = read_file("src/data/2025_5_cafeteria.txt", &len);
    if (!data) {
        return 1;
    }

    size_t cap = 1024, nranges = 0;
    Range *ranges = malloc(cap * sizeof(Range));
    if (!ranges) {
        free(data);
        return 1;
    }

    int proc_val = 0;
    char *p = data;
    char *end_data = data + len;
    while (p < end_data) {
        char *q = memchr(p, '\n', (size_t)(end_data - p));
        size_t llen = q ? (size_t)(q - p) : (size_t)(end_data - p);
        if (llen > 0 && p[llen - 1] == '\r') {
            llen--;
        }
        if (llen > 0) {
            char *line = malloc(llen + 1);
            if (!line) {
                free(data);
                free(ranges);
                return 1;
            }
            memcpy(line, p, llen);
            line[llen] = '\0';
            char *minus = strchr(line, '-');
            if (minus == NULL) {
                proc_val = 1;
            }
            if (!proc_val && minus != NULL) {
                *minus = '\0';
                uint64_t a = strtoull(line, NULL, 10);
                uint64_t b = strtoull(minus + 1, NULL, 10);
                if (nranges == cap) {
                    cap *= 2;
                    Range *tmp = realloc(ranges, cap * sizeof(Range));
                    if (!tmp) {
                        free(line);
                        free(data);
                        free(ranges);
                        return 1;
                    }
                    ranges = tmp;
                }
                ranges[nranges].lo = a;
                ranges[nranges].hi = b;
                nranges++;
            }
            free(line);
        }
        p = q ? q + 1 : end_data;
    }
    free(data);

    if (nranges == 0) {
        printf("Is fresh count: 0\n");
        free(ranges);
        return 0;
    }

    qsort(ranges, nranges, sizeof(Range), cmp_range);

    uint64_t total = 0;
    uint64_t cur_lo = ranges[0].lo;
    uint64_t cur_hi = ranges[0].hi;
    for (size_t i = 1; i < nranges; i++) {
        if (ranges[i].lo <= cur_hi) {
            if (ranges[i].hi > cur_hi) {
                cur_hi = ranges[i].hi;
            }
        } else {
            total += cur_hi - cur_lo + 1;
            cur_lo = ranges[i].lo;
            cur_hi = ranges[i].hi;
        }
    }
    total += cur_hi - cur_lo + 1;

    printf("Is fresh count: %llu\n", (unsigned long long)total);
    free(ranges);
    return 0;
}
