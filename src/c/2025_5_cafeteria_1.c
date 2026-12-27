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

static int cmp_u64(const void *a, const void *b) {
    uint64_t x = *(const uint64_t *)a;
    uint64_t y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

int main(void) {
    size_t len = 0;
    char *data = read_file("src/data/2025_5_cafeteria.txt", &len);
    if (!data) {
        return 1;
    }

    size_t rcap = 1024, vcap = 1024, nranges = 0, nvalues = 0;
    Range *ranges = malloc(rcap * sizeof(Range));
    uint64_t *values = malloc(vcap * sizeof(uint64_t));
    if (!ranges || !values) {
        free(data);
        free(ranges);
        free(values);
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
                free(values);
                return 1;
            }
            memcpy(line, p, llen);
            line[llen] = '\0';
            char *minus = strchr(line, '-');
            if (minus == NULL) {
                proc_val = 1;
            }
            if (proc_val) {
                if (nvalues == vcap) {
                    vcap *= 2;
                    uint64_t *tmp = realloc(values, vcap * sizeof(uint64_t));
                    if (!tmp) {
                        free(line);
                        free(data);
                        free(ranges);
                        free(values);
                        return 1;
                    }
                    values = tmp;
                }
                values[nvalues++] = strtoull(line, NULL, 10);
            } else {
                *minus = '\0';
                uint64_t a = strtoull(line, NULL, 10);
                uint64_t b = strtoull(minus + 1, NULL, 10);
                if (nranges == rcap) {
                    rcap *= 2;
                    Range *tmp = realloc(ranges, rcap * sizeof(Range));
                    if (!tmp) {
                        free(line);
                        free(data);
                        free(ranges);
                        free(values);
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

    uint64_t *fresh = malloc((nvalues ? nvalues : 1) * sizeof(uint64_t));
    if (!fresh) {
        free(ranges);
        free(values);
        return 1;
    }
    size_t nfresh = 0;
    for (size_t i = 0; i < nvalues; i++) {
        uint64_t v = values[i];
        for (size_t j = 0; j < nranges; j++) {
            if (v >= ranges[j].lo && v <= ranges[j].hi) {
                fresh[nfresh++] = v;
                break;
            }
        }
    }

    qsort(fresh, nfresh, sizeof(uint64_t), cmp_u64);
    size_t count = 0;
    for (size_t i = 0; i < nfresh; i++) {
        if (i == 0 || fresh[i] != fresh[i - 1]) {
            count++;
        }
    }

    printf("Is fresh count: %llu\n", (unsigned long long)count);

    free(fresh);
    free(ranges);
    free(values);
    return 0;
}
