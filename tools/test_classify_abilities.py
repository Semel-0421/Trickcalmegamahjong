import os
from pathlib import Path
import subprocess
import sys
import unittest


class ClassificationTests(unittest.TestCase):
    def test_cli_classifies_all_apostles(self):
        script = Path(__file__).with_name("classify_abilities.py")
        result = subprocess.run(
            [sys.executable, str(script)],
            capture_output=True,
            encoding="utf-8",
            env={**os.environ, "PYTHONIOENCODING": "utf-8"},
        )
        self.assertEqual(result.returncode, 0, result.stderr)
        rows = [line.split("|")[1:-1] for line in result.stdout.splitlines()[2:]]
        self.assertEqual(len(rows), 138)
        self.assertTrue(all(len(row) == 7 and all(field.strip() for field in row) for row in rows))
        activation = {row[1].strip(): row[-1].strip() for row in rows}
        self.assertEqual(len(activation), 138)
        self.assertEqual(activation["라이카"], "Active")
        self.assertEqual(activation["슈팡"], "Reactive")


if __name__ == "__main__":
    unittest.main()
