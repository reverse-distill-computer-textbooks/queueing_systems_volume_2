# Start here

Volume I develops the theory; Volume II asks what happens when scheduling, workload variation, and shared resources matter. Separate **the jobs**, **the resources**, **the service order**, and **the observation clock**. If you only measure the finishing jobs, a class that is left waiting can disappear from the metrics.

![Two different choices: scheduling and capacity](diagrams/levers.svg)

- Start with [the theory refresher](chapters/01.md), then [approximation under load](chapters/02.md). Distinguish a proved bound from a useful but unproved estimate.
- Use [priority](chapters/03.md) and [time sharing](chapters/04.md) to see how the same offered work can produce different delays for different groups.
- Use [network design](chapters/05.md) and [measurement](chapters/06.md) to test bottleneck calculations against local, controlled observations. Keep payload goodput distinct from link use.

## Round-robin lab

[Python](examples/python/round_robin.py) · [Rust](examples/rust/round_robin.rs) · [Python tests](tests/test_round_robin.py)

On a single simulated processor, a ready task receives up to one quantum, then yields if it still has work. Arrivals exactly at that deadline enter before the yielding job rejoins the ready list. Compare response (time until first CPU service) with turnaround (time until completion). An independent clock-by-clock implementation is checked on 2,460 finite traces in each port. This model has no dispatch overhead, I/O, parallelism, or operating-system timer jitter; fewer elapsed units in this toy result do not establish better production performance.

## Two-link capacity lab

[Python](examples/python/capacity.py) · [Rust](examples/rust/capacity.rs) · [Python tests](tests/test_capacity.py)

For two fixed offered rates aᵢ, allocate positive slack xᵢ above each rate. Under independent M/M/1 assumptions the mean total population is Σ aᵢ/xᵢ. With a fixed integer slack budget, allocating the next unit to the largest decrease aᵢ/[xᵢ(xᵢ+1)] is exact: each link has a decreasing list of marginal gains, and the largest remaining gains automatically respect prefix order. For smoothly divisible capacity, square-root allocation follows by equalizing aᵢ/xᵢ². Its cost (Σ√aᵢ)² divided by the total slack is a lower bound on discrete allocations.

Both ports check every feasible split for 3,456 input pairs/budgets. The toy example with rates 2 and 8, and six slack units, chooses [2,4] for mean occupancy 3. Different per-unit costs, rate-dependent routing, correlations, or nonexponential work can invalidate this objective or method.

## Study checkpoint

A policy can reduce first-service delay without reducing total CPU time or making every completion earlier. A larger capacity budget can reduce the sum of delays, but the amount depends on where the extra service is placed. Always state what is held fixed before claiming a win.
