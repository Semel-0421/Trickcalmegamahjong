//! Representative apostles. Each file returns typed effects; the round applies them.

mod aila;
mod aishia;
mod alette;
mod alice;
mod amelia;
mod aragnia;
mod arco;
mod asana;
mod aurora;
mod bana;
mod belita;
mod beni;
mod beru;
mod bigwood;
mod blanche;
mod butter;
mod cache;
mod chopi;
mod cui;
mod daya;
mod daya_pureshine;
mod delia;
mod diana;
mod dudu;
mod elena;
mod epica;
mod erpin;
mod eshur;
mod eshur_mado;
mod festa;
mod gabia;
mod haidi;
mod hailey;
mod hilde;
mod ide;
mod ide_rehab;
mod ifrit;
mod inkl;
mod kanna;
mod kanta;
mod karen;
mod kidian;
mod kisha;
mod komi;
mod komi_swimsuit;
mod lim;
mod maestro;
mod mago;
mod makasha;
mod marie;
mod mayo;
mod mejong;
mod meluna;
mod mings;
mod miro;
mod mute;
mod naia;
mod ner;
mod neti;
mod nicole;
mod orr;
mod patra;
mod picora;
mod polang;
mod rage;
mod raika;
mod rebi;
mod rete;
mod ricotta;
mod rion;
mod ritz;
mod rone;
mod rone_mayor;
mod roni;
mod rud;
mod rupo;
mod sari;
mod shasha;
mod sherum;
mod shupang;
mod sila;
mod snoki;
mod sparat;
mod sylph;
mod syst;
mod taida;
mod varie;
mod velvet;
mod vivi;
mod yomi;
mod yumimi;

use super::hooks::Ability;

pub(super) fn by_name(name: &str) -> Option<&'static dyn Ability> {
    match name {
        "벨리타" => Some(belita::BELITA),
        "다야(퓨어샤인)" => Some(daya_pureshine::DAYA_PURESHINE),
        "에피카" => Some(epica::EPICA),
        "이드" => Some(ide::IDE),
        "칸나" => Some(kanna::KANNA),
        "코미" => Some(komi::KOMI),
        "라이카" => Some(raika::RAIKA),
        "레테" => Some(rete::RETE),
        "슈팡" => Some(shupang::SHUPANG),
        "요미" => Some(yomi::YOMI),
        "리코타" => Some(ricotta::RICOTTA),
        "에슈르" => Some(eshur::ESHUR),
        "폴랑" => Some(polang::POLANG),
        "칸타" => Some(kanta::KANTA),
        "파트라" => Some(patra::PATRA),
        "큐이" => Some(cui::CUI),
        "루포" => Some(rupo::RUPO),
        "디아나" => Some(diana::DIANA),
        "마고" => Some(mago::MAGO),
        "밍스" => Some(mings::MINGS),
        "유미미" => Some(yumimi::YUMIMI),
        "쵸피" => Some(chopi::CHOPI),
        "로네(시장)" => Some(rone_mayor::RONE_MAYOR),
        "캐시" => Some(cache::CACHE),
        "타이다" => Some(taida::TAIDA),
        "레이지" => Some(rage::RAGE),
        "마에스트로 2호" => Some(maestro::MAESTRO),
        "아이시아" => Some(aishia::AISHIA),
        "하이디" => Some(haidi::HAIDI),
        "실라" => Some(sila::SILA),
        "이프리트" => Some(ifrit::IFRIT),
        "니콜" => Some(nicole::NICOLE),
        "잉클" => Some(inkl::INKL),
        "멜루나" => Some(meluna::MELUNA),
        "블랑셰" => Some(blanche::BLANCHE),
        "오로라" => Some(aurora::AURORA),
        "아르코" => Some(arco::ARCO),
        "림" => Some(lim::LIM),
        "베루" => Some(beru::BERU),
        "메죵" => Some(mejong::MEJONG),
        "사리" => Some(sari::SARI),
        "다야" => Some(daya::DAYA),
        "루드" => Some(rud::RUD),
        "실피르" => Some(sylph::SYLPH),
        "리츠" => Some(ritz::RITZ),
        "네티" => Some(neti::NETI),
        "셰럼" => Some(sherum::SHERUM),
        "벨벳" => Some(velvet::VELVET),
        "아사나" => Some(asana::ASANA),
        "피코라" => Some(picora::PICORA),
        "레비" => Some(rebi::REBI),
        "스노키" => Some(snoki::SNOKI),
        "리온" => Some(rion::RION),
        "에르핀" => Some(erpin::ERPIN),
        "스패럿" => Some(sparat::SPARAT),
        "마카샤" => Some(makasha::MAKASHA),
        "키디언" => Some(kidian::KIDIAN),
        "키샤" => Some(kisha::KISHA),
        "마리" => Some(marie::MARIE),
        "엘레나" => Some(elena::ELENA),
        "에슈르(마도)" => Some(eshur_mado::ESHUR_MADO),
        "힐데" => Some(hilde::HILDE),
        "헤일리" => Some(hailey::HAILEY),
        "나이아" => Some(naia::NAIA),
        "버터" => Some(butter::BUTTER),
        "아멜리아" => Some(amelia::AMELIA),
        "베니" => Some(beni::BENI),
        "바나" => Some(bana::BANA),
        "로네" => Some(rone::RONE),
        "알레트" => Some(alette::ALETTE),
        "오르" => Some(orr::ORR),
        "가비아" => Some(gabia::GABIA),
        "빅우드" => Some(bigwood::BIGWOOD),
        "두두" => Some(dudu::DUDU),
        "아라그니아" => Some(aragnia::ARAGNIA),
        "로니" => Some(roni::RONI),
        "뮤트" => Some(mute::MUTE),
        "코미(수영복)" => Some(komi_swimsuit::KOMI_SWIMSUIT),
        "델리아" => Some(delia::DELIA),
        "네르" => Some(ner::NER),
        "샤샤" => Some(shasha::SHASHA),
        "비비" => Some(vivi::VIVI),
        "페스타" => Some(festa::FESTA),
        "바리에" => Some(varie::VARIE),
        "마요" => Some(mayo::MAYO),
        "카렌" => Some(karen::KAREN),
        "미로" => Some(miro::MIRO),
        "이드(재활)" => Some(ide_rehab::IDE_REHAB),
        "아일라" => Some(aila::AILA),
        "앨리스" => Some(alice::ALICE),
        "시스트" => Some(syst::SYST),
        _ => None,
    }
}
