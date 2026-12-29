"""Lets servers of OpenSSL greet the client of library/tls: good and bad certificates, other ciphers, and random messages.

It runs in the toolchain's container, without a network. `openssl.sh` starts it with the path of the client.
"""
import pathlib, random, socket, ssl, subprocess, sys, tempfile, time

PEER = sys.argv[1]
SEED = int(sys.argv[2]) if len(sys.argv) > 2 else 1
HERE = pathlib.Path(tempfile.mkdtemp())
DAY = 86400


def run(*args, **more):
    return subprocess.run([str(it) for it in args], check=True, capture_output=True, cwd=HERE, **more).stdout


def make_key(name, kind):
    if kind.startswith('rsa'):
        run('openssl', 'genpkey', '-algorithm', 'RSA', '-pkeyopt', f'rsa_keygen_bits:{kind[3:]}', '-out', f'{name}.key')
    else:
        run('openssl', 'genpkey', '-algorithm', 'EC', '-pkeyopt', f'ec_paramgen_curve:{kind}', '-out', f'{name}.key')


def make(name, issuer=None, kind='P-256', extensions='', start=-DAY, end=30 * DAY, digest='sha256', subject=None):
    """A certificate for this name of a file, signed by the issuer or by itself."""
    make_key(name, kind)
    stamp = lambda it: time.strftime('%Y%m%d%H%M%SZ', time.gmtime(time.time() + it))
    run('openssl', 'req', '-new', '-key', f'{name}.key', '-subj', f'/CN={subject or name}', '-out', f'{name}.csr')
    (HERE / f'{name}.ext').write_text(extensions)
    by = ['-CA', f'{issuer}.pem', '-CAkey', f'{issuer}.key'] if issuer else ['-signkey', f'{name}.key']
    run('openssl', 'x509', '-req', '-in', f'{name}.csr', *by, f'-{digest}', '-extfile', f'{name}.ext',
        '-not_before', stamp(start), '-not_after', stamp(end), '-out', f'{name}.pem')
    return name


CA = 'basicConstraints=critical,CA:TRUE\nkeyUsage=critical,keyCertSign\n'
NAME = 'subjectAltName=DNS:test.example\n'


def free_port():
    with socket.socket() as it:
        it.bind(('127.0.0.1', 0))
        return it.getsockname()[1]


