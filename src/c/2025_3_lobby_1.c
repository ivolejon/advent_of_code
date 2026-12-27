#include <stdio.h>

int main(void) {
    FILE *f = fopen("src/data/2025_3_lobby.txt", "r");
    if (!f) {
        return 1;
    }

    unsigned long long sum = 0;
    char line[256];

    while (fgets(line, sizeof line, f) != NULL) {
        size_t len = 0;
        while (line[len] != '\0' && line[len] != '\n' && line[len] != '\r') {
            len++;
        }
        if (len == 0) {
            continue;
        }

        unsigned int v1 = 0;
        unsigned int v2 = 0;
        size_t vp = 0;

        for (size_t index = 0; index < len; index++) {
            if (index == len - 1) {
                break;
            }
            const unsigned int value = (unsigned int)(line[index] - '0');
            if (value == 9) {
                v1 = value;
                vp = index;
                break;
            }
            if (value > v1) {
                v1 = value;
                vp = index;
            }
        }

        for (size_t index = 0; index < len; index++) {
            if (index <= vp) {
                continue;
            }
            const unsigned int value = (unsigned int)(line[index] - '0');
            if (value == 9) {
                v2 = value;
                vp = index;
                break;
            }
            if (value > v2) {
                v2 = value;
                vp = index;
            }
        }

        sum += (unsigned long long)(v1 * 10u + v2);
    }

    fclose(f);
    printf("Sum: %llu\n", sum);
    return 0;
}
