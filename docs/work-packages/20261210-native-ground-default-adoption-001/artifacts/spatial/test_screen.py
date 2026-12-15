from fractions import Fraction as F
import unittest

from screen import Invalid, Infeasible, geometry, solve


class ScreenTests(unittest.TestCase):
    def setUp(self):
        self.grid = [(43, 243), (43, 244), (44, 243), (44, 244)]
        self.weights = geometry(self.grid)
        self.series = [[F(12), F(12), F(12)]] * 4

    def test_constant(self):
        self.assertEqual(sum(self.weights), 1)
        self.assertTrue(all(w > 0 for w in self.weights))
        self.assertEqual(solve(self.weights, self.series), [12] * 4)

    def test_cancel(self):
        series = [[10, 10, 12], [14, 14, 12]] * 2
        witness = solve([F(1, 4)] * 4, series)
        self.assertEqual(sum(witness), 48)
        self.assertTrue(witness[0] < 12 < witness[1])

    def test_exact_boundary_rejected(self):
        with self.assertRaises(Infeasible):
            solve(self.weights, [[10, 12, 12]] * 4)
        with self.assertRaises(Infeasible):
            solve(self.weights, [[7, 12, 12]] + self.series[1:])

    def test_incomplete(self):
        with self.assertRaises(Invalid):
            solve(self.weights, self.series[:3])
        with self.assertRaises(Invalid):
            solve(self.weights, [[12, 12]] * 4)

    def test_illumination(self):
        from screen import daylight
        self.assertTrue(all(v < -0.833 for v in daylight('20220622')))
        with self.assertRaises(Invalid):
            daylight('20221222')

    def test_packed_scale_and_support(self):
        from screen import unpack, code, BANDS
        from hours import read
        day = '20220622'
        h, band, row = next((h,b,r) for h in range(1,49) for b in BANDS
                            if (r:=read(day,h,b))['metadata']['binaryScaleFactor']==4)
        self.assertTrue(all(v%2==0 for v in unpack(row,day,band,h)))
        with self.assertRaises(Invalid):
            code(.008,4)
        with self.assertRaises(Invalid):
            unpack(row,'20220623',band,h)
        row['metadata']['binaryScaleFactor'] = 2
        with self.assertRaises(Invalid):
            unpack(row,day,band,h)

    def test_projection(self):
        import json
        import math
        from hours import ROOT, verify_projection
        src=ROOT/'20220622'
        rows=(src/'point.txt').read_text().splitlines()
        row=rows[0].split()
        row[7]=str(math.nextafter(float(row[7]),math.inf))
        rows[0]=' '.join(row)
        with self.assertRaises(Invalid):
            verify_projection(('\n'.join(rows)).encode(),json.loads((src/'exact.json').read_text()))

    def test_grid(self):
        for bad in (self.grid[:-1], self.grid[:3] + [self.grid[0]], [(0,0),(0,1),(1,0),(1,1)]):
            with self.assertRaises(Invalid):
                geometry(bad)


if __name__ == '__main__':
    unittest.main()
