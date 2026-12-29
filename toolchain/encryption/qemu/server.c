// Stands between AFL++ and a program in QEMU: `server PROGRAM PART FILE`. The program reads one input after the other and answers each with a
// byte, so that it only has to start again after it broke. That is many times as fast.
#include <fcntl.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/wait.h>
#include <unistd.h>

enum { FROM_AFL = 198, TO_AFL = 199, MOST = 1 << 20 };

static pid_t child;
static int to_child, from_child, rounds;
static uint8_t input[MOST + 4];

static void begin(char **argv) {
    int in[2], out[2];
    if (pipe(in) || pipe(out)) exit(2);
    child = fork();
    if (child == 0) {
        dup2(in[0], 0), dup2(out[1], 1);
        int nothing = open("/dev/null", O_WRONLY);
        dup2(nothing, 2);
        close(in[0]), close(in[1]), close(out[0]), close(out[1]), close(FROM_AFL), close(TO_AFL);
        // The parts of this program that count are in a file beside it.
        char plugin[256];
        snprintf(plugin, sizeof plugin, "/cover.so,parts=%s.parts", argv[1]);
        execlp("setarch", "setarch", "-R", "qemu-x86_64", "-seed", "1", "-plugin", plugin, argv[1], argv[2], "-", NULL);
        _exit(2);
    }
    close(in[0]), close(out[1]);
    to_child = in[1], from_child = out[0], rounds = 0;
}

// The status of a program that ended, or 0 if it took the input.
static int give(const char *path) {
    int file = open(path, O_RDONLY);
    ssize_t length = file < 0 ? 0 : read(file, input + 4, MOST);
    if (length < 0) length = 0;
    close(file);
    for (int at = 0; at < 4; at++) input[at] = length >> (8 * at);
    ssize_t done = 0;
    uint8_t answer;
    while (done < length + 4) {
        ssize_t now = write(to_child, input + done, length + 4 - done);
        if (now <= 0) break;
        done += now;
    }
    if (done == length + 4 && read(from_child, &answer, 1) == 1) {
        rounds++;
        return 0;
    }
    int status = 2 << 8;
    waitpid(child, &status, 0);
    close(to_child), close(from_child);
    child = 0;
    return status;
}

int main(int argc, char **argv) {
    if (argc != 4) return 2;
    signal(SIGPIPE, SIG_IGN);
    uint32_t hello = 0x41464c01, options = 0, order;
    if (write(TO_AFL, &hello, 4) != 4) {
        // Without AFL++, it runs a single input.
        begin(argv);
        int status = give(argv[3]);
        return WIFSIGNALED(status) ? 128 + WTERMSIG(status) : WEXITSTATUS(status);
    }
    if (read(FROM_AFL, &order, 4) != 4 || order != ~hello) return 2;
    if (write(TO_AFL, &options, 4) != 4 || write(TO_AFL, &hello, 4) != 4) return 2;
    while (read(FROM_AFL, &order, 4) == 4) {
        if (!child) begin(argv);
        // AFL++ ends this one if it takes too long.
        if (write(TO_AFL, &child, 4) != 4) break;
        int status = give(argv[3]);
        if (write(TO_AFL, &status, 4) != 4) break;
    }
    if (child) kill(child, SIGKILL);
    return 0;
}
