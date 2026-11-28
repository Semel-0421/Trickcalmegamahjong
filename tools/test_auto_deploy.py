"""Safety regression tests for the local Cloudflare auto-deploy supervisor."""

import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

from tools import auto_deploy as deploy


class AutoDeployTests(unittest.TestCase):
    def test_restore_verified_cached_release(self):
        sha = "a" * 40
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            release = root / "slot-a"
            release.mkdir()
            manifest = root / "active.json"
            manifest.write_text(
                json.dumps({"sha": sha, "slot": "slot-a"}), encoding="utf-8"
            )
            with (
                mock.patch.object(deploy, "DEPLOY", root),
                mock.patch.object(deploy, "ACTIVE_FILE", manifest),
                mock.patch.object(deploy, "checkout_commit", return_value=sha),
            ):
                self.assertEqual(
                    deploy.previous_deployment(), (release, sha, "slot-a")
                )

    def test_untrusted_manifest_never_selects_arbitrary_directory(self):
        with tempfile.TemporaryDirectory() as directory:
            manifest = Path(directory) / "active.json"
            manifest.write_text(
                json.dumps({"sha": "a" * 40, "slot": "../other"}),
                encoding="utf-8",
            )
            with (
                mock.patch.object(deploy, "DEPLOY", Path(directory)),
                mock.patch.object(deploy, "ACTIVE_FILE", manifest),
                mock.patch.object(deploy, "git", return_value="b" * 40),
                mock.patch.object(deploy, "checkout_commit") as checkout,
            ):
                self.assertEqual(deploy.previous_deployment()[2], None)
                checkout.assert_not_called()

    def test_current_version_is_not_redeployed(self):
        sha = "a" * 40
        with mock.patch.object(
            deploy, "previous_deployment", return_value=(Path("/old"), sha, None)
        ):
            supervisor = deploy.AutoDeploy()
        with (
            mock.patch.object(supervisor, "fetch_head", return_value=sha),
            mock.patch.object(supervisor, "prepare_slot") as prepare,
        ):
            supervisor.update_if_needed()
            prepare.assert_not_called()

    def test_failed_candidate_does_not_interrupt_running_game(self):
        old_sha = "a" * 40
        new_sha = "b" * 40
        with mock.patch.object(
            deploy, "previous_deployment", return_value=(Path("/old"), old_sha, None)
        ):
            supervisor = deploy.AutoDeploy()
        supervisor.game = mock.Mock()
        with (
            mock.patch.object(supervisor, "fetch_head", return_value=new_sha),
            mock.patch.object(supervisor, "prepare_slot", return_value=Path("/new")),
            mock.patch.object(supervisor, "verify", side_effect=RuntimeError("bad build")),
            mock.patch.object(supervisor, "promote") as promote,
        ):
            supervisor.update_if_needed()
            promote.assert_not_called()
            supervisor.game.stop.assert_not_called()
            self.assertEqual(supervisor.sha, old_sha)
            self.assertEqual(supervisor.failed_sha, new_sha)

    def test_failed_new_server_rolls_back_old_release(self):
        old_sha = "a" * 40
        with mock.patch.object(
            deploy, "previous_deployment", return_value=(Path("/old"), old_sha, None)
        ):
            supervisor = deploy.AutoDeploy()
        old_game = mock.Mock()
        supervisor.game = old_game
        with mock.patch.object(deploy, "GameServices") as services:
            restored = mock.Mock()
            services.return_value.start.side_effect = [
                RuntimeError("new server crashed"),
                restored,
            ]
            with self.assertRaisesRegex(RuntimeError, "new server crashed"):
                supervisor.promote(Path("/new"), "b" * 40, "slot-a")
        old_game.stop.assert_called_once()
        self.assertIs(supervisor.game, restored)
        self.assertEqual(supervisor.sha, old_sha)


class PrivateClientDirTests(unittest.TestCase):
    def test_resolves_to_main_checkout_client(self):
        result = mock.Mock(stdout="D:/main/.git\n")
        with mock.patch.object(deploy.subprocess, "run", return_value=result):
            self.assertEqual(
                deploy.private_client_dir(Path("D:/main/.autodeploy/slot-a")),
                Path("D:/main/client"),
            )

    def test_falls_back_to_own_client_dir_without_git(self):
        with mock.patch.object(deploy.subprocess, "run", side_effect=OSError):
            self.assertEqual(
                deploy.private_client_dir(Path("/repo")), Path("/repo") / "client"
            )

    def test_funnel_argv_when_tailscale_has_a_stable_name(self):
        with (
            mock.patch.object(deploy, "tailscale_exe", return_value=r"C:\Tailscale\tailscale.exe"),
            mock.patch.object(deploy, "tailscale_has_dns", return_value=True),
            mock.patch.dict(deploy.os.environ, {"TRICKCAL_TUNNEL_MODE": ""}, clear=False),
        ):
            self.assertEqual(
                deploy.tunnel_argv(),
                [r"C:\Tailscale\tailscale.exe", "funnel", "--bg", "--yes", "5173"],
            )

    def test_quick_tunnel_when_mode_is_quick(self):
        with (
            mock.patch.object(deploy.shutil, "which", return_value="cloudflared"),
            mock.patch.dict(deploy.os.environ, {"TRICKCAL_TUNNEL_MODE": "quick"}),
        ):
            self.assertEqual(
                deploy.tunnel_argv(),
                ["cloudflared", "tunnel", "--url", "http://localhost:5173"],
            )

    def test_game_start_exports_private_dir_and_tunnel(self):
        services = deploy.GameServices(Path("/slot"))
        with (
            mock.patch.dict(deploy.os.environ, {}, clear=False),
            mock.patch.object(deploy, "private_client_dir", return_value=Path("/main/client")),
            mock.patch.object(deploy.shutil, "which", return_value=None),
        ):
            with self.assertRaises(RuntimeError):
                services.start()
            self.assertEqual(deploy.os.environ["TUNNEL"], "1")
            self.assertEqual(
                deploy.os.environ["TRICKCAL_PRIVATE_CLIENT_DIR"], str(Path("/main/client"))
            )


if __name__ == "__main__":
    unittest.main()
