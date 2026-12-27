#include <stdio.h>
#include <stdint.h>
#include <stddef.h>

int main(void) {
    const char *path = "src/data/2015_1_not_quite_lisp.txt";
    FILE *f = fopen(path, "rb");
    if (!f) {
        fprintf(stderr, "Could not open %s\n", path);
        return 1;
    }

    int32_t floor = 0;
    size_t index = 0;
    int ch;
    while ((ch = fgetc(f)) != EOF) {
        unsigned char byte = (unsigned char)ch;
        if (byte == '(') {
            floor = floor + 1;
        } else if (byte == ')') {
            floor = floor - 1;
            if (floor == -1) {
                size_t basement = index + 1;
                printf("Causes him to enter the basement: %zu", basement);
                break;
            }
        }
        index++;
    }
    fclose(f);
    return 0;
}
