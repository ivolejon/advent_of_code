#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int32_t count_frequency(const int32_t *haystack, size_t n, int32_t needle) {
    int32_t count = 0;
    for (size_t i = 0; i < n; i++) {
        if (haystack[i] == needle) {
            count++;
        }
    }
    return count;
}

int main(void) {
    FILE *file = fopen("src/data/2024_1_historian_hysteria.txt", "r");
    if (file == NULL) {
        perror("src/data/2024_1_historian_hysteria.txt");
        return 1;
    }

    size_t cap = 1024;
    size_t len = 0;
    int32_t *needles = malloc(cap * sizeof(*needles));
    int32_t *haystack = malloc(cap * sizeof(*haystack));
    if (needles == NULL || haystack == NULL) {
        fprintf(stderr, "out of memory\n");
        fclose(file);
        free(needles);
        free(haystack);
        return 1;
    }

    char line[256];
    while (fgets(line, sizeof(line), file) != NULL) {
        long first = 0;
        long second = 0;
        if (sscanf(line, "%ld %ld", &first, &second) != 2) {
            continue;
        }
        if (len == cap) {
            size_t new_cap = cap * 2;
            int32_t *new_needles = realloc(needles, new_cap * sizeof(*new_needles));
            int32_t *new_haystack = realloc(haystack, new_cap * sizeof(*new_haystack));
            if (new_needles == NULL || new_haystack == NULL) {
                fprintf(stderr, "out of memory\n");
                free(new_needles != NULL ? new_needles : needles);
                free(new_haystack != NULL ? new_haystack : haystack);
                fclose(file);
                return 1;
            }
            needles = new_needles;
            haystack = new_haystack;
            cap = new_cap;
        }
        needles[len] = (int32_t)first;
        haystack[len] = (int32_t)second;
        len++;
    }
    fclose(file);

    int32_t sum_of_all_calculations = 0;
    for (size_t i = 0; i < len; i++) {
        int32_t frequency = count_frequency(haystack, len, needles[i]);
        sum_of_all_calculations += needles[i] * frequency;
    }

    printf("Sum of all calculations: %d\n", (int)sum_of_all_calculations);

    free(needles);
    free(haystack);
    return 0;
}
