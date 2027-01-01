import unittest

from lift import Lift


class ChangeTest(unittest.TestCase):
    def test_opens_where_it_is(self):
        lift = Lift(floor=4)
        lift.call(6)
        lift.call(4)
        self.assertEqual([lift.step(), lift.floor], [4, 4])
        self.assertEqual([lift.step(), lift.step()], [None, 6])
