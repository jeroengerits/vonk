use crate::race::{LENGTH, Race, rain};
use std::f32::consts::TAU;
use vonk_core::audio::SAMPLE_RATE;

const RATE: f32 = SAMPLE_RATE as f32;

#[derive(Default)]
struct Band {
    low: f32,
    band: f32,
}

impl Band {
    fn filter(&mut self, noise: f32, frequency: f32, damping: f32) -> f32 {
        let step = TAU * frequency / RATE;
        self.low += step * self.band;
        self.band += step * (noise - self.low - damping * self.band);
        self.band
    }
}

#[derive(Default)]
pub(crate) struct Roadside {
    seed: u32,
    clock: u32,
    finish_left: u32,
    horn_left: u32,
    gain: f32,
    wind: Band,
    road: Band,
    breath: Band,
    lungs: f32,
    exertion: f32,
    voices: [Band; 3],
    rotor: f32,
    ratchet: f32,
    tick: f32,
    stroke: f32,
    clap: f32,
    bell: f32,
    bell_phase: f32,
    whistle: f32,
    whistle_phase: f32,
    whoop: f32,
    voice_phase: f32,
    drive: f32,
    gravel: f32,
}

fn cycle(phase: &mut f32, hz: f32) -> f32 {
    *phase = (*phase + hz / RATE).fract();
    *phase
}

impl Roadside {
    pub(crate) fn start(&mut self) {
        self.horn_left = SAMPLE_RATE / 2;
    }

    pub(crate) fn finish(&mut self) {
        self.finish_left = SAMPLE_RATE * 4;
        self.bell = 1.;
    }

    fn noise(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 8) as f32 / 8_388_608. - 1.
    }

    fn spectators(&mut self, t: f32, noise: f32) -> f32 {
        let swell = (2.7 * t).sin() + 0.5 * (7.1 * t).sin();
        let roar = self.voices[0].filter(noise, 490. + 55. * swell, 0.46)
            + self.voices[1].filter(noise, 925. + 85. * swell, 0.37)
            + 0.47 * self.voices[2].filter(noise, 1880., 0.54);
        let event = self.noise();
        if event > 0.9978 {
            self.clap = 0.4 + 0.6 * self.noise().abs();
        }
        if event < -0.99992 {
            self.bell = 0.55 + 0.45 * self.noise().abs();
        }
        if event > 0.999984 && self.whistle < 0.02 {
            self.whistle = 1.;
        }
        if event < -0.99995 && self.whoop < 0.01 {
            self.whoop = 1.;
        }
        self.whoop = (self.whoop - 1. / (0.63 * RATE)).max(0.);
        let call = (self.whoop * TAU * 0.5).sin();
        let voice = TAU
            * cycle(
                &mut self.voice_phase,
                338. + 206. * call + 9. * (32. * t).sin(),
            );
        self.clap *= 0.997;
        self.bell *= 0.99985;
        self.whistle *= 0.99990;
        let b = TAU * cycle(&mut self.bell_phase, 78.3);
        let clang = (10. * b).sin() + 0.6 * (b * 27.).sin() + 0.32 * (b * 42.).sin();
        let trill = cycle(
            &mut self.whistle_phase,
            2120. + 510. * self.whistle + 38. * (114. * t).sin(),
        );
        (0.19 + 0.034 * swell) * roar
            + 0.052 * call * (voice.sin() + 0.45 * (2. * voice).sin())
            + 0.27 * self.clap * self.noise()
            + 0.078 * self.bell * clang
            + 0.16 * self.whistle * (1. - self.whistle) * (TAU * trill).sin()
    }

    pub(crate) fn render(&mut self, race: &Race, output: &mut [f32]) {
        let r = race.riders[0];
        let remaining = LENGTH[race.stage] - r.d;
        let crowd = ((58. - r.d) / 32.)
            .max((105. - remaining) / 65.)
            .clamp(0., 1.);
        let wet = rain(race.stage, r.d);
        let speed = (r.speed / 14.).clamp(0., 1.5);
        let pack = race.riders[1..]
            .iter()
            .map(|other| (1. - (other.d - r.d).abs() / 9.).max(0.))
            .sum::<f32>()
            .min(4.)
            / 4.;
        let air = speed * (1. - 1.65 * r.draft);
        let flyby = (r.d - [465., 1120., 920.][race.stage]) / 90.;
        let distance = 1. / (1. + flyby * flyby);
        let effort = (r.watts / 810.).clamp(0., 1.);
        for sample in output {
            if r.finish > 0 && self.finish_left == 0 {
                *sample = 0.;
                continue;
            }
            self.clock = (self.clock + 1) % (SAMPLE_RATE * 60);
            let t = self.clock as f32 / RATE;
            self.gain += (1. - self.gain) * 0.004;
            let noise = self.noise();
            let fans = self.spectators(t, noise);
            if self.finish_left > 0 {
                *sample =
                    (fans * self.gain * 1.35 * (self.finish_left as f32 / (RATE * 2.)).min(1.))
                        .tanh();
                self.finish_left -= 1;
                continue;
            }
            self.drive += (f32::from(r.watts > 0.) - self.drive) * 0.002;
            self.gravel += (f32::from(r.x.abs() > 3.12) - self.gravel) * 0.001;
            let gust = self.noise();
            let grit = self.noise();
            let wind = self.wind.filter(gust, 125. + 95. * air, 0.85);
            let road = self.road.filter(grit, 510. + 820. * speed, 1.2);
            self.exertion += (effort - self.exertion) * 0.000018;
            let breathing = cycle(&mut self.lungs, 0.32 + self.exertion * 0.6);
            let exhale = (TAU * breathing).sin();
            let breath = self.breath.filter(noise, 980. - 320. * exhale, 0.78)
                * self.exertion
                * exhale.abs()
                * (0.21 + 0.08 * exhale);
            let stroke = cycle(&mut self.stroke, r.cadence / 60.);
            let pressure = 0.65 + 0.35 * (2. * TAU * stroke).sin();
            let hz = (1. - self.drive) * r.speed * 15. + self.drive * r.cadence * 0.83;
            let tooth = cycle(&mut self.ratchet, hz);
            if tooth < hz / RATE {
                self.tick = 0.72 + 0.28 * noise;
            }
            self.tick *= 0.983;
            let chain = self.tick
                * (0.24 - 0.15 * self.drive + 0.07 * effort)
                * pressure
                * (noise + 0.55 * (TAU * tooth * 19.).sin());
            let blade = cycle(&mut self.rotor, 24.5 - 1.6 * flyby.clamp(-1., 1.));
            let helicopter = distance
                * (TAU * blade).cos().max(0.).powi(5)
                * (0.107 * (4. * TAU * blade).sin() + 0.17 * wind);
            let tyres = speed
                * (road * (0.13 + 0.12 * wet + 0.18 * self.gravel)
                    + noise * (0.015 + 0.048 * wet + 0.09 * self.gravel + 0.018 * pack));
            let mut mix = tyres
                + air * wind * (0.51 + 0.09 * (3.3 * t).sin())
                + chain
                + breath
                + helicopter
                + crowd * fans
                + wet * 0.045 * self.noise();
            if self.horn_left > 0 {
                let left = self.horn_left as f32 / RATE;
                mix += (left * 8.).min(1.)
                    * 0.095
                    * ((TAU * 372. * left).sin() + (TAU * 469. * left).sin());
                self.horn_left -= 1;
            }
            *sample = (mix * self.gain).tanh();
        }
    }
}
