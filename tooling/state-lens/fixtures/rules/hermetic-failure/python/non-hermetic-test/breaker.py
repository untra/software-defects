import unittest
from datetime import datetime as clock


def _now():
    return clock.now()


def expired(deadline):
    return _now() >= deadline


class ExpiryTest(unittest.TestCase):
    def test_future_deadline_is_open(self):
        self.assertFalse(expired(clock(2030, 1, 1)))
