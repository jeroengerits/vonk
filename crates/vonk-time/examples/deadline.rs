use std::error::Error;
use vonk_time::{Clock, FixedStep, Timer};

fn main() -> Result<(), Box<dyn Error>> {
    let mut clock = Clock::default();
    let step_ns = 10_000_000;
    let mut fixed = FixedStep::new(step_ns, 2)?;
    let mut deadline = Timer::once(4 * step_ns)?;
    let origin = 119;

    assert_eq!(fixed.advance(clock.advance(step_ns)?)?, 1);
    assert_eq!(deadline.advance(step_ns), 0);
    let checkpoint = (clock.state(), fixed.state(), deadline.state());
    println!("Saved after tick {}", origin + fixed.state().tick);

    let finish = |mut clock: Clock,
                  mut fixed: FixedStep,
                  mut deadline: Timer|
     -> Result<_, Box<dyn Error>> {
        let mut trace = Vec::new();
        for frame_ns in [3 * step_ns, 0] {
            let previous = origin + fixed.state().tick;
            let count = fixed.advance(clock.advance(frame_ns)?)?;
            for offset in 1..=count {
                let tick = previous + u64::from(offset);
                trace.push((tick, deadline.advance(step_ns)));
            }
        }
        Ok(trace)
    };

    let live = finish(clock, fixed, deadline)?;
    let replay = finish(
        Clock::from_state(checkpoint.0)?,
        FixedStep::from_state(checkpoint.1)?,
        Timer::from_state(checkpoint.2)?,
    )?;
    assert_eq!(live, [(121, 0), (122, 0), (123, 1)]);
    assert_eq!(replay, live);
    for (tick, expirations) in replay {
        println!("Tick {tick}: {expirations} expirations");
    }
    Ok(())
}
