#include <stdio.h>

static void find_max_subsequence(const char *bank, size_t total_len,
                                 size_t target_len, char *out) {
    const long long to_remove =
        (long long)total_len - (long long)target_len;
    printf("To remove: %lld\n", to_remove);

    size_t result_len = 0;
    size_t current_index = 0;

    while (result_len < target_len) {
        const size_t needed = target_len - result_len;
        const size_t max_search_index = total_len - needed;

        char best_digit = 0;
        size_t best_index = current_index;

        size_t search_index = current_index;
        while (search_index <= max_search_index) {
            const char digit = bank[search_index];
            if (digit > best_digit) {
                best_digit = digit;
                best_index = search_index;
                if (best_digit == '9') {
                    break;
                }
            }
            search_index++;
        }

        out[result_len] = best_digit;
        result_len++;
        current_index = best_index + 1;
    }
}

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

        char value_str[13];
        find_max_subsequence(line, len, 12, value_str);
        value_str[12] = '\0';

        unsigned long long value = 0;
        for (size_t i = 0; i < 12; i++) {
            value = value * 10u + (unsigned long long)(value_str[i] - '0');
        }
        sum += value;
    }

    fclose(f);
    printf("Sum: %llu\n", sum);
    return 0;
}
