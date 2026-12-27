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

    uint64_t counts[6] = {0, 0, 0, 0, 0, 0};
    uint64_t remaining = 0;
    int byte;
    while ((byte = fgetc(file)) != EOF) {
        if (isspace((unsigned char)byte)) {
            continue;
        }
        int idx = color_index(byte);
        if (idx < 0) {
            fprintf(stderr, "error: InvalidColor\n");
            fclose(file);
            return 1;
        }
        counts[idx]++;
        remaining++;
    }
    fclose(file);

    uint8_t pos = 0;
    uint64_t total = 0;
    while (remaining > 0) {
        for (int step = 6; step >= 1; step--) {
            int target = (pos + step) % 6;
            if (counts[target] > 0) {
                counts[target]--;
                remaining--;
                total += (uint64_t)step;
                pos = (uint8_t)target;
                break;
            }
        }
    }

    printf("Part 2 total distance: %llu\n", (unsigned long long)total);
    return 0;
}
