"""Unit tests for tools/build_player_apk.py (runs without Android SDK)."""
from __future__ import annotations

import json
from pathlib import Path
import tempfile
import unittest

from tools import build_player_apk as bpa


class BuildPlayerApkTests(unittest.TestCase):
    def test_url_normalization_and_precedence(self) -> None:
        secrets = '# c\nTRICKCAL_PUBLIC_URL="https://sec.tail.ts.net"\n'
        ts = '{"Self":{"DNSName":"ts.tail.ts.net."}}'
        self.assertEqual(
            bpa.resolve_game_url("https://cli.tail.ts.net", "https://env.ts.net", secrets, ts),
            "https://cli.tail.ts.net/",
        )
        self.assertEqual(
            bpa.resolve_game_url(None, "https://env.ts.net/", secrets, ts),
            "https://env.ts.net/",
        )
        self.assertEqual(
            bpa.resolve_game_url(None, None, secrets, ts),
            "https://sec.tail.ts.net/",
        )
        self.assertEqual(
            bpa.resolve_game_url(None, None, "GOOGLE_CLIENT_ID=x\n", ts),
            "https://ts.tail.ts.net/",
        )
        for bad in (
            "http://plain.example.com/",
            "https://u:p@example.com/",
            "https://example.com/sub",
            "https://example.com/?a=1",
            "https://example.com/#frag",
        ):
            with self.assertRaises(ValueError):
                bpa.normalize_game_url(bad)

    def test_refuses_msix_virtualized_paths(self) -> None:
        msix_local = r"C:\Users\Admin\AppData\Local\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Local"
        msix = Path(msix_local + r"\trickcal-admin")
        with self.assertRaises(RuntimeError):
            bpa.assert_not_msix_virtualized(msix, "admin")
        with self.assertRaises(RuntimeError):
            bpa.default_admin_dir({"LOCALAPPDATA": msix_local})

    def test_parse_output_metadata(self) -> None:
        sample = json.dumps(
            {
                "version": 3,
                "elements": [{"versionCode": 6, "versionName": "0.1.11-alpha", "outputFile": "app-release.apk"}],
            }
        )
        self.assertEqual(bpa.parse_output_metadata(sample), (6, "0.1.11-alpha"))

    def test_auto_keystore_bootstrap_and_orphan_guard(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            keys = Path(tmp) / "keys"

            def fake_gen(path: Path, pw: str) -> None:
                self.assertEqual(len(pw), 64)
                path.write_bytes(b"pkcs12-bytes")

            jks1, pw1, created1 = bpa.ensure_auto_keystore(keys, generator=fake_gen)
            self.assertTrue(created1)
            self.assertTrue(jks1.is_file())

            jks2, pw2, created2 = bpa.ensure_auto_keystore(
                keys, generator=lambda _p, _w: self.fail("should not regenerate existing keystore")
            )
            self.assertFalse(created2)
            self.assertEqual((jks1, pw1), (jks2, pw2))

            (keys / "player-keystore.pass").unlink()
            with self.assertRaises(RuntimeError):
                bpa.ensure_auto_keystore(keys, generator=fake_gen)
            self.assertEqual(jks1.read_bytes(), b"pkcs12-bytes")

    def test_stage_built_apk_writes_immutable_version_prunes_and_exports_release_copy(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            dl = Path(tmp) / "downloads"
            rel = Path(tmp) / "release-assets"
            commit_a = "11111111deadbeef11111111deadbeef11111111"
            commit_b = "22222222deadbeef22222222deadbeef22222222"
            commit_c = "33333333deadbeef33333333deadbeef33333333"

            m1 = bpa.stage_built_apk(b"apk-v4", 4, "0.1.10-alpha", commit_a, "https://g.ts.net/", dl, built_at=100)
            m2 = bpa.stage_built_apk(b"apk-v5", 5, "0.1.11-alpha", commit_b, "https://g.ts.net/", dl, built_at=200)
            m3 = bpa.stage_built_apk(
                b"apk-v6",
                6,
                "0.1.11-alpha",
                commit_c,
                "https://g.ts.net/",
                dl,
                release_copy_dir=rel,
                built_at=300,
            )

            self.assertFalse((dl / str(m1["apk_file"])).exists())
            self.assertTrue((dl / str(m2["apk_file"])).is_file())
            self.assertTrue((dl / str(m3["apk_file"])).is_file())

            manifest = json.loads((dl / "player-app.json").read_text(encoding="utf-8"))
            self.assertEqual(manifest["apk_file"], "trickcal-mahjong-v6-33333333.apk")
            self.assertEqual(manifest["size_bytes"], 6)
            self.assertEqual(manifest["commit"], commit_c)
            self.assertEqual((rel / "trickcal-player-0.1.11-alpha.apk").read_bytes(), b"apk-v6")


if __name__ == "__main__":
    unittest.main()
