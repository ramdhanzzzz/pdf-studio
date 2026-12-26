"""Sample Windows process metrics until the launched PDF Studio process exits."""
import csv
import sys
import time

import psutil


def sample(parent, writer):
    start = time.monotonic()
    children_seen = {}
    while parent.is_running() or any(
        child.is_running() for child in children_seen.values()
    ):
        elapsed = time.monotonic() - start
        if not parent.is_running() and elapsed > last_parent_seen + 10:
            break
        if parent.is_running():
            last_parent_seen = elapsed
            for child in parent.children(recursive=True):
                children_seen[child.pid] = child
        for process in [parent, *children_seen.values()]:
            try:
                with process.oneshot():
                    cpu = process.cpu_times()
                    writer.writerow([
                        round(elapsed, 4), process.pid, process.name(),
                        process.memory_info().rss, cpu.user + cpu.system,
                        process.num_handles(), process.num_threads(),
                    ])
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                continue
        time.sleep(0.1)


if __name__ == "__main__":
    with open(sys.argv[2], "w", newline="", encoding="utf-8") as output:
        writer = csv.writer(output)
        writer.writerow(["elapsed_s", "pid", "name", "working_set_bytes",
                         "cpu_s", "handles", "threads"])
        sample(psutil.Process(int(sys.argv[1])), writer)
