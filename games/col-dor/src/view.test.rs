#[cfg(feature = "accelerated")]
#[test]
#[ignore = "requires a native GPU"]
fn gpu_presets_render_distinct_worlds_and_preserve_hud() {
    let mut frames = Vec::new();
    for quality in ["low", "medium", "high", "ultra"] {
        let path =
            std::env::temp_dir().join(format!("col-dor-{}-{quality}.ppm", std::process::id()));
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_col-dor"))
            .env("COL_DOR_REQUIRE_GPU", "1")
            .env("COL_DOR_QUALITY", quality)
            .env_remove("COL_DOR_SHADERS")
            .env_remove("COL_DOR_EXPOSURE")
            .arg("--preview")
            .arg(&path)
            .args(["2", "1050"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        println!("{}", String::from_utf8_lossy(&output.stdout));
        let frame = std::fs::read(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        frames.push(frame[b"P6\n1024 576\n255\n".len()..].to_vec());
    }
    for pair in frames.windows(2) {
        for row in 25..77 {
            let start = (1024 * row + 32) * 3;
            assert_eq!(pair[0][start..start + 560], pair[1][start..start + 560]);
        }
        let changed = pair[0].iter().zip(&pair[1]).filter(|(a, b)| a != b).count();
        assert!(changed > 10000, "{changed}");
    }
}

#[test]
fn same_stage_replays_exactly_and_rain_changes_the_race_view() {
    check_replay("software");
}

#[cfg(feature = "accelerated")]
#[test]
#[ignore = "requires a native GPU"]
fn gpu_replay_preserves_colors_and_jersey_visibility() {
    check_replay("high");
}

fn check_replay(quality: &str) {
    let draw = |stage: &str| {
        let file = std::env::temp_dir().join(format!(
            "col-dor-replay-{}-{quality}.ppm",
            std::process::id()
        ));
        let result = std::process::Command::new(env!("CARGO_BIN_EXE_col-dor"))
            .env("COL_DOR_QUALITY", quality)
            .env("COL_DOR_REQUIRE_GPU", "1")
            .env_remove("COL_DOR_SHADERS")
            .env_remove("COL_DOR_EXPOSURE")
            .arg("--preview")
            .arg(&file)
            .args([stage, "1050"])
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let frame = std::fs::read(&file).unwrap();
        std::fs::remove_file(file).unwrap();
        let header = b"P6\n1024 576\n255\n";
        assert!(frame.starts_with(header));
        assert_eq!(frame.len(), header.len() + 1024 * 576 * 3);
        frame[header.len()..].to_vec()
    };
    let sun = draw("1");
    let rain = draw("2");
    assert!(sun.iter().zip(&rain).filter(|(a, b)| a != b).count() > 500000);
    let replay = draw("1");
    if quality == "software" {
        assert!(sun == replay);
    } else {
        let differences = sun.iter().zip(replay).map(|(a, b)| a.abs_diff(b));
        let changed = differences.clone().filter(|&delta| delta != 0).count();
        let peak = differences.max().unwrap();
        assert!(
            changed <= 64 && peak <= 5,
            "{changed} changed channels, peak delta {peak}"
        );
    }
    let jersey = sun
        .as_chunks::<3>()
        .0
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            (410..614).contains(&(i % 1024))
                && (194..402).contains(&(i / 1024))
                && p[0] > 210
                && p[1] > 145
                && p[2] < 110
        })
        .count();
    assert!(jersey > 500);
}
