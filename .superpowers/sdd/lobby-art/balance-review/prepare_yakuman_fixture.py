from pathlib import Path
s=Path('sim/src/lib.rs').read_text(encoding='utf8').split('fn panic_text',1)[0]
s=s.replace('#![forbid(unsafe_code)]','#![allow(dead_code, unused_imports)]')
s=s.replace('fn play(config: &SimConfig, seed: u64) -> Outcome {','pub fn play(config: &SimConfig, seed: u64, _: [u8;4]) -> Result<([u8;4], u32, Vec<(Vec<(String,u32)>,u32,bool)>), ErrorKind> {')
s=s.replace('    let mut actions = 0u32;','    let mut wins = Vec::new();\n    let mut rounds = 1u32;\n    let mut actions = 0u32;')
s=s.replace('        stats.record(&game.start_next_round());','''        for event in &events {
            if let engine::event::Event::Win { result, from, .. } = event {
                wins.push((result.yaku.iter().map(|(y, han)| (format!("{y:?}"),*han)).collect(),result.han,from.is_none()));
            }
        }
        let next = game.start_next_round();
        rounds += next.iter().filter(|event| matches!(event, engine::event::Event::Dealt { .. })).count() as u32;
        stats.record(&next);''')
a=s.index('        Some(result) => {',s.index('pub fn play('))
b=s.index('        None =>',a)
s=s[:a]+'        Some(result) => Ok((result.ranks, rounds, wins)),\n'+s[b:]
Path('sim/tests/yakuman_fixture/simulator.rs').write_text(s,encoding='utf8')
