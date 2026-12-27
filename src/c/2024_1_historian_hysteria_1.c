#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static int cmp_i32(const void *lhs, const void *rhs) {
    int32_t a = *(const int32_t *)lhs;
    int32_t b = *(const int32_t *)rhs;
    return (a > b) - (a < b);
}

static void print_array(const char *label, const int32_t *arr, size_t n) {
    printf("%s: { ", label);
    for (size_t i = 0; i < n; i++) {
        if (i > 0) {
            printf(", ");
        }
        printf("%d", (int)arr[i]);
    }
    printf(" }\n");
}

int main(void) {
    FILE *file = fopen("src/data/2024_1_historian_hysteria.txt", "r");
    if (file == NULL) {
        perror("src/data/2024_1_historian_hysteria.txt");
        return 1;
    }

    size_t cap = 1024;
    size_t len = 0;
    int32_t *a1 = malloc(cap * sizeof(*a1));
    int32_t *a2 = malloc(cap * sizeof(*a2));
    if (a1 == NULL || a2 == NULL) {
        fprintf(stderr, "out of memory\n");
        fclose(file);
        free(a1);
        free(a2);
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
            int32_t *new_a1 = realloc(a1, new_cap * sizeof(*new_a1));
            int32_t *new_a2 = realloc(a2, new_cap * sizeof(*new_a2));
            if (new_a1 == NULL || new_a2 == NULL) {
                fprintf(stderr, "out of memory\n");
                free(new_a1 != NULL ? new_a1 : a1);
                free(new_a2 != NULL ? new_a2 : a2);
                fclose(file);
                return 1;
            }
            a1 = new_a1;
            a2 = new_a2;
            cap = new_cap;
        }
        a1[len] = (int32_t)first;
        a2[len] = (int32_t)second;
        len++;
    }
    fclose(file);

    int32_t *sorted_one = malloc(len * sizeof(*sorted_one));
    int32_t *sorted_two = malloc(len * sizeof(*sorted_two));
    int32_t *distance = malloc(len * sizeof(*distance));
    if ((len > 0 && sorted_one == NULL) || (len > 0 && sorted_two == NULL) ||
        (len > 0 && distance == NULL)) {
        fprintf(stderr, "out of memory\n");
        free(a1);
        free(a2);
        free(sorted_one);
        free(sorted_two);
        free(distance);
        return 1;
    }

    for (size_t i = 0; i < len; i++) {
        sorted_one[i] = a1[i];
        sorted_two[i] = a2[i];
    }
    qsort(sorted_one, len, sizeof(*sorted_one), cmp_i32);
    qsort(sorted_two, len, sizeof(*sorted_two), cmp_i32);

    int32_t total_distance = 0;
    for (size_t i = 0; i < len; i++) {
        int32_t diff = sorted_one[i] - sorted_two[i];
        distance[i] = diff >= 0 ? diff : -diff;
        total_distance += distance[i];
    }

    print_array("Sorted Array One", sorted_one, len);
    print_array("Sorted Array Two", sorted_two, len);
    print_array("Distance Array", distance, len);
    printf("Total Distance: %d\n", (int)total_distance);

    free(a1);
    free(a2);
    free(sorted_one);
    free(sorted_two);
    free(distance);
    return 0;
}
