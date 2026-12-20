import ast
import pathlib
import unittest

SHIM = pathlib.Path(__file__).resolve().parents[2] / "tools" / "jev_systemone_server.py"


def _port_default() -> int:
    tree = ast.parse(SHIM.read_text())
    for node in ast.walk(tree):
        if (
            isinstance(node, ast.Call)
            and isinstance(node.func, ast.Attribute)
            and node.func.attr == "add_argument"
            and node.args
            and isinstance(node.args[0], ast.Constant)
            and node.args[0].value == "--port"
        ):
            for kw in node.keywords:
                if kw.arg == "default":
                    return kw.value.value
    raise AssertionError("--port default not found")


class ShimPortTest(unittest.TestCase):
    def test_default_port_matches_rust_client(self):
        self.assertEqual(_port_default(), 11435)


if __name__ == "__main__":
    unittest.main()