def serve(name, *flags, chain=None, client=(), say=None):
    """Starts `openssl s_server`, and gives what the client says and the exit code. `say` is what the server types."""
    port = free_port()
    more = ['-cert_chain', f'{chain}.pem'] if chain else []
    server = subprocess.Popen(['openssl', 's_server', '-accept', f'127.0.0.1:{port}', '-cert', f'{name}.pem', '-key', f'{name}.key',
                               '-naccept', '1', *more, *flags], cwd=HERE, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    try:
        for _ in range(200):
            # The port is there as soon as the kernel lists it, without a connection that would count.
            if f':{port:04X} ' in pathlib.Path('/proc/net/tcp').read_text():
                break
            time.sleep(0.02)
        peer = subprocess.Popen([PEER, '-port', str(port), '-trust-cert', str(HERE / 'root.pem'), '-host-name', 'test.example', *client],
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        for line in say or []:
            time.sleep(0.4)
            server.stdin.write(line)
            server.stdin.flush()
        if say is None:
            time.sleep(0.05)
        _, error = peer.communicate(timeout=30)
        out = b''
        if say is not None:
            out = server.communicate(timeout=10)[0]
        return peer.returncode, error.decode().strip(), out
    finally:
        server.kill()
        server.wait()


failures = []


def check(what, is_right, detail=''):
    print(('ok      ' if is_right else 'FAILED  ') + what + (f': {detail}' if detail else ''), flush=True)
    if not is_right:
        failures.append(what)


def certificates():
    make('root', extensions=CA)
    make('middle', 'root', extensions=CA)
    make('other', extensions=CA, subject='root')
    good = [('p256', dict()), ('p384', dict(kind='P-384')), ('rsa2048', dict(kind='rsa2048')), ('rsa3072', dict(kind='rsa3072')),
            ('sha384', dict(digest='sha384'))]
    for name, more in good:
        make(name, 'root', extensions=NAME, **more)
        code, error, _ = serve(name, client=['-shim-shuts-down'])
        check(f'takes {name}', code == 0, error)
    make('star', 'root', extensions='subjectAltName=DNS:*.example.org,DNS:test.example\n')
    make('below', 'middle', extensions=NAME)
    code, error, _ = serve('below', chain='middle', client=['-shim-shuts-down'])
    check('takes one with an authority between', code == 0, error)

    make('expired', 'root', extensions=NAME, start=-20 * DAY, end=-DAY)
    make('future', 'root', extensions=NAME, start=DAY)
    make('wrong', 'root', extensions='subjectAltName=DNS:other.example\n')
    make('onlycn', 'root', subject='test.example')
    make('longstar', 'root', extensions='subjectAltName=DNS:*.example\n')
    make('stranger', 'other', extensions=NAME)
    make('alone', extensions=NAME)
    make('clients', 'root', extensions=NAME + 'extendedKeyUsage=clientAuth\n')
    make('sha1', 'root', extensions=NAME, digest='sha1')
    make('rule', 'root', extensions=NAME + '1.2.3.4=critical,ASN1:NULL\n')
    make('byserver', 'p256', extensions=NAME)
    make('limits', 'root', extensions=CA + 'nameConstraints=permitted;DNS:example.org\n')
    make('outside', 'limits', extensions=NAME)
    make('zero', 'root', extensions='basicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign\n')
    make('one', 'zero', extensions=CA)
    make('deep', 'one', extensions=NAME)
    (HERE / 'both.pem').write_text((HERE / 'one.pem').read_text() + (HERE / 'zero.pem').read_text())
    bad = [('expired', None), ('future', None), ('wrong', None), ('onlycn', None), ('longstar', None), ('stranger', None),
           ('stranger', 'other'), ('alone', None), ('clients', None), ('sha1', None), ('rule', None), ('byserver', 'p256'), ('below', None),
           ('outside', 'limits'), ('deep', 'both')]
    for name, chain in bad:
        code, error, _ = serve(name, chain=chain, client=['-shim-shuts-down'])
        check(f'refuses {name}' + (f' with {chain}' if chain else ''), code == 1 and "certificate can't be trusted" in error, error)


def others():
    for what, flags in [('TLS 1.2', ['-no_tls1_3']), ('AES', ['-ciphersuites', 'TLS_AES_128_GCM_SHA256:TLS_AES_256_GCM_SHA384']),
                        ('P-256', ['-groups', 'P-256']), ('a certificate of the client', ['-Verify', '1'])]:
        code, error, _ = serve('p256', *flags, client=['-shim-shuts-down'])
        check(f'refuses a server that wants {what}', code == 1 and error != '', error)


def key_updates():
    # `k` changes the server's key, and `K` asks the client to change its own too.
    say = [b'one\n', b'k\n', b'two\n', b'K\n', b'three\n', b'K\n', b'K\n', b'four\n', b'Q\n']
    code, error, out = serve('p256', say=say)
    wanted = [bytes(it ^ 0xff for it in word) for word in (b'one\n', b'two\n', b'three\n', b'four\n')]
    check('key updates', code == 0 and all(it in out for it in wanted), error)


def messages(seed, count):
    """Python's `ssl` is OpenSSL too. It sends random messages, and the client gives each back with all bits turned."""
    rng = random.Random(seed)
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_3
    context.load_cert_chain(HERE / 'p256.pem', HERE / 'p256.key')
    listener = socket.create_server(('127.0.0.1', 0))
    size = rng.choice([1, 7, 512, 20000])
    peer = subprocess.Popen([PEER, '-port', str(listener.getsockname()[1]), '-trust-cert', str(HERE / 'root.pem'), '-host-name', 'test.example',
                             '-read-size', str(size)], stderr=subprocess.PIPE)
    total = 0
    try:
        listener.settimeout(20)
        plain, _ = listener.accept()
        plain.settimeout(30)
        with context.wrap_socket(plain, server_side=True) as stream:
            for _ in range(count):
                most = 300 if size < 8 else 70000
                text = rng.randbytes(rng.choice([0, 1, 2, 100, 16383, 16384, 16385, rng.randrange(most)]) if most > 300 else rng.randrange(most))
                got = bytearray()
                # A record at a time, since Python can't read and write a connection in two threads at once.
                for start in range(0, len(text), 16384):
                    stream.sendall(text[start:start + 16384])
                    while len(got) < min(len(text), start + 16384):
                        part = stream.recv(65536)
                        if not part:
                            raise EOFError(peer.stderr.read().decode())
                        got += part
                if bytes(it ^ 0xff for it in got) != text:
                    return False, 'another text came back'
                total += len(text)
            stream.unwrap()
        return peer.wait(20) == 0, f'{count} messages, {total} bytes'
    except Exception as error:
        return False, repr(error)
    finally:
        peer.kill()


certificates()
others()
key_updates()
for seed in range(SEED, SEED + 8):
    check(f'random messages with seed {seed}', *messages(seed, 40))
print(f'{len(failures)} failed', failures)
sys.exit(1 if failures else 0)
