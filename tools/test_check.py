"""Check platform-specific npm resolution and check-script paths."""
import unittest
from pathlib import Path
from unittest.mock import patch

from tools import check


class CheckTests(unittest.TestCase):
    def test_npm_resolution(self):
        for platform, executable in (("win32", "npm.cmd"), ("linux", "npm")):
            with self.subTest(platform=platform):
                with patch.object(check.sys, "platform", platform):
                    with patch.object(check.shutil, "which", return_value=executable) as which:
                        self.assertEqual(check.npm_cmd(), executable)
                        which.assert_called_once_with(executable)

    def test_missing_npm_exits(self):
        with patch.object(check.shutil, "which", return_value=None), patch("builtins.print"):
            with self.assertRaises(SystemExit) as caught:
                check.npm_cmd()
        self.assertEqual(caught.exception.code, 1)

    def test_check_paths_resolve_from_script_location(self):
        root = Path(__file__).resolve().parents[1]
        self.assertEqual(check.ROOT, root)
        self.assertEqual(check.CLIENT, root / "client")
        with patch.object(check, "npm_cmd", return_value="npm"):
            steps = check.build_steps()
        self.assertIn(
            ("python tools/build_wasm.py", [check.sys.executable, str(root / "tools" / "build_wasm.py")], root),
            steps,
        )
        self.assertEqual(steps[-1][2], root / "client")
        self.assertIn(
            (
                "python tools/check_epid_assets.py",
                [check.sys.executable, str(root / "tools" / "check_epid_assets.py")],
                root,
            ),
            steps,
        )
