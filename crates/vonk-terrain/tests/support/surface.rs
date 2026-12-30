pub fn ramp_with_peak() -> Vec<f32> {
    let mut samples = Vec::with_capacity(64 * 48);
    for y in 0..48 {
        for x in 0..64 {
            samples.push((2 * x - y) as f32);
        }
    }
    samples[30 * 64 + 23] += 8.;
    samples
}
