"""Integer-time round robin with stable input order for simultaneous arrivals."""
from collections import deque


def schedule(jobs, quantum):
    if quantum <= 0 or any(a < 0 or s <= 0 for a, s in jobs):
        raise ValueError("positive quantum/service and nonnegative arrival required")
    order = sorted(range(len(jobs)), key=lambda j: (jobs[j][0], j))
    remain = [s for _, s in jobs]
    ready = deque()
    segments = []
    t = cursor = 0
    while ready or cursor < len(order):
        if not ready:
            t = max(t, jobs[order[cursor]][0])
        while cursor < len(order) and jobs[order[cursor]][0] <= t:
            ready.append(order[cursor])
            cursor += 1
        j = ready.popleft()
        duration = min(quantum, remain[j])
        segments.append((j, t, t + duration))
        t += duration
        remain[j] -= duration
        # Admission at the boundary is before requeue of the expired job.
        while cursor < len(order) and jobs[order[cursor]][0] <= t:
            ready.append(order[cursor])
            cursor += 1
        if remain[j]:
            ready.append(j)
    return segments


def metrics(jobs, segments):
    first = [None] * len(jobs)
    last = [None] * len(jobs)
    for j, start, finish in segments:
        if first[j] is None:
            first[j] = start
        last[j] = finish
    return [(first[j] - a, last[j] - a) for j, (a, _) in enumerate(jobs)]


if __name__ == "__main__":
    jobs = [(0, 4), (2, 1), (2, 2)]
    segments = schedule(jobs, 2)
    for j, start, finish in segments:
        print(f"job {j}: [{start}, {finish})")
    for j, (response, turnaround) in enumerate(metrics(jobs, segments)):
        print(f"job {j}: response={response}, turnaround={turnaround}")
