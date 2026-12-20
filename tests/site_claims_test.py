"""Checks the public site and README against verified repo facts (TASK 004 + 005)."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INDEX = ROOT / "web" / "index.html"
TEXT_SUFFIXES = {".html", ".htm", ".md", ".js", ".css", ".txt", ".json", ".xml", ".svg"}
PAID_PRICES = {"1", "10", "30"}
LABS_TOOLS = [
    "minici-yaml-fixer",
    "minici-tia",
    "minici-hermit",
    "minici-assertion-guard",
    "minici-flaky",
    "minici-triage",
    "minici-bisector",
]
LIVE_DEMO_FIGURES = ["+$402.69", "ENG-842", "$814.20", "-$1,240"]


def site_files():
    web_files = (p for p in (ROOT / "web").rglob("*") if p.is_file() and p.suffix in TEXT_SUFFIXES)
    return [ROOT / "README.md", *sorted(web_files)]


def read(path):
    return path.read_text(encoding="utf-8")


def pricing_section(text):
    return text[text.index('id="pricing"') : text.index('id="roadmap"')]


class SiteClaimsTest(unittest.TestCase):
    def test_a1_no_minici_notify_command(self):
        for path in site_files():
            with self.subTest(file=path.relative_to(ROOT).as_posix()):
                self.assertNotIn("minici notify", read(path))

    def test_a2_no_dry_run_only_label(self):
        for path in site_files():
            with self.subTest(file=path.relative_to(ROOT).as_posix()):
                self.assertNotIn("Dry-Run Only", read(path))

    def test_a3_paid_prices_are_starter_pro_team_only(self):
        for path in site_files():
            text = read(path)
            with self.subTest(file=path.relative_to(ROOT).as_posix()):
                self.assertIsNone(re.search(r"\$29(?![\d.,])", text))
                self.assertLessEqual(set(re.findall(r"\(\$(\d+)/mo\)", text)), PAID_PRICES)
        plan_prices = set(re.findall(r'price-num">\$(\d+)', read(INDEX))) - {"0"}
        self.assertEqual(plan_prices, PAID_PRICES)

    def test_a4_labs_tools_not_in_pricing_table(self):
        pricing = pricing_section(read(INDEX))
        for tool in LABS_TOOLS:
            with self.subTest(tool=tool):
                self.assertNotIn(tool, pricing)
        self.assertIn("Labs / Roadmap", read(INDEX))

    def test_a5_no_hardcoded_live_demo_figures_on_home_page(self):
        text = read(INDEX)
        for figure in LIVE_DEMO_FIGURES:
            with self.subTest(figure=figure):
                self.assertNotIn(figure, text)


if __name__ == "__main__":
    unittest.main()
