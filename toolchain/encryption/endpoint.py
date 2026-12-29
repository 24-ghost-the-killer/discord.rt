"""Attacks the bot of tests/endpoint or the server of tests/limit_server from outside, and says whether it is still there."""
import socket
import sys
import threading
import time
from collections import Counter

ADDRESS = ("127.0.0.1", 8080)
# What somebody asks who may, and how the answer starts.
QUESTIONS = {
    "bot": (b"GET /hello?name=ann HTTP/1.1\r\n\r\n", b"HTTP/1.1 200"),
    "server": (b'{"key":"a long key that nobody knows"}\n{"take":"GET /gateway "}\n', b'{"wait":'),
}
PROGRAM = sys.argv[1]


def hello():
    """Whether somebody else gets their answer, waiting for their turn if there are too many."""
    for _ in range(20):
        try:
            with socket.create_connection(ADDRESS, 3) as line:
                line.settimeout(12)
                line.sendall(QUESTIONS[PROGRAM][0])
                if line.recv(100).startswith(QUESTIONS[PROGRAM][1]):
                    return True
        except ConnectionRefusedError:
            return False
        except OSError:
            pass
        time.sleep(0.5)
    return False


def large(count):
    """So many requests of 1 MB, with a signature that is wrong. All end at the same moment."""
    head = b"POST / HTTP/1.1\r\nX-Signature-Ed25519: %s\r\nX-Signature-Timestamp: %d\r\nContent-Length: 1048576\r\n\r\n"
    head %= (b"ab" * 64, time.time())
    lines = [socket.create_connection(ADDRESS, 3) for _ in range(count)]
    together, results = threading.Barrier(count), []

    def one(line):
        try:
            line.settimeout(20)
            line.sendall(head + b"x" * 1048575)
        except OSError:
            pass
        try:
            together.wait(20)
            line.sendall(b"x")
        except (OSError, threading.BrokenBarrierError):
            pass
        try:
            results.append(line.recv(12).decode() or "nothing")
        except OSError as error:
            results.append(type(error).__name__)

    threads = [threading.Thread(target=one, args=(line,)) for line in lines]
    [it.start() for it in threads]
    [it.join() for it in threads]
    return Counter(results)


def silent(count):
    """So many who connect and say nothing, all at the same time."""
    lines = []
    for _ in range(count):
        try:
            lines.append(socket.create_connection(ADDRESS, 3))
        except OSError:
            break
    time.sleep(1)
    return len(lines)


assert hello(), f"the {PROGRAM} isn't there at the start"
print({"large": large, "silent": silent}[sys.argv[2]](int(sys.argv[3])))
if not hello():
    sys.exit(f"the {PROGRAM} is gone")
print(f"the {PROGRAM} is still there")
