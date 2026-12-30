use vonk_core::{
    audio::{Emitter, Listener, Sample, StereoMixer},
    environment::{Environment, Weather},
    math::{Point3, Vector3},
    physics::{Body3, Collider3, step3},
    terrain::HeightMap,
    water::{Buoy, Water},
};

type LabResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Debug, PartialEq)]
pub(crate) struct Coast {
    pub sky: [f32; 3],
    pub wind: f32,
    pub rain: f32,
    pub wetness: f32,
    pub shore: Option<f64>,
    pub buoy: Buoy,
}

pub(crate) fn coast(seed: u64, ticks: u64) -> LabResult<Coast> {
    Tide::new(seed)?.advance(ticks)
}

pub(crate) struct Tide {
    pub seed: u64,
    pub tick: u64,
    sky: Environment,
    water: Water,
    buoy: Buoy,
    wetness: f32,
    wind: f32,
}

impl Tide {
    pub fn new(seed: u64) -> LabResult<Self> {
        let mut sky = Environment::new(3600).ok_or("invalid day")?;
        sky.advance(seed % 3600);
        let bed = HeightMap::new(9, 7, (0..63).map(|i| ((i % 9) as f32 - 7.) * 0.4).collect())?;
        Ok(Self {
            seed,
            tick: 0,
            sky,
            water: Water::new(bed, 0.)?,
            buoy: Buoy {
                center: [4, 3],
                bottom: -0.5,
                velocity: 0.,
                area: 1.,
                height: 1.,
                mass: 500.,
            },
            wetness: 0.,
            wind: 0.,
        })
    }

