# Round-robin scheduling experiment

Give a single CPU one FIFO ready list and allow preemption only when a quantum expires. A completed job leaves. At a slice boundary, put new arrivals in input order, before requeuing the expired job. Jobs already queued keep their positions. The scheduler jumps over idle gaps; idle intervals are not service. This is an integer-time model with zero switching overhead, no blocked jobs, and no external preemption.

In the demo, job 0 needs four ticks at time 0. Jobs 1 and 2 arrive at time 2, needing one and two ticks. With quantum two, job 0 runs first; both arrivals then run ahead of its second slice. Response means first execution minus arrival. Turnaround means final departure minus arrival. Job 0 responds immediately but finishes at 7; job 1 responds immediately and finishes at 3; job 2 responds after one tick and finishes at 5.

The independent oracle advances one tick at a time and matches the full per-tick CPU owner. Both ports check all 2,460 combinations of zero to three jobs, each with arrival 0–2 and service 1–3, and quantum 1–3. They also check response and turnaround against that trace and ensure CPU service is conserved. The exhaustive checks establish agreement in that finite range, not universal behavior or a real scheduler's time cost.

- Python: `python3 -m unittest discover -s tests -p test_round_robin.py -v`
- Rust: `rustc --edition=2021 --test examples/rust/round_robin.rs -o /tmp/rr-test && /tmp/rr-test`
