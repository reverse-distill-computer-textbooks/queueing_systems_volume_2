"""Allocate spare integer capacity for a toy pair of independent M/M/1 links."""
from fractions import Fraction


def allocate(flows, spare):
    if len(flows) != 2 or any(not 1 <= a <= 1000 for a in flows) or not 2 <= spare <= 1000:
        raise ValueError("two rates in 1..1000 and spare capacity in 2..1000 required")
    slack = [1, 1]
    for _ in range(spare-2):
        gain = [Fraction(a, x*(x+1)) for a,x in zip(flows, slack)]
        slack[int(gain[1] > gain[0])] += 1
    return slack


def occupancy(flows, slack):
    return sum(Fraction(a,x) for a,x in zip(flows,slack))


if __name__ == "__main__":
    a = (2, 8)
    x = allocate(a, 6)
    print("Spare capacity:", x)
    print("Mean total occupancy:", f"{float(occupancy(a,x)):.6f}")
