"""Runs each part of the cryptography with many secrets, and compares all instructions and addresses in memory."""
import collections, concurrent.futures, os, random, subprocess, sys

PROGRAM, PAIRS = sys.argv[1], int(sys.argv[2])
# These give their secret away on purpose.
LEAKS = ['branch', 'table']
PARTS = ['x25519', 'x25519-public', 'p256-public', 'p256-shared', 'p256-sign', 'aes-seal', 'aes-seal-text', 'aes-open-wrong', 'chacha-seal',
         'chacha-seal-text', 'chacha-open-wrong', 'chacha-extended', 'same', 'hmac', 'hkdf']


def watch(what, secret, more=''):
    # Without the random addresses that a program usually gets.
    done = subprocess.run(['setarch', '-R', 'qemu-x86_64', '-seed', '1', '-plugin', '/watch.so' + more, PROGRAM, what], input=secret, capture_output=True)
    assert done.returncode == 0, (what, done.returncode, done.stderr)
    return done.stderr.decode().strip().splitlines()[-1]


def secrets(what):
    """Pairs of secrets: random ones, and some that a careless program would treat in another way."""
    rng = random.Random(what)
    special = [bytes(63) + b'\1', b'\1' + bytes(63), b'\x7f' * 64, b'\x80' + b'\xff' * 63, bytes(range(64))]
    out = []
    while len(out) < 2 * PAIRS:
        one = special.pop() if special else rng.randbytes(64)
        # A key for P-256 has to be below its order and not 0.
        out.append(bytes([one[0] & 0x7f]) + one[1:31] + bytes([one[31] | 1]) + one[32:])
    return out


bad = []
with concurrent.futures.ThreadPoolExecutor(int(os.environ.get('WORKERS', '3'))) as pool:
    for what in LEAKS + PARTS:
        all_secrets = secrets(what)
        seen = list(pool.map(lambda it: {watch(what, it)}, all_secrets))
        # Now and then, the system puts something at another address, also for a secret that was there before. A secret counts as
        # different only if it never looks like the usual one.
        usual = collections.Counter(it for kinds in seen for it in kinds).most_common(1)[0][0]
        for at, kinds in enumerate(seen):
            for _ in range(8):
                if usual in kinds:
                    break
                kinds.add(watch(what, all_secrets[at]))
        others = [at for at, kinds in enumerate(seen) if usual not in kinds]
        is_right = bool(others) if what in LEAKS else not others
        _, instructions, accesses = usual.split()
        print(f'{"ok" if is_right else "FAILED":7} {what:18} {PAIRS} pairs, {len(others)} of {2 * PAIRS} secrets differ; {instructions} instructions, {accesses} accesses', flush=True)
        if not is_right:
            bad.append(what)
            if what not in LEAKS:
                print('        for example', all_secrets[others[0]].hex())
print('wrong:', bad)
sys.exit(1 if bad else 0)
