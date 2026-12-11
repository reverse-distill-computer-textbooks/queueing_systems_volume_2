import math
from pathlib import Path
import sys
import unittest

sys.path.insert(0,str(Path(__file__).resolve().parents[1] / "examples/python"))
from capacity import allocate, occupancy


class Capacity(unittest.TestCase):
    def test_every_small_split(self):
        count=0
        for a in range(1,13):
            for b in range(1,13):
                for spare in range(2,26):
                    flows=(a,b)
                    x=allocate(flows,spare)
                    self.assertEqual(sum(x),spare)
                    value=occupancy(flows,x)
                    self.assertEqual(value,min(occupancy(flows,(j,spare-j)) for j in range(1,spare)))
                    self.assertGreaterEqual(float(value)+1e-12,(math.sqrt(a)+math.sqrt(b))**2/spare)
                    count+=1
        self.assertEqual(count,3456)

    def test_ties_and_invalid(self):
        self.assertEqual(allocate((1,1),3),[2,1])
        self.assertEqual(allocate((2,8),6),[2,4])
        for flow,spare in [((0,1),3),((1,1),1),((1,),3)]:
            with self.assertRaises(ValueError):
                allocate(flow,spare)
