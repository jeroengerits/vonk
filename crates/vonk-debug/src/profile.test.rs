use std::time::Duration;
use vonk_debug::Profile;

fn trace(profile: &Profile) -> serde_json::Value {
    serde_json::from_str(&profile.trace_json()).unwrap()
}

#[test]
fn nested_scopes_keep_results_and_counter_units() {
    let mut profile = Profile::new(4);
    let result = profile.scope("frame", |p| {
        p.memory("mesh \"A\"\n", 4096);
        p.scope("submit", |_| 42)
    });
    assert_eq!(result, 42);
    profile.gpu("color", Duration::from_nanos(12345));
    let data = trace(&profile);
    let events = data["traceEvents"].as_array().unwrap();
    assert_eq!(events.len(), 4);
    let event = |name: &str| events.iter().find(|e| e["name"] == name).unwrap();
    let frame = event("frame");
    let submit = event("submit");
    assert_eq!(frame["ph"], "X");
    let start = |v: &serde_json::Value| v["ts"].as_f64().unwrap();
    let end = |v: &serde_json::Value| start(v) + v["dur"].as_f64().unwrap();
    assert!(start(frame) <= start(submit) && end(frame) + 0.001 >= end(submit));
    assert_eq!(event("color")["args"]["nanoseconds"], 12345);
    assert_eq!(event("mesh \"A\"\n")["args"]["bytes"], 4096);
    assert_eq!(data["dropped"], 0);
}

#[test]
fn overflow_evicts_oldest_and_disabled_capture_still_runs_work() {
    for limit in [0, 1] {
        let mut p = Profile::new(limit);
        assert_eq!(p.scope("update", |_| 7), 7);
        p.memory("live", 18);
        let data = trace(&p);
        assert_eq!(data["dropped"], 2 - limit);
        assert_eq!(data["traceEvents"].as_array().unwrap().len(), limit);
        if limit == 1 {
            assert_eq!(data["traceEvents"][0]["name"], "live");
        }
    }
}
