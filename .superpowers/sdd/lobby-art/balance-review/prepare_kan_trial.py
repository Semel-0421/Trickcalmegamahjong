from pathlib import Path
root=Path('.superpowers/sdd/lobby-art/scratch')
s=Path('sim/src/lib.rs').read_text(encoding='utf8').split('fn panic_text',1)[0]
s=s.replace('mod stats;', '#[path = "../../../../sim/src/stats.rs"] mod stats;')
s=s.replace('#![forbid(unsafe_code)]','#![allow(dead_code, unused_imports)]')
s=s.replace('fn play(config: &SimConfig, seed: u64) -> Outcome {', 'pub fn play(config: &SimConfig, seed: u64, trial: bool) -> Result<[usize; 11], ErrorKind> {')
s=s.replace('    let mut actions = 0u32;', '    let mut tally = [0usize; 11];\n    tally[0] = 1;\n    let mut latest = None;\n    let mut actions = 0u32;')
s=s.replace('        let events = game\n', '''        let action = if trial { super::policy::choose(&view, action, latest) } else { action };
        if matches!(action, engine::action::Action::Kakan(_)) { tally[10] += 1; }
        let events = game
''')
s=s.replace('        stats.record(&game.start_next_round());','''        use engine::{event::Event, hand::Meld, yaku::Yaku};
        for event in &events {
            match event {
                Event::Discarded { tile, face_down, .. } => latest = if *face_down == Some(true) { None } else { Some(*tile) },
                Event::Disguised { .. } => latest = None,
                Event::Called { meld, .. } => match meld {
                    Meld::Ankan { .. } => tally[2] += 1,
                    Meld::Kakan { .. } => tally[3] += 1,
                    Meld::Daiminkan { .. } => tally[4] += 1,
                    _ => (),
                },
                Event::Win { result, .. } => {
                    tally[1] += 1;
                    for (i, yaku) in [Yaku::Rinshan, Yaku::Chankan, Yaku::Sankantsu, Yaku::Suukantsu].iter().enumerate() {
                        tally[5+i] += usize::from(result.yaku.iter().any(|(y, _)| y == yaku));
                    }
                }
                _ => (),
            }
        }
        let next = game.start_next_round();
        if next.iter().any(|event| matches!(event, Event::Dealt { .. })) {
            tally[0] += 1;
            latest = None;
        }
        stats.record(&next);''')
a=s.index('        Some(result) => {',s.index('pub fn play('))
b=s.index('        None =>',a)
s=s[:a]+'        Some(_) => Ok(tally),\n'+s[b:]
(root/'kan_trial_simulator.rs').write_text(s,encoding='utf8')
