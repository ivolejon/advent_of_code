#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>

#define DATA_PATH "src/data/2015_2_i_was_told_there_would_be_no_math.txt"

static int parse_dims(const char *s, uint32_t out[3]) {
    const char *p = s;
    for (int i = 0; i < 3; i++) {
        if (*p < '0' || *p > '9') {
            return 0;
        }
        uint32_t value = 0;
        while (*p >= '0' && *p <= '9') {
            value = value * 10u + (uint32_t)(*p - '0');
            p++;
        }
        out[i] = value;
        if (i < 2) {
            if (*p != 'x') {
                return 0;
            }
            p++;
        }
    }
    return *p == '\0';
}

static uint32_t ribbon_length(const uint32_t dims[3]) {
    uint32_t sorted[3] = { dims[0], dims[1], dims[2] };
    if (sorted[0] > sorted[1]) {
        uint32_t tmp = sorted[0];
        sorted[0] = sorted[1];
        sorted[1] = tmp;
    }
    if (sorted[1] > sorted[2]) {
        uint32_t tmp = sorted[1];
        sorted[1] = sorted[2];
        sorted[2] = tmp;
    }
    if (sorted[0] > sorted[1]) {
        uint32_t tmp = sorted[0];
        sorted[0] = sorted[1];
        sorted[1] = tmp;
    }
    uint32_t ribbon = (sorted[0] + sorted[0]) + (sorted[1] + sorted[1]);
    uint32_t bow = sorted[0] * sorted[1] * sorted[2];
    return ribbon + bow;
}

int main(void) {
    FILE *f = fopen(DATA_PATH, "r");
    if (f == NULL) {
        fprintf(stderr, "Could not open %s\n", DATA_PATH);
        return 1;
    }

    uint32_t total = 0;
    char line[256];
    while (fgets(line, sizeof line, f) != NULL) {
        size_t len = 0;
        while (line[len] != '\0' && line[len] != '\n' && line[len] != '\r') {
            len++;
        }
        line[len] = '\0';
        if (len == 0) {
            continue;
        }

        uint32_t dims[3];
        if (!parse_dims(line, dims)) {
            fprintf(stderr, "Invalid format: %s\n", line);
            fclose(f);
            return 1;
        }
        uint32_t length = ribbon_length(dims);
        printf("%s: %" PRIu32 "\n", line, length);
        total += length;
    }

    fclose(f);
    printf("Total length of ribbon: %" PRIu32 "\n", total);
    return 0;
}
