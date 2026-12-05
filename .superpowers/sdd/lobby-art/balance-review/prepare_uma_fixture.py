from pathlib import Path
s=Path('sim/src/lib.rs').read_text(encoding='utf8').split('fn panic_text',1)[0]
s=s.replace('#![forbid(unsafe_code)]','#![allow(dead_code, unused_imports)]')
s=s.replace('fn play(config: &SimConfig, seed: u64) -> Outcome {','pub fn play(config: &SimConfig, seed: u64, lineup: [usize;4]) -> Result<([u8;4],[i128;4]), ErrorKind> {')
s=s.replace('let mut apostles = apostles_for(seed, config.apostle_mode);','''let mut apostles = std::array::from_fn(|s| Some(SeatApostle {
        apostle: engine::ability::v2::PILOT[lineup[s]].to_string(),
        personality: personality_at(seed, s as u8),
    }));''')
start=s.index('        Some(result) => {',s.index('pub fn play('))
end=s.index('        None =>',start)
s=s[:start]+'        Some(result) => Ok((result.ranks, result.final_scores)),\n'+s[end:]
Path('sim/tests/uma_fixture/simulator.rs').write_text(s, encoding='utf8')
