# Task 8a 진행 보고

## 결정

헌글 파일에는 `一二三四五六七八九`가 없습니다. 에피드 검토 샘플과 같이 비공개 만수는 헌글의 숫자 `1`–`9`와 `만`을 쓰고, 공개 아틀라스는 M PLUS Rounded 1c의 `一二三…`와 `萬`을 유지합니다.

## 작업 상태

- 검토 샘플과 같이 비공개 만수는 헌글의 `1`–`9`와 `만`을 씁니다. 이 폰트 파일에는 `一二三四五六七八九`가 없습니다.
- 통수 2·4·8은 검은 동전, 1·3·5·6·7·9통은 적색 동전을 포함합니다. 삭수 2·3·4·6·8은 초록만, 1·5·7·9삭은 적색 줄기를 포함합니다. 공개·비공개 아틀라스를 다시 그렸습니다.
- 개발 서버는 `assets-private/tiles/atlas.png`가 있으면 그 파일을, 없으면 `client/public/tiles/atlas.png`를 패면에 올립니다. 이미지가 없으면 기존 절차적 아틀라스를 유지합니다.
- 공개 아틀라스 초안을 만들었습니다. 128×172px 셀 38개를 8열로 배치했습니다. 금화, 엘리프 줄기와 묶음, 원소 풍패, 각설탕, 세계수 새싹, 교단 인장을 코드로 새로 그렸습니다.
- 참조 세트는 저장소 외부의 임시 폴더에 내려받아 통수와 삭수의 배열을 확인했습니다. [FluffyStuff 참조 세트와 CC0 선언](https://github.com/FluffyStuff/riichi-mahjong-tiles/blob/master/LICENSE.md)
- 공개판에는 M PLUS Rounded 1c ExtraBold를 사용했습니다. Google Fonts 메타데이터와 TTF 내부 라이선스 레코드에서 SIL Open Font License 1.1을 확인했고, 공개판의 한자 14자가 모두 매핑되어 있습니다. [Google Fonts 메타데이터](https://github.com/google/fonts/blob/main/ofl/mplusrounded1c/METADATA.pb)
- `python -m unittest discover -s tools/tiles` 테스트 2개가 통과했습니다. 셀 수와 크기, 빈 칸 두 개, 각 셀 이미지의 고유성을 확인했습니다.
- 디자인 결정이 필요한 지점에서 중단했습니다. 3D 로더 변경, 48px 가독성 확인, 인게임 스크린샷, 요청된 npm 검증 세 가지와 커밋은 남아 있습니다.

## 공개 아틀라스 초안

![공개 아틀라스 초안](../../../client/public/tiles/atlas.png)
