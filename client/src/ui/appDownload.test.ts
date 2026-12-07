import { afterEach, describe, expect, it, vi } from "vitest";
import { setAccount } from "../account";
import type { AvailableDownloadMeta } from "../appEnv";
import { closeAppDownloadDialog, openAppDownloadDialog } from "./appDownload";
import { closeOptions, openOptions } from "./options";

const SAMPLE_META: AvailableDownloadMeta = {
  available: true,
  filename: "trickcal-mahjong.apk",
  download_url: "/download/trickcal-mahjong.apk",
  version_code: 6,
  version_name: "0.1.11-alpha",
  size_bytes: 8_388_608,
  sha256: "deadbeef",
  built_at: "2026-12-07T10:00:00Z",
  min_sdk: 26,
  guest_only: true,
};

afterEach(() => {
  closeAppDownloadDialog();
  closeOptions();
  setAccount(null);
  document.body.replaceChildren();
  vi.unstubAllGlobals();
});

describe("openAppDownloadDialog", () => {
  it("renders version, size, guest-only notice, 3 install steps, and download link; falls back when version_name is null", () => {
    const opener = document.createElement("button");
    document.body.append(opener);
    const dialog = openAppDownloadDialog(SAMPLE_META, opener);

    expect(dialog.parentElement).toBe(document.body);
    expect(dialog.querySelector("h2")?.textContent).toBe("안드로이드 앱 다운로드");
    expect(dialog.querySelector(".app-download-meta")?.textContent).toBe(
      "버전 0.1.11-alpha · 8.0 MB · Android 8.0 이상",
    );
    expect(dialog.querySelector(".app-download-notice")?.textContent).toContain(
      "안내: 앱에서도 Google·카카오로 로그인하면 웹과 같은 계정으로 랭크·재화·전적을 이어서 이용할 수 있습니다.",
    );
    expect(dialog.querySelector(".app-download-notice")?.textContent).not.toContain("손님 대국 전용");
    expect(dialog.querySelector(".app-download-account-warn")).toBeNull();
    expect(dialog.querySelectorAll(".app-download-steps li")).toHaveLength(3);
    expect(dialog.querySelector(".app-download-tip")?.textContent).toBe(
      "카카오톡 등 인앱 브라우저에서 다운로드가 시작되지 않으면 Chrome 등 기본 브라우저로 열어 주세요.",
    );

    const link = dialog.querySelector<HTMLAnchorElement>("[data-apk-download]")!;
    expect(link.getAttribute("href")).toBe("/download/trickcal-mahjong.apk");
    expect(link.getAttribute("download")).toBe("trickcal-mahjong.apk");
    expect(link.textContent).toBe("APK 다운로드");

    closeAppDownloadDialog();

    const manualDialog = openAppDownloadDialog({ ...SAMPLE_META, version_name: null }, opener);
    expect(manualDialog.querySelector(".app-download-meta")?.textContent).toBe(
      "버전 수동 배포 · 8.0 MB · Android 8.0 이상",
    );
  });

  it("shows the iOS notice and no account-continuity warning when logged in", () => {
    setAccount({ nickname: "마작왕", stats: { games: 3, firsts: 1, rank_sum: 6 } });
    vi.stubGlobal("navigator", {
      userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X) AppleWebKit/605.1.15",
      maxTouchPoints: 5,
    });

    const dialog = openAppDownloadDialog(SAMPLE_META);
    expect(dialog.querySelector(".app-download-account-warn")).toBeNull();
    expect(dialog.querySelector(".app-download-ios-warn")?.textContent).toBe(
      "안드로이드 기기 전용 APK 파일입니다.",
    );
  });

  it("stops Escape propagation so closing the guide modal leaves options-dialog open and restores focus", () => {
    const optionsDialog = openOptions();
    const opener = document.createElement("button");
    optionsDialog.append(opener);
    opener.focus();

    const guideDialog = openAppDownloadDialog(SAMPLE_META, opener);
    guideDialog.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true }));

    expect(document.querySelector(".app-download-dialog")).toBeNull();
    expect(document.querySelector("dialog.options-dialog")).toBe(optionsDialog);
    expect(document.activeElement).toBe(opener);
  });
});
