from collections import deque
from itertools import product
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "examples/python"))
from round_robin import schedule, metrics


def clock_oracle(jobs, quantum):
    # Advance one CPU tick at a time; scan all jobs for arrivals.
    ready = deque()
    remain = [s for _, s in jobs]
    slots, current, spent = [], None, 0
    last_arrival = max((a for a, _ in jobs), default=0)
    for t in range(last_arrival + sum(remain)):
        ready.extend(j for j, (a, _) in enumerate(jobs) if a == t)
        if current is not None and (not remain[current] or spent == quantum):
            if remain[current]:
                ready.append(current)
            current = None
        if current is None and ready:
            current, spent = ready.popleft(), 0
        slots.append(current)
        if current is not None:
            remain[current] -= 1
            spent += 1
    return slots


class RoundRobin(unittest.TestCase):
    def test_all_small_traces(self):
        count = 0
        options = list(product(range(3), range(1, 4)))
        for n in range(4):
            for jobs in product(options, repeat=n):
                for q in range(1, 4):
                    segments = schedule(jobs, q)
                    reference = clock_oracle(jobs, q)
                    timeline = [None] * len(reference)
                    self.assertEqual(sum(b-a for _, a, b in segments),
                                     sum(s for _, s in jobs))
                    for j, a, b in segments:
                        self.assertTrue(jobs[j][0] <= a < b and b-a <= q)
                        for t in range(a, b):
                            self.assertIsNone(timeline[t])
                            timeline[t] = j
                    self.assertEqual(timeline, reference)
                    want = [(reference.index(j)-a,
                             len(reference)-reference[::-1].index(j)-a)
                            for j, (a, _) in enumerate(jobs)]
                    self.assertEqual(metrics(jobs, segments), want)
                    count += 1
        self.assertEqual(count, 2460)

    def test_boundary_and_idle(self):
        self.assertEqual(schedule([(1, 2), (2, 1)], 1),
                         [(0, 1, 2), (1, 2, 3), (0, 3, 4)])
        for jobs, q in [([], 0), ([(0, 0)], 1), ([(-1, 1)], 1)]:
            with self.assertRaises(ValueError):
                schedule(jobs, q)
