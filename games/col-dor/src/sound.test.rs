#[allow(dead_code)]
#[path = "race.rs"]
mod race;
#[path = "sound.rs"]
mod sound;

use race::Race;
use sound::Roadside;
use vonk_core::audio::SAMPLE_RATE;

#[test]
fn race_highlights_have_headroom() -> std::io::Result<()> {
    let mut race = Race::new(72);
    let mut sound = Roadside::default();
    sound.start();
    let mut block = [0.; 960];
    let mut frames = Vec::with_capacity(1200 * block.len());
    for tick in 0..1200 {
        let rider = &mut race.riders[0];
        race.stage = usize::from((500..750).contains(&tick));
        rider.speed = if tick < 300 { 10. } else { 14. };
        rider.d = match tick {
            0..300 => tick as f32 * 0.2,
            300..500 => 430. + (tick - 300) as f32 * 0.28,
            500..750 => 1030. + (tick - 500) as f32 * 0.28,
            _ => 1530. + (tick - 750) as f32 * 0.28,
        };
        rider.watts = match tick {
            300..500 => 0.,
            750.. => 810.,
            _ => 290.,
        };
        rider.cadence = if rider.watts > 0. { 96. } else { 0. };
        if tick == 1000 {
            rider.finish = 1000;
            sound.finish();
        }
        sound.render(&race, &mut block);
        assert!(block.iter().all(|v| v.is_finite() && v.abs() < 0.95));
        frames.extend(block.map(|s| [s, s]));
    }
    if let Some(path) = std::env::var_os("COL_DOR_AUDIO_PREVIEW") {
        let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
        vonk_core::audio::write_wav(&mut file, &frames)?;
        std::io::Write::flush(&mut file)?;
    }
    Ok(())
}

fn energy(race: &Race) -> f32 {
    let mut pcm = vec![0.; SAMPLE_RATE as usize];
    Roadside::default().render(race, &mut pcm);
    assert!(pcm.iter().all(|v| v.is_finite() && v.abs() < 1.));
    pcm.iter().map(|v| v * v).sum()
}

#[test]
fn weather_shelter_surface_and_finish_change_the_mix() {
    let mut race = Race::new(72);
    race.stage = 1;
    let rider = &mut race.riders[0];
    rider.d = 300.;
    rider.watts = 300.;
    rider.cadence = 85.;
    let dry = energy(&race);
    assert!(dry > 1.);
    race.riders[0].draft = 0.38;
    assert!(energy(&race) < dry);
    race.riders[0].draft = 0.;
    race.riders[0].x = 3.2;
    assert!(energy(&race) > dry);
    race.riders[0].x = 0.;
    race.riders[0].d = 1050.;
    assert!(energy(&race) > dry);
    race.riders[0].d = 1995.;
    assert!(energy(&race) > dry * 2.);
}

#[test]
fn arbitrary_audio_blocks_match_and_finish_applause_fades_to_silence() {
    let mut race = Race::new(72);
    let mut sound = Roadside::default();
    sound.start();
    let mut whole = vec![0.; 48_001];
    sound.render(&race, &mut whole);
    let mut split = vec![0.; whole.len()];
    let mut other = Roadside::default();
    other.start();
    other.render(&race, &mut []);
    for block in split.chunks_mut(317) {
        other.render(&race, block);
    }
    assert_eq!(whole, split);
    race.riders[0].finish = 1;
    sound.finish();
    let mut ending = vec![f32::NAN; 4 * SAMPLE_RATE as usize + 100];
    sound.render(&race, &mut ending);
    assert!(ending[..48000].iter().any(|s| s.abs() > 0.05));
    assert!(ending[192000..].iter().all(|&s| s == 0.));
}
