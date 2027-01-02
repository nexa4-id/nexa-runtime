import unittest

from soak import trends


class Drift(unittest.TestCase):
    def test_window_and_thresholds(self):
        stable = [{"rss_kib": 9000, "handles": 100}] * 70
        self.assertEqual(trends(stable[:69]), {})
        self.assertFalse(trends(stable)["suspect"])
        for key, delta in (("rss_kib", 16385), ("handles", 33)):
            high = dict(stable[0])
            high[key] += delta
            self.assertFalse(trends(stable + [high])["suspect"])
            self.assertTrue(trends(stable + [high] * 30)["suspect"])


if __name__ == "__main__":
    unittest.main()
