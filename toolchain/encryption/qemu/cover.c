// A plugin for QEMU that tells AFL++ which ways a program takes: each step from one block of instructions to the next counts in AFL++'s map.
// `parts=FILE` has the addresses that count, as `nm` gives them: an entry of the program first, and then a start and an end per line. The
// rest is the same for all inputs, or depends on the ones before, such as where the heap has room.
#include <inttypes.h>
#include <qemu-plugin.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/shm.h>

QEMU_PLUGIN_EXPORT int qemu_plugin_version = QEMU_PLUGIN_VERSION;

static uint8_t *map;
static uint64_t last, entry, first;
static struct { uint64_t start, end; } parts[20000];
static size_t count_of_parts;

static int is_counted(uint64_t address) {
    // The first block of all is the program's entry.
    if (!first) first = address;
    uint64_t place = address - first + entry;
    for (size_t at = 0; at < count_of_parts; at++) {
        if (place >= parts[at].start && place < parts[at].end) return 1;
    }
    return count_of_parts == 0;
}

static void executed(unsigned int cpu, void *place) {
    (void)cpu;
    uint64_t here = (uint64_t)place;
    uint8_t *count = &map[(here ^ last) & 0xffff];
    // A count that comes around skips the 0.
    *count += 1 + (*count == 255);
    last = here >> 1;
}

static void translated(qemu_plugin_id_t id, struct qemu_plugin_tb *block) {
    (void)id;
    uint64_t address = qemu_plugin_tb_vaddr(block);
    if (!is_counted(address)) return;
    uint64_t place = (address * 0x9e3779b97f4a7c15u) >> 48;
    qemu_plugin_register_vcpu_tb_exec_cb(block, executed, QEMU_PLUGIN_CB_NO_REGS, (void *)place);
}

QEMU_PLUGIN_EXPORT int qemu_plugin_install(qemu_plugin_id_t id, const qemu_info_t *info, int argc, char **argv) {
    (void)info;
    if (argc > 0 && strncmp(argv[0], "parts=", 6) == 0) {
        FILE *file = fopen(argv[0] + 6, "r");
        if (!file || fscanf(file, "%" SCNx64, &entry) != 1) return 1;
        while (count_of_parts < 20000 && fscanf(file, "%" SCNx64 " %" SCNx64, &parts[count_of_parts].start, &parts[count_of_parts].end) == 2) count_of_parts++;
        fclose(file);
    }
    const char *shared = getenv("__AFL_SHM_ID");
    map = shared ? shmat(atoi(shared), NULL, 0) : calloc(1, 65536);
    if (map == (void *)-1) return 1;
    qemu_plugin_register_vcpu_tb_trans_cb(id, translated);
    return 0;
}
