#include <stdio.h>
#include <string.h>

#define BOUNDS 135

static int is_valid_position(int x, int y) {
    return !(x < 0 || y < 0 || x > BOUNDS - 1 || y > BOUNDS - 1);
}

int main(void) {
    FILE *f = fopen("src/data/2025_4_printing_department.txt", "r");
    if (!f) {
        return 1;
    }

    static char matrix[BOUNDS][BOUNDS];
    static char matrix_updated[BOUNDS][BOUNDS];
    char line[256];
    size_t j = 0;

    while (fgets(line, sizeof line, f) != NULL) {
        size_t len = 0;
        while (line[len] != '\0' && line[len] != '\n' && line[len] != '\r') {
            len++;
        }
        if (len == 0) {
            continue;
        }
        for (size_t index = 0; index < len && index < BOUNDS; index++) {
            matrix[j][index] = line[index];
        }
        j++;
        if (j >= BOUNDS) {
            break;
        }
    }
    fclose(f);

    static const int positions[8][2] = {
        {-1, -1}, /* Up-Left */
        {0, -1},  /* Up */
        {1, -1},  /* Up-Right */
        {1, 0},   /* Right */
        {1, 1},   /* Down-Right */
        {0, 1},   /* Down */
        {-1, 1},  /* Down-Left */
        {-1, 0},  /* Left */
    };

    unsigned int counter = 10000;
    unsigned int total_rolls = 0;

    while (counter > 0) {
        counter = 0;
        for (int r = 0; r < BOUNDS; r++) {
            for (int i = 0; i < BOUNDS; i++) {
                const char c = matrix[r][i];
                matrix_updated[r][i] = c;
                if (c == '.') {
                    continue;
                }

                unsigned int number_of_rolls_around = 0;
                for (int k = 0; k < 8; k++) {
                    const int look_x = r + positions[k][0];
                    const int look_y = i + positions[k][1];
                    if (!is_valid_position(look_x, look_y)) {
                        continue;
                    }
                    if (matrix[look_x][look_y] == '@') {
                        number_of_rolls_around++;
                    }
                }

                if (number_of_rolls_around < 4) {
                    matrix_updated[r][i] = '.';
                    counter++;
                }
            }
        }
        memcpy(matrix, matrix_updated, sizeof matrix);
        total_rolls += counter;
        printf("\nTotal: %u", counter);
    }

    printf("Final total rolls: %u\n", total_rolls);
    return 0;
}
