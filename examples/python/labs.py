"""Deterministic OSTEP experiments. Run: python3 examples/python/labs.py all"""
from collections import deque
from pathlib import Path
from tempfile import TemporaryDirectory
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from threading import Lock
from queue import Queue


def ticks(bursts, quantum):
    assert all(n > 0 for n in bursts) and quantum > 0
    ready = deque(enumerate(bursts))
    clock = 0
    first = [None] * len(bursts)
    done = [0] * len(bursts)
    while ready:
        job, left = ready.popleft()
        if first[job] is None:
            first[job] = clock
        run = min(left, quantum)
        clock += run
        if left > run:
            ready.append((job, left - run))
        else:
            done[job] = clock
    return first, done


def intro():
    # Two read/modify/write sequences on a single simulated CPU.
    cell = 0
    copy_a = cell
    copy_b = cell
    cell = copy_a + 1
    assert cell == 1
    cell = copy_b + 1
    assert cell == 1


def process():
    result = subprocess.run(
        [sys.executable, "-c", "import sys; print('child ready'); sys.exit(7)"],
        capture_output=True, timeout=5, check=False,
    )
    assert result.stdout.strip() == b"child ready"
    assert result.returncode == 7


def cpu():
    assert ticks([8, 2, 1], 8) == ([0, 8, 10], [8, 10, 11])
    assert ticks([8, 2, 1], 2) == ([0, 2, 4], [11, 4, 5])
    assert ticks([], 2) == ([], [])


def choose(weights, ticket):
    for i, w in enumerate(weights):
        if ticket < w:
            return i
        ticket -= w
    raise ValueError("ticket outside draw domain")


def tickets():
    assert [choose([2, 3, 1], t) for t in range(6)] == [0, 0, 1, 1, 1, 2]
    assert choose([0, 2], 0) == 1


def translate(va, table, page_size):
    page, offset = divmod(va, page_size)
    frame, writable = table[page]
    return frame * page_size + offset, writable


def memory():
    a = {2: (9, False)}
    b = {2: (4, True)}
    assert translate(0x2345, a, 4096) == (0x9345, False)
    assert translate(0x2345, b, 4096) == (0x4345, True)
    assert translate(0x2fff, a, 4096) == (0x9fff, False)
    try:
        translate(0x3000, a, 4096)
    except KeyError:
        pass
    else:
        raise AssertionError("unmapped page resolved")


def misses(trace, frames, lru):
    cache = deque()
    faults = 0
    for page in trace:
        if page not in cache:
            faults += 1
            if len(cache) == frames:
                cache.popleft()
            cache.append(page)
        elif lru:
            cache.remove(page)
            cache.append(page)
    return faults


def paging():
    trace = [1, 2, 3, 4, 1, 2, 5, 1, 2, 3, 4, 5]
    assert [misses(trace, f, False) for f in [3, 4]] == [9, 10]
    assert [misses(trace, f, True) for f in [3, 4]] == [10, 8]


def threads():
    counter = 0
    lock = Lock()

    def worker(_):
        nonlocal counter
        for _ in range(250):
            with lock:
                counter += 1

    with ThreadPoolExecutor(max_workers=4) as pool:
        list(pool.map(worker, range(4)))
    assert counter == 1000


def queue():
    q = Queue(maxsize=2)

    def produce():
        for value in [2, 3, 5]:
            q.put(value, timeout=3)
        q.put(None, timeout=3)

    with ThreadPoolExecutor(max_workers=1) as pool:
        future = pool.submit(produce)
        observed = []
        while (value := q.get(timeout=3)) is not None:
            observed.append(value)
        future.result(timeout=3)
    assert observed == [2, 3, 5]


def events():
    # A simulated readiness queue does not block on idle sources.
    pending = {"A": deque([10, 20, 30]), "B": deque([8]), "C": deque()}
    ready = deque(s for s in pending if pending[s])
    observed = []
    while ready:
        source = ready.popleft()
        observed.append((source, pending[source].popleft()))
        if pending[source]:
            ready.append(source)
    assert observed == [("A", 10), ("B", 8), ("A", 20), ("A", 30)]


def distance(head, order):
    return sum(abs(a - b) for a, b in zip([head, *order], order))


def disk():
    head, req = 50, [10, 80, 45, 52]
    sweep = sorted((x for x in req if x >= head)) + sorted((x for x in req if x < head), reverse=True)
    assert distance(head, req) == 152
    assert distance(head, sweep) == 100


def xor3(a, b, c):
    return a ^ b ^ c


def raid():
    a, b, c = 0x5A, 0x91, 0xE3
    p = xor3(a, b, c)
    assert (xor3(p, b, c), xor3(p, a, c), xor3(p, a, b)) == (a, b, c)


def files():
    # Only the temporary directory is modified. This checks namespace visibility,
    # not durability through actual power loss.
    with TemporaryDirectory() as d:
        old, staged = Path(d) / "current", Path(d) / "next"
        old.write_bytes(b"before")
        with staged.open("wb") as writer:
            writer.write(b"after")
            writer.flush()
            os.fsync(writer.fileno())
        os.replace(staged, old)
        assert old.read_bytes() == b"after" and not staged.exists()


def recover(log):
    value = 0
    pending = None
    for tag, item in log:
        if tag == "prepare":
            pending = item
        elif tag == "commit" and pending is not None:
            value, pending = pending, None
    return value


def journal():
    events = [("prepare", 13), ("commit", None), ("prepare", 21), ("commit", None)]
    assert [recover(events[:i]) for i in range(5)] == [0, 0, 13, 13, 21]


def flash():
    log = [("alpha", 1), ("beta", 2), ("alpha", 3)]
    location = {key: pos for pos, (key, _) in enumerate(log)}
    survivors = [record for pos, record in enumerate(log) if location[record[0]] == pos]
    assert survivors == [("beta", 2), ("alpha", 3)]


def retry():
    server_count = 0
    receipts = {}

    def increment(request_id):
        nonlocal server_count
        if request_id not in receipts:
            server_count += 1
            receipts[request_id] = server_count
        return receipts[request_id]

    increment(11)  # act as if this reply vanished
    assert increment(11) == 1
    assert increment(12) == 2 and server_count == 2


LABS = {
    name: globals()[name] for name in
    "intro process cpu tickets memory paging threads queue events disk raid files journal flash retry".split()
}


def main():
    names = sys.argv[1:] or ["all"]
    if names == ["all"]:
        names = list(LABS)
    for name in names:
        if name not in LABS:
            raise SystemExit("choose: all, " + ", ".join(LABS))
        LABS[name]()
        print(f"{name}: ok")


if __name__ == "__main__":
    main()
