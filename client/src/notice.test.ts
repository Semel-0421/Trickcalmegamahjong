import { expect, test } from "vitest";
import { FAN_NOTICE } from "./notice";

test("fan notice text", () => {
  expect(FAN_NOTICE).toBe(
    "비공식 팬게임입니다. 트릭컬 리바이브와 관련 권리는 에피드게임즈에 있습니다. 이 게임은 무료이며 상업적으로 이용하지 않습니다.",
  );
});
