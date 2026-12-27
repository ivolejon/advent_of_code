#include <ctype.h>
#include <stdint.h>
#include <stdio.h>

static int color_index(int byte) {
    switch (byte) {
    case 'r':
        return 0;
    case 'o':
        return 1;
    case 'y':
        return 2;
    case 'g':
        return 3;
    case 'b':
        return 4;
    case 'v':
        return 5;
    default:
        return -1;
    }
}

int main(void) {
    FILE *file = fopen("src/data/2026_2_fulminating_farmland.txt", "r");
    if (file == NULL) {
        perror("src/data/2026_2_fulminating_farmland.txt");
        return 1;
    }

    uint8_t pos = 0;
    uint64_t total = 0;
    int byte;
    while ((byte = fgetc(file)) != EOF) {
        if (isspace((unsigned char)byte)) {
            continue;
        }
        int target = color_index(byte);
        if (target < 0) {
            fprintf(stderr, "error: InvalidColor\n");
            fclose(file);
            return 1;
        }
        uint8_t target_pos = (uint8_t)target;
        uint8_t step = target_pos > pos ? (uint8_t)(target_pos - pos)
                                        : (uint8_t)(target_pos + 6 - pos);
        total += step;
        pos = target_pos;
    }
    fclose(file);

    printf("Total distance: %llu\n", (unsigned long long)total);
    return 0;
}