    pub fn advance(&mut self, ticks: u64) -> LabResult<Coast> {
        if ticks > 3600 {
            return Err("coast replay supports up to 3600 ticks".into());
        }
        if ticks < self.tick {
            *self = Self::new(self.seed)?;
        }
        let (sky, water, buoy) = (&mut self.sky, &mut self.water, &mut self.buoy);
        let (mut wetness, mut wind, seed) = (self.wetness, self.wind, self.seed);
        for tick in self.tick..ticks {
            let rain = weather_step(sky, tick, &mut wetness);
            wind = (0.25 + rain) * ((seed % 360) as f32 + tick as f32 * 0.04).sin();
            if tick % 12 == 0 {
                water.disturb(2, 3, f64::from(wind * 0.04 + rain * 0.02))?;
            }
            water.step_coupled(std::slice::from_mut(buoy), 1000.)?;
        }
        self.tick = ticks;
        self.wetness = wetness;
        self.wind = wind;
        Ok(Coast {
            sky: sky.sample().sky,
            wind,
            rain: sky.sample().rain,
            wetness,
            shore: water.surface(6.9, 3.),
            buoy: *buoy,
        })
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct Stop {
    pub distance: f32,
    pub lateral: f32,
    pub suspension_travel: f32,
}

fn weather_step(sky: &mut Environment, tick: u64, wetness: &mut f32) -> f32 {
    match tick % 360 {
        0 => sky.transition(Weather::Storm, 90),
        180 => sky.transition(Weather::Clear, 90),
        _ => {}
    }
    sky.advance(1);
    let rain = sky.sample().rain;
    *wetness = (*wetness + (rain * 2. - 1.) / 90.).clamp(0., 1.);
    rain
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Drive {
    pub distance: f32,
    pub speed: f32,
    pub lane: f32,
    pub steer: f32,
    pub brake: bool,
}

impl Drive {
    pub fn step(&mut self, tick: u64) {
        static SURFACE: std::sync::OnceLock<Vec<f32>> = std::sync::OnceLock::new();
        let surface = SURFACE.get_or_init(|| {
            let mut sky = Environment::new(3600).unwrap();
            let mut wetness = 0.;
            (0..3600)
                .map(|t| {
                    let value = wetness;
                    weather_step(&mut sky, t, &mut wetness);
                    value
                })
                .collect()
        });
        let grip = 1. - 0.5 * surface[(tick % 3600) as usize];
        let acceleration = if self.brake { -9.81 * grip } else { 5. };
        self.speed = (self.speed + acceleration / 60.).clamp(0., 10.);
        self.distance += self.speed / 60.;
        self.lane = (self.lane + self.steer * self.speed * grip / 60.).clamp(-1.1, 1.1);
    }
}

pub(crate) fn brake(wetness: f32) -> LabResult<Stop> {
    replay(wetness, |_, _| {})
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Wheels {
    pub steer: f32,
    pub lift: f32,
    pub roll: f32,
}

pub(crate) fn wheel_track(wetness: f32) -> LabResult<Vec<Wheels>> {
    let mut track = Vec::new();
    replay(wetness, |tick, wheels| {
        if tick % 2 == 0 {
            track.push(wheels);
        }
    })?;
    Ok(track)
}

fn replay(wetness: f32, mut sample: impl FnMut(u32, Wheels)) -> LabResult<Stop> {
    const DT: f32 = 1. / 120.;
    let mut body = Body3::new(
        Point3::new(0., 0.55, 0.),
        Collider3::Box(Vector3::new(0.9, 0.3, 2.)),
        1200.,
    );
    let grip = 1. - 0.5 * wetness.clamp(0., 1.);
    let mut distance = 0.;
    let mut travel = 0_f32;
    let mut heading = 0_f32;
    let mut speed = 0_f32;
    let mut roll = 0.;
    for tick in 0..1200 {
        let road = if (110..140).contains(&tick) { 0.08 } else { 0. };
        let displacement = 0.55 + road - body.position.y;
        travel = travel.max(displacement.abs());
        let support = (9.81 + 145. * displacement - 18. * body.velocity.y).max(0.);
        body.force = Vector3::Y * (support * body.mass);
        let braking = tick >= 360;
        let acceleration = if braking { -grip * support } else { 5. };
        speed = (speed + acceleration * DT).max(0.);
        let steer = if (200..300).contains(&tick) {
            0.06_f32
        } else {
            0.
        };
        heading += speed * steer.tan() / 2.7 * DT;
        roll += speed * DT / 0.32;
        sample(
            tick,
            Wheels {
                steer,
                lift: displacement,
                roll,
            },
        );
        body.velocity.x = heading.sin() * speed;
        body.velocity.z = -heading.cos() * speed;
        step3(
            std::slice::from_mut(&mut body),
            Vector3::new(0., -9.81, 0.),
            DT,
        )?;
        if braking {
            distance += speed * DT;
            if speed <= 0. {
                return Ok(Stop {
                    distance,
                    lateral: body.position.x,
                    suspension_travel: travel,
                });
            }
        }
    }
    Err("failed to stop within replay window".into())
}

pub(crate) fn sound(coast: &Coast, listener_x: f32, seed: u64) -> LabResult<Vec<[f32; 2]>> {
    mix(coast, listener_x, seed, true)
}

pub(crate) fn mix(
    coast: &Coast,
    listener_x: f32,
    seed: u64,
    hit: bool,
) -> LabResult<Vec<[f32; 2]>> {
    let mut mixer = StereoMixer::new(2, 2);
    if !mixer.set_listener(Listener {
        position: [listener_x, 0., 0.],
        right: [1., 0., 0.],
    }) {
        return Err("invalid listener".into());
    }
    let mut state = seed;
    let rain = Sample::new(
        (0..24000)
            .map(|_| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
                let noise = (state >> 40) as f32 / 8388608. - 1.;
                [noise * coast.rain * 0.06; 2]
            })
            .collect(),
    )
    .ok_or("invalid rain sample")?;
    let impact = Sample::new(
        (0..7200)
            .map(|i| {
                let t = i as f32 / 48000.;
                [if hit {
                    0.6 * (t * 650.).sin() * (-32. * t).exp()
                } else {
                    0.
                }; 2]
            })
            .collect(),
    )
    .ok_or("invalid impact sample")?;
    for (sample, bus, x) in [(&rain, 0, coast.wind), (&impact, 1, 0.)] {
        mixer
            .play(
                sample,
                bus,
                Some(Emitter {
                    position: [x, 0., -1.],
                    reference: 1.,
                }),
            )
            .ok_or("voice unavailable")?;
    }
    let mut frames = vec![[0.; 2]; 24000];
    mixer.render(&mut frames)?;
    Ok(frames)
}
