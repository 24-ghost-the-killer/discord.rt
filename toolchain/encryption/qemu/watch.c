// A plugin for QEMU that folds every instruction and every address in memory into one number. With `log=FILE` it also writes them down.
#include <inttypes.h>
#include <qemu-plugin.h>
#include <stdio.h>
#include <string.h>

QEMU_PLUGIN_EXPORT int qemu_plugin_version = QEMU_PLUGIN_VERSION;

static uint64_t state = 0xcbf29ce484222325u, instructions, accesses;
static FILE *log_file;

static void fold(uint64_t value) {
    for (int at = 0; at < 8; at++) {
        state = (state ^ (value >> (8 * at) & 0xff)) * 0x100000001b3u;
    }
}

static void executed(unsigned int cpu, void *address) {
    (void)cpu;
    instructions++;
    fold((uint64_t)address);
    if (log_file) fprintf(log_file, "%" PRIx64 "\n", (uint64_t)address);
}

static void accessed(unsigned int cpu, qemu_plugin_meminfo_t info, uint64_t address, void *data) {
    (void)cpu, (void)data;
    accesses++;
    fold(address * 2 + qemu_plugin_mem_is_store(info));
    if (log_file) fprintf(log_file, "  %s %" PRIx64 "\n", qemu_plugin_mem_is_store(info) ? "writes" : "reads", address);
}

static void translated(qemu_plugin_id_t id, struct qemu_plugin_tb *block) {
    (void)id;
    for (size_t at = 0; at < qemu_plugin_tb_n_insns(block); at++) {
        struct qemu_plugin_insn *one = qemu_plugin_tb_get_insn(block, at);
        qemu_plugin_register_vcpu_insn_exec_cb(one, executed, QEMU_PLUGIN_CB_NO_REGS, (void *)qemu_plugin_insn_vaddr(one));
        qemu_plugin_register_vcpu_mem_cb(one, accessed, QEMU_PLUGIN_CB_NO_REGS, QEMU_PLUGIN_MEM_RW, NULL);
    }
}

static void finished(qemu_plugin_id_t id, void *data) {
    (void)id, (void)data;
    fprintf(stderr, "%016" PRIx64 " %" PRIu64 " %" PRIu64 "\n", state, instructions, accesses);
    if (log_file) fclose(log_file);
}

QEMU_PLUGIN_EXPORT int qemu_plugin_install(qemu_plugin_id_t id, const qemu_info_t *info, int argc, char **argv) {
    (void)info;
    if (argc > 0 && strncmp(argv[0], "log=", 4) == 0) log_file = fopen(argv[0] + 4, "w");
    qemu_plugin_register_vcpu_tb_trans_cb(id, translated);
    qemu_plugin_register_atexit_cb(id, finished, NULL);
    return 0;
}
