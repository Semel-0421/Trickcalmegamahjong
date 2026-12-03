import type { Yaku } from "../../protocol/Yaku";
import { yakuName } from "../../overlay/winScreen";

export type YakuGroup = "1판" | "2판" | "3판" | "6판" | "역만" | "더블 역만" | "로컬 역만" | "트릭컬 오리지널";

export const YAKU_GROUPS: YakuGroup[] = ["1판", "2판", "3판", "6판", "역만", "더블 역만", "로컬 역만", "트릭컬 오리지널"];

export interface YakuInfo {
  group: YakuGroup;
  /** Han when closed (menzen). Mirrors `han()` in engine/src/yaku/mod.rs. */
  closed: number;
  /** Han when open, or null when the yaku only exists in a closed hand. */
  open: number | null;
  condition: string;
}

const e = (group: YakuGroup, closed: number, open: number | null, condition: string): YakuInfo =>
  ({ group, closed, open, condition });

export const yakuList: Record<Yaku, YakuInfo> = {
  Riichi: e("1판", 1, null, "멘젠으로 텐파이를 선언합니다."),
  DoubleRiichi: e("2판", 2, null, "첫 쯔모 전에 리치를 선언합니다."),
  Ippatsu: e("1판", 1, null, "리치 후 한 바퀴 안에, 후로 없이 화료합니다."),
  MenzenTsumo: e("1판", 1, null, "멘젠으로 쯔모 화료합니다."),
  Haitei: e("1판", 1, 1, "마지막 패를 쯔모로 화료합니다."),
  Houtei: e("1판", 1, 1, "마지막 버림패로 론 화료합니다."),
  Rinshan: e("1판", 1, 1, "깡 후 보충패로 화료합니다."),
  Chankan: e("1판", 1, 1, "다른 사람의 가깡 패로 론 화료합니다."),
  Pinfu: e("1판", 1, null, "멘젠, 슌쯔 4개와 비역패 머리, 양면 대기입니다."),
  Tanyao: e("1판", 1, 1, "2~8 숫자패만으로 이루어집니다."),
  Iipeikou: e("1판", 1, null, "멘젠, 같은 슌쯔 2개가 있습니다."),
  YakuhaiSeatWind: e("1판", 1, 1, "자기 자풍 패의 커쯔(깡 포함)가 있습니다."),
  YakuhaiRoundWind: e("1판", 1, 1, "장풍 패의 커쯔(깡 포함)가 있습니다."),
  Haku: e("1판", 1, 1, "백 커쯔(깡 포함)가 있습니다."),
  Hatsu: e("1판", 1, 1, "발 커쯔(깡 포함)가 있습니다."),
  Chun: e("1판", 1, 1, "중 커쯔(깡 포함)가 있습니다."),
  Chiitoitsu: e("2판", 2, null, "서로 다른 또이츠 7개로 화료합니다."),
  SanshokuDoujun: e("2판", 2, 1, "만·통·삭에 같은 숫자의 슌쯔가 있습니다."),
  Ittsu: e("2판", 2, 1, "한 가지 수패로 123·456·789 슌쯔가 있습니다."),
  Chanta: e("2판", 2, 1, "모든 몸통과 머리에 요구패가 있고, 자패와 슌쯔가 있습니다."),
  SanshokuDoukou: e("2판", 2, 2, "만·통·삭에 같은 숫자의 커쯔가 있습니다."),
  Sanankou: e("2판", 2, 2, "안커(숨은 커쯔) 3개가 있습니다."),
  Sankantsu: e("2판", 2, 2, "깡 3개가 있습니다."),
  Toitoi: e("2판", 2, 2, "몸통 4개가 모두 커쯔(깡)입니다."),
  Shousangen: e("2판", 2, 2, "삼원패 중 2개는 커쯔, 1개는 머리입니다."),
  Honroutou: e("2판", 2, 2, "요구패(1·9·자패)만으로 이루어지고 자패와 1·9가 모두 있습니다."),
  Honitsu: e("3판", 3, 2, "한 가지 수패와 자패만 사용합니다."),
  Junchan: e("3판", 3, 2, "모든 몸통과 머리에 1·9가 있고 슌쯔가 있습니다. 자패는 없습니다."),
  Ryanpeikou: e("3판", 3, null, "멘젠, 이페코가 2쌍 있습니다."),
  Chinitsu: e("6판", 6, 5, "한 가지 수패만 사용합니다."),
  Kokushi: e("역만", 13, null, "13가지 요구패를 하나씩 모으고 그중 하나를 머리로 합니다."),
  Kokushi13: e("더블 역만", 26, null, "국사무쌍을 13면 대기로 화료합니다."),
  Suuankou: e("역만", 13, null, "안커 4개를 만듭니다."),
  SuuankouTanki: e("더블 역만", 26, null, "스안커를 단기 대기로 화료합니다."),
  Daisangen: e("역만", 13, 13, "백·발·중 커쯔(깡)를 모두 만듭니다."),
  Shousuushii: e("역만", 13, 13, "풍패 3개는 커쯔, 1개는 머리입니다."),
  Daisuushii: e("더블 역만", 26, 26, "풍패 4개를 모두 커쯔(깡)로 만듭니다."),
  Tsuuiisou: e("역만", 13, 13, "자패만으로 이루어집니다."),
  Chinroutou: e("역만", 13, 13, "1·9 수패만으로 이루어집니다."),
  Ryuuiisou: e("역만", 13, 13, "삭수 2·3·4·6·8과 발만으로 이루어지며 발이 포함됩니다."),
  JunseiRyuuiisou: e("더블 역만", 26, 26, "발 없이 삭수 2·3·4·6·8만으로 화료합니다."),
  Chuuren: e("역만", 13, null, "멘젠, 한 가지 수패로 1112345678999 + 아무 패 1장 형태입니다."),
  JunseiChuuren: e("더블 역만", 26, null, "구련보등을 9면 대기로 화료합니다."),
  Suukantsu: e("역만", 13, 13, "깡 4개를 만듭니다."),
  Tenhou: e("역만", 13, null, "친이 첫 쯔모로 화료합니다."),
  Chiihou: e("역만", 13, null, "자가 첫 쯔모로 화료합니다. 그 전에 후로가 없어야 합니다."),
  Renhou: e("로컬 역만", 13, null, "인화. 자가 자기 첫 쯔모 전에 론으로 화료합니다."),
  SekijouSannen: e("로컬 역만", 13, null, "석상삼년. 더블 리치로 해저로월 또는 하저로어 화료합니다."),
  Daisharin: e("로컬 역만", 13, null, "대차륜. 통수 22 33 44 55 66 77 88의 치또이츠입니다."),
  Daichikurin: e("로컬 역만", 13, null, "대죽림. 삭수 22 33 44 55 66 77 88의 치또이츠입니다."),
  Daisuurin: e("로컬 역만", 13, null, "대수린. 만수 22 33 44 55 66 77 88의 치또이츠입니다."),
  Benikujaku: e("로컬 역만", 13, 13, "홍공작. 삭수 1·5·7·9와 중만으로 이루어집니다."),
  Hyakumangoku: e("로컬 역만", 13, 13, "백만석. 만수만 사용하고 숫자의 합이 100 이상입니다."),
  Kinmonkyou: e("로컬 역만", 13, null, "금문교. 멘젠, 한 가지 수패로 123·345·567·789 슌쯔 4개를 만듭니다."),
  Suurenkou: e("로컬 역만", 13, 13, "사연각. 한 가지 수패로 연속된 숫자의 커쯔 4개를 만듭니다."),
  Kokuiisou: e("로컬 역만", 13, 13, "흑일색. 통수 2·4·8과 풍패만으로 이루어집니다."),
  Daichisei: e("로컬 역만", 26, null, "대칠성(★ 더블). 자패 또이츠 7개의 치또이츠입니다."),
  SevenSisters: e("트릭컬 오리지널", 13, null, "일곱 자매. 치또이츠로 또이츠 숫자가 1~7을 하나씩 모두 포함합니다(종류 무관)."),
  WorldTreeEldr: e("트릭컬 오리지널", 26, 26, "세계수 엘드르(더블 역만). 삭수 123·456·789, 발 커쯔, 삭수 머리입니다."),
  Bolttagu: e("트릭컬 오리지널", 13, 13, "볼따구. 통수 커쯔(깡 포함) 4개와 통수 머리입니다."),
  CultLeaderAdvent: e("트릭컬 오리지널", 6, 5, "교주님 강림. 자패·만수·통수·삭수 커쯔 하나씩과 자패 머리입니다."),
};

export function openHanLabel(info: YakuInfo): string {
  return info.open === null ? "멘젠 한정" : `${info.open}판`;
}

export { yakuName };

export const YAKU_NOTE = "가산판(능력·본장)은 역이 아닙니다. 역이 1판 이상 있어야 화료할 수 있고, 헤아림 역만은 없습니다. 역만은 13판, 더블 역만은 26판입니다.";
