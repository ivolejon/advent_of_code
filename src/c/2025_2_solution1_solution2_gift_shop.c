#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static char *read_file(const char *path) {
    FILE *file = fopen(path, "rb");
    if (file == NULL) {
        return NULL;
    }

    if (fseek(file, 0, SEEK_END) != 0) {
        fclose(file);
        return NULL;
    }
    long size = ftell(file);
    if (size < 0) {
        fclose(file);
        return NULL;
    }
    rewind(file);

    char *buffer = (char *)malloc((size_t)size + 1);
    if (buffer == NULL) {
        fclose(file);
        return NULL;
    }

    size_t read_count = fread(buffer, 1, (size_t)size, file);
    if (ferror(file)) {
        free(buffer);
        fclose(file);
        return NULL;
    }
    buffer[read_count] = '\0';
    fclose(file);
    return buffer;
}

static unsigned long long parse_unsigned(const char *start, const char *end) {
    size_t len = (size_t)(end - start);
    char buffer[64];

    if (len == 0 || len >= sizeof(buffer)) {
        return 0;
    }
    memcpy(buffer, start, len);
    buffer[len] = '\0';

    errno = 0;
    char *parse_end = NULL;
    unsigned long long value = strtoull(buffer, &parse_end, 10);
    if (parse_end == buffer || *parse_end != '\0' || errno == ERANGE) {
        return 0;
    }
    return value;
}

/* Mirrors occurrences of s inside (s + s)[1 .. 2*n - 1]. */
static int is_repeating_pattern(const char *s) {
    size_t n = strlen(s);
    if (n == 0 || n == 1) {
        return 0;
    }

    for (size_t offset = 1; offset < n; offset++) {
        int matches = 1;
        for (size_t k = 0; k < n; k++) {
            if (s[(offset + k) % n] != s[k]) {
                matches = 0;
                break;
            }
        }
        if (matches) {
            return 1;
        }
    }
    return 0;
}

int main(void) {
    const char *file_path = "src/data/2025_2_solution1_solution2_gift_shop.txt";
    char *text = read_file(file_path);
    if (text == NULL) {
        perror(file_path);
        return 1;
    }

    unsigned long long sum = 0;
    char *p = text;
    while (*p != '\0') {
        while (*p == ',') {
            p++;
        }
        if (*p == '\0') {
            break;
        }

        char *row = p;
        char *comma = strchr(row, ',');
        char *row_end = comma != NULL ? comma : row + strlen(row);
        char *q = row;

        while (q < row_end && *q == '-') {
            q++;
        }
        char *start_begin = q;
        while (q < row_end && *q != '-') {
            q++;
        }
        char *start_end = q;

        while (q < row_end && *q == '-') {
            q++;
        }
        char *end_begin = q;
        while (q < row_end && *q != '-') {
            q++;
        }
        char *end_end = q;

        if (start_begin < start_end && end_begin < end_end) {
            unsigned long long start = parse_unsigned(start_begin, start_end);
            unsigned long long end = parse_unsigned(end_begin, end_end);

            if (start <= end) {
                for (unsigned long long id = start;; id++) {
                    char number[32];
                    int written = snprintf(number, sizeof(number), "%llu", id);
                    if (written > 0 && is_repeating_pattern(number)) {
                        printf("%llu\n", id);
                        sum += id;
                    }
                    if (id == end) {
                        break;
                    }
                }
            }
        }

        if (comma != NULL) {
            p = comma + 1;
        } else {
            p = row_end;
        }
    }

    printf("Sum: %llu\n", sum);

    free(text);
    return 0;
}
