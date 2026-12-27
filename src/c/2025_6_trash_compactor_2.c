#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

typedef struct {
    char *s;
    size_t len;
} Line;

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

static int is_trim_char(char c) {
    return c == ' ' || c == 'u' || c == '*' || c == '+';
}

static int parse_i64(const char *s, size_t len, long long *out) {
    size_t a = 0, b = len;
    while (a < b && is_trim_char(s[a])) a++;
    while (b > a && is_trim_char(s[b - 1])) b--;
    if (a == b) {
        return 0;
    }
    size_t i = a;
    int neg = 0;
    if (s[i] == '+' || s[i] == '-') {
        neg = (s[i] == '-');
        i++;
    }
    if (i == b) {
        return 0;
    }
    unsigned long long v = 0;
    for (; i < b; i++) {
        if (!isdigit((unsigned char)s[i])) {
            return 0;
        }
        v = v * 10 + (unsigned long long)(s[i] - '0');
    }
    *out = neg ? -(long long)v : (long long)v;
    return 1;
}

int main(void) {
    size_t len = 0;
    char *data = read_file("src/data/2025_6_trash_compactor.txt", &len);
    if (!data) {
        return 1;
    }

    Line *lines = NULL;
    size_t nlines = 0, lcap = 0;

    char *p = data;
    char *end_data = data + len;
    while (p < end_data) {
        char *q = memchr(p, '\n', (size_t)(end_data - p));
        size_t llen = q ? (size_t)(q - p) : (size_t)(end_data - p);
        if (llen > 0 && p[llen - 1] == '\r') {
            llen--;
        }
        if (llen > 0) {
            if (nlines == lcap) {
                size_t ncap = lcap ? lcap * 2 : 8;
                Line *tmp = realloc(lines, ncap * sizeof(Line));
                if (!tmp) {
                    free(data);
                    for (size_t i = 0; i < nlines; i++) free(lines[i].s);
                    free(lines);
                    return 1;
                }
                lines = tmp;
                lcap = ncap;
            }
            char *s = malloc(llen + 1);
            if (!s) {
                free(data);
                for (size_t i = 0; i < nlines; i++) free(lines[i].s);
                free(lines);
                return 1;
            }
            memcpy(s, p, llen);
            s[llen] = '\0';
            lines[nlines].s = s;
            lines[nlines].len = llen;
            nlines++;
        }
        p = q ? q + 1 : end_data;
    }
    free(data);

    if (nlines == 0) {
        printf("Final sum: 0\n");
        free(lines);
        return 0;
    }

    size_t line_length = lines[0].len;
    char *column = malloc(nlines + 1);
    long long *cur = malloc(nlines * sizeof(long long));
    if (!column || !cur) {
        free(column);
        free(cur);
        for (size_t i = 0; i < nlines; i++) free(lines[i].s);
        free(lines);
        return 1;
    }
    size_t ncur = 0;
    long long final_sum = 0;

    for (size_t k = line_length; k > 0; k--) {
        size_t i = k - 1;
        char operation = 'u';
        for (size_t j = 0; j < nlines; j++) {
            char value = (i < lines[j].len) ? lines[j].s[i] : ' ';
            column[j] = value;
            if (value == '*' || value == '+') {
                operation = value;
            }
        }
        column[nlines] = '\0';

        long long num = 0;
        if (parse_i64(column, nlines, &num)) {
            cur[ncur++] = num;
        }

        if (operation == '*' || operation == '+') {
            long long sum = (operation == '*') ? 1 : 0;
            for (size_t j = 0; j < ncur; j++) {
                if (operation == '*') {
                    sum *= cur[j];
                } else {
                    sum += cur[j];
                }
            }
            final_sum += sum;
            ncur = 0;
        }
    }

    printf("Final sum: %lld\n", final_sum);

    free(column);
    free(cur);
    for (size_t i = 0; i < nlines; i++) free(lines[i].s);
    free(lines);
    return 0;
}
