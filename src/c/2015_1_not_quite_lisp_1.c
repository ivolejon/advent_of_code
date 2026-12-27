#include <stdio.h>
#include <stdint.h>
#include <stdlib.h>

int main(void) {
    const char *path = "src/data/2015_1_not_quite_lisp.txt";
    FILE *f = fopen(path, "rb");
    if (!f) {
        fprintf(stderr, "Could not open %s\n", path);
        return 1;
    }

    int32_t floor = 0;
    int ch;
    while ((ch = fgetc(f)) != EOF) {
        unsigned char byte = (unsigned char)ch;
        printf("%u\n\n", (unsigned)byte);
        if (byte == '(') {
            floor = floor + 1;
        } else if (byte == ')') {
            floor = floor - 1;
        }
    }
    fclose(f);
    printf("Final floor: %d\n", (int)floor);
    return 0;
}
