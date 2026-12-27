#include <stdio.h>
#include <stdint.h>
#include <string.h>

typedef struct {
    uint32_t a, b, c, d;
} md5_ctx;

static const uint32_t md5_k[64] = {
    0xd76aa478u, 0xe8c7b756u, 0x242070dbu, 0xc1bdceeeu,
    0xf57c0fafu, 0x4787c62au, 0xa8304613u, 0xfd469501u,
    0x698098d8u, 0x8b44f7afu, 0xffff5bb1u, 0x895cd7beu,
    0x6b901122u, 0xfd987193u, 0xa679438eu, 0x49b40821u,
    0xf61e2562u, 0xc040b340u, 0x265e5a51u, 0xe9b6c7aau,
    0xd62f105du, 0x02441453u, 0xd8a1e681u, 0xe7d3fbc8u,
    0x21e1cde6u, 0xc33707d6u, 0xf4d50d87u, 0x455a14edu,
    0xa9e3e905u, 0xfcefa3f8u, 0x676f02d9u, 0x8d2a4c8au,
    0xfffa3942u, 0x8771f681u, 0x6d9d6122u, 0xfde5380cu,
    0xa4beea44u, 0x4bdecfa9u, 0xf6bb4b60u, 0xbebfbc70u,
    0x289b7ec6u, 0xeaa127fau, 0xd4ef3085u, 0x04881d05u,
    0xd9d4d039u, 0xe6db99e5u, 0x1fa27cf8u, 0xc4ac5665u,
    0xf4292244u, 0x432aff97u, 0xab9423a7u, 0xfc93a039u,
    0x655b59c3u, 0x8f0ccc92u, 0xffeff47du, 0x85845dd1u,
    0x6fa87e4fu, 0xfe2ce6e0u, 0xa3014314u, 0x4e0811a1u,
    0xf7537e82u, 0xbd3af235u, 0x2ad7d2bbu, 0xeb86d391u
};

static const unsigned int md5_s[64] = {
    7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
    5,  9, 14, 20, 5,  9, 14, 20, 5,  9, 14, 20, 5,  9, 14, 20,
    4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
    6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21
};

static uint32_t rotl32(uint32_t x, unsigned int n) {
    return (x << n) | (x >> (32 - n));
}

static void md5_transform(uint32_t state[4], const uint8_t block[64]) {
    uint32_t m[16];
    for (int i = 0; i < 16; i++) {
        m[i] = (uint32_t)block[i * 4]
             | ((uint32_t)block[i * 4 + 1] << 8)
             | ((uint32_t)block[i * 4 + 2] << 16)
             | ((uint32_t)block[i * 4 + 3] << 24);
    }

    uint32_t a = state[0];
    uint32_t b = state[1];
    uint32_t c = state[2];
    uint32_t d = state[3];

    for (unsigned int i = 0; i < 64; i++) {
        uint32_t f;
        unsigned int g;
        if (i < 16) {
            f = (b & c) | (~b & d);
            g = i;
        } else if (i < 32) {
            f = (d & b) | (~d & c);
            g = (5 * i + 1) % 16;
        } else if (i < 48) {
            f = b ^ c ^ d;
            g = (3 * i + 5) % 16;
        } else {
            f = c ^ (b | ~d);
            g = (7 * i) % 16;
        }
        uint32_t tmp = d;
        d = c;
        c = b;
        b = b + rotl32(a + f + md5_k[i] + m[g], md5_s[i]);
        a = tmp;
    }

    state[0] += a;
    state[1] += b;
    state[2] += c;
    state[3] += d;
}

static void md5_hash(const uint8_t *data, size_t len, uint8_t out[16]) {
    uint32_t state[4] = {
        0x67452301u, 0xefcdab89u, 0x98badcfeu, 0x10325476u
    };

    uint8_t block[64];
    size_t off = 0;
    while (len - off >= 64) {
        md5_transform(state, data + off);
        off += 64;
    }

    size_t rem = len - off;
    memcpy(block, data + off, rem);
    block[rem] = 0x80;
    rem++;
    if (rem > 56) {
        memset(block + rem, 0, 64 - rem);
        md5_transform(state, block);
        rem = 0;
    }
    memset(block + rem, 0, 56 - rem);
    uint64_t bitlen = (uint64_t)len * 8;
    for (int i = 0; i < 8; i++) {
        block[56 + i] = (uint8_t)((bitlen >> (8 * i)) & 0xff);
    }
    md5_transform(state, block);

    for (int i = 0; i < 4; i++) {
        out[i * 4] = (uint8_t)(state[i] & 0xff);
        out[i * 4 + 1] = (uint8_t)((state[i] >> 8) & 0xff);
        out[i * 4 + 2] = (uint8_t)((state[i] >> 16) & 0xff);
        out[i * 4 + 3] = (uint8_t)((state[i] >> 24) & 0xff);
    }
}

int main(void) {
    const char *input = "ckczppom";
    uint8_t digest[16];
    uint32_t counter = 0;
    char str[64];

    while (1) {
        printf("Trying number: %u\n", (unsigned)counter);
        int n = snprintf(str, sizeof(str), "%s%u", input, (unsigned)counter);
        if (n < 0 || (size_t)n >= sizeof(str)) {
            return 1;
        }
        md5_hash((const uint8_t *)str, (size_t)n, digest);
        if (digest[0] == 0 && digest[1] == 0 && (digest[2] & 0xF0) == 0) {
            printf("Found number: %u\n", (unsigned)counter);
            break;
        }
        counter += 1;
    }
    return 0;
}
