import pathlib
import unittest

JEV = pathlib.Path(__file__).resolve().parents[2] / "crates" / "minici" / "src" / "jev.rs"


class JevHeaderTest(unittest.TestCase):
    def test_header_makes_no_unsupported_model_count(self):
        header = "\n".join(JEV.read_text().splitlines()[:10])
        self.assertNotIn("24-model", header)


if __name__ == "__main__":
    unittest.main()
