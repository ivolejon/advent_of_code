#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    long long value;
    char op; /* 'n' = none/number, '+' = add, '*' = multiply */
} Item;

typedef struct {
    Item *items;
    size_t count;
    size_t cap;
} Row;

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

static Item parse_item(const char *s) {
    Item item;
    item.value = 0;
    item.op = 'n';
    char *end = NULL;
    if (s[0] != '\0') {
        long long v = strtoll(s, &end, 10);
        if (end != s && *end == '\0') {
            item.value = v;
            return item;
        }
        if (strcmp(s, "+") == 0) {
            item.op = '+';
        } else if (strcmp(s, "*") == 0) {
            item.op = '*';
        }
    }
    return item;
}

static int row_push(Row *row, Item item) {
    if (row->count == row->cap) {
        size_t ncap = row->cap ? row->cap * 2 : 64;
        Item *tmp = realloc(row->items, ncap * sizeof(Item));
        if (!tmp) {
            return 0;
        }
        row->items = tmp;
        row->cap = ncap;
    }
    row->items[row->count++] = item;
    return 1;
}

int main(void) {
    size_t len = 0;
    char *data = read_file("src/data/2025_6_trash_compactor.txt", &len);
    if (!data) {
        return 1;
    }

    Row *rows = NULL;
    size_t nrows = 0, rcap = 0;

    char *p = data;
    char *end_data = data + len;
    while (p < end_data) {
        char *q = memchr(p, '\n', (size_t)(end_data - p));
        size_t llen = q ? (size_t)(q - p) : (size_t)(end_data - p);
        if (llen > 0 && p[llen - 1] == '\r') {
            llen--;
        }
        if (llen > 0) {
            if (nrows == rcap) {
                size_t ncap = rcap ? rcap * 2 : 8;
                Row *tmp = realloc(rows, ncap * sizeof(Row));
                if (!tmp) {
                    free(data);
                    for (size_t i = 0; i < nrows; i++) free(rows[i].items);
                    free(rows);
                    return 1;
                }
                rows = tmp;
                rcap = ncap;
            }
            Row *row = &rows[nrows];
            row->items = NULL;
            row->count = 0;
            row->cap = 0;

            size_t i = 0;
            while (i < llen) {
                while (i < llen && p[i] == ' ') i++;
                size_t start = i;
                while (i < llen && p[i] != ' ') i++;
                if (i > start) {
                    size_t tlen = i - start;
                    char *tok = malloc(tlen + 1);
                    if (!tok) {
                        free(data);
                        for (size_t j = 0; j < nrows; j++) free(rows[j].items);
                        free(rows);
                        return 1;
                    }
                    memcpy(tok, p + start, tlen);
                    tok[tlen] = '\0';
                    Item item = parse_item(tok);
                    free(tok);
                    if (!row_push(row, item)) {
                        free(data);
                        for (size_t j = 0; j < nrows; j++) free(rows[j].items);
                        free(rows);
                        return 1;
                    }
                }
            }
            nrows++;
        }
        p = q ? q + 1 : end_data;
    }
    free(data);

    if (nrows == 0) {
        printf("Final sum: 0\n");
        free(rows);
        return 0;
    }

    size_t ncols = rows[0].count;
    long long final_sum = 0;
    for (size_t i = 0; i < ncols; i++) {
        char op = rows[nrows - 1].items[i].op;
        long long sum = (op == '*') ? 1 : 0;
        for (size_t j = 0; j + 1 < nrows; j++) {
            Item item = rows[j].items[i];
            printf("%lld\n", item.value);
            if (op == '*') {
                sum *= item.value;
            } else {
                sum += item.value;
            }
        }
        final_sum += sum;
        printf("Result: %lld\n", sum);
    }
    printf("Final sum: %lld\n", final_sum);

    for (size_t j = 0; j < nrows; j++) free(rows[j].items);
    free(rows);
    return 0;
}
